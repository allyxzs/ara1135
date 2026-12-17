use ara1135::grafico::chart_svg;
use ara1135::json::parse_routine;
use ara1135::nucleo::{
    adherence_pct, assess, break_schedule, demo_routine, expected_breaks, level, sleep_score,
    stretch_score, summary_json, Routine,
};
use ara1135::web::PAGE;
use std::collections::BTreeSet;

fn good_routine() -> Routine {
    Routine {
        screen_hours: 6.0,
        breaks_taken: 18,
        longest_stretch_min: 20.0,
        current_stretch_min: Some(5.0),
        outdoor_min: 150.0,
        sleep_hours: 8.0,
        blink_reminder: true,
        sudden_vision_change: false,
    }
}

#[test]
fn demo_numbers() {
    let a = assess(&demo_routine()).unwrap();
    assert_eq!(a.expected_breaks, 25);
    assert_eq!(a.adherence_pct, 56.0);
    assert_eq!(a.breaks_score, 47.6);
    assert_eq!(a.stretch_score, 31.3);
    assert_eq!(a.outdoor_score, 37.5);
    assert_eq!(a.sleep_score, 92.9);
    assert_eq!(a.score, 47.5);
    assert_eq!(a.level, "attention");
    assert_eq!(a.minutes_to_next_break, 0.0);
    assert!(!a.urgent);
    for w in ["break_due_now", "breaks_low", "stretch_long", "outdoor_low", "sleep_low", "blink_reminder_off"] {
        assert!(a.warnings.contains(&w), "missing warning {w}");
    }
}

#[test]
fn expected_and_adherence() {
    assert_eq!(expected_breaks(0.0), 0);
    assert_eq!(expected_breaks(1.0), 3);
    assert_eq!(expected_breaks(8.5), 25);
    assert_eq!(adherence_pct(0, 0), 100.0);
    assert_eq!(adherence_pct(10, 15), 100.0);
    assert_eq!(adherence_pct(10, 7), 70.0);
}

#[test]
fn component_curves() {
    assert_eq!(stretch_score(20.0), 100.0);
    assert_eq!(stretch_score(60.0), 50.0);
    assert_eq!(stretch_score(200.0), 0.0);
    assert_eq!(sleep_score(8.0), 100.0);
    assert_eq!(sleep_score(3.5), 50.0);
    assert_eq!(sleep_score(10.0), 90.0);
    assert_eq!(level(90.0), "good");
    assert_eq!(level(70.0), "fair");
    assert_eq!(level(50.0), "attention");
    assert_eq!(level(10.0), "poor");
}

#[test]
fn good_day_scores_high() {
    let a = assess(&good_routine()).unwrap();
    assert_eq!(a.score, 100.0);
    assert_eq!(a.level, "good");
    assert_eq!(a.minutes_to_next_break, 15.0);
    assert_eq!(a.warnings, vec!["keep_it_up"]);
}

#[test]
fn sudden_change_is_urgent() {
    let mut r = good_routine();
    r.sudden_vision_change = true;
    let a = assess(&r).unwrap();
    assert!(a.urgent);
    assert_eq!(a.warnings[0], "urgent_sudden_vision_change");
    assert!(summary_json(&a).contains("\"urgent\":true"));
}

#[test]
fn schedule_offsets() {
    assert_eq!(break_schedule(1.0), vec![20, 40, 60]);
    assert_eq!(break_schedule(0.25), Vec::<u32>::new());
    let s = break_schedule(8.5);
    assert_eq!(s.len(), 25);
    assert_eq!(*s.last().unwrap(), 500);
}

#[test]
fn next_break_without_current_stretch() {
    let mut r = good_routine();
    r.current_stretch_min = None;
    r.screen_hours = 1.25; // 75 min -> 15 into the current block
    assert_eq!(assess(&r).unwrap().minutes_to_next_break, 5.0);
}

#[test]
fn errors() {
    let mut r = good_routine();
    r.screen_hours = 30.0;
    assert!(assess(&r).is_err());
    let mut r = good_routine();
    r.sleep_hours = -1.0;
    assert!(assess(&r).is_err());
    assert!(parse_routine("{}").is_err());
    assert!(parse_routine("not json").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/rotina.json").unwrap();
    let r = parse_routine(&raw).unwrap();
    assert_eq!(r, demo_routine());
    let a = assess(&r).unwrap();
    let j = summary_json(&a);
    assert!(j.contains("\"agent\":\"ara1135\""));
    assert!(j.contains("\"adherence_pct\":56"));
    assert!(j.contains("\"score\":47.5"));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_routine()), chart_svg(&demo_routine()));
    assert!(chart_svg(&demo_routine()).contains("ARA 1135"));
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("{lang}:{{")).unwrap() + lang.len() + 2;
    let block = &PAGE[start..];
    let end = block.find("\n}").unwrap();
    block[..end]
        .lines()
        .filter_map(|l| l.trim().split(':').next())
        .filter(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
        .map(|k| k.to_string())
        .collect()
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1135-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "/api/demo", "/api/assess", "start20",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en");
    assert!(en.len() >= 40, "only {} en keys", en.len());
    assert_eq!(en, dict_keys("pt"), "pt keys differ from en");
    assert_eq!(en, dict_keys("es"), "es keys differ from en");
    for key in ["title", "limits", "urgent_sudden_vision_change", "keep_it_up"] {
        assert!(en.contains(key), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg", "11350"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
