//! Core of ARA 1135 Vision Companion: 20-20-20 routine tracking.
//! A routine organizer only — it never diagnoses eye conditions.

#[derive(Debug, Clone, PartialEq)]
pub struct Routine {
    pub screen_hours: f64,
    pub breaks_taken: u32,
    pub longest_stretch_min: f64,
    /// Minutes in the current uninterrupted stretch (optional in JSON).
    pub current_stretch_min: Option<f64>,
    pub outdoor_min: f64,
    pub sleep_hours: f64,
    pub blink_reminder: bool,
    pub sudden_vision_change: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub expected_breaks: u32,
    pub breaks_taken: u32,
    pub adherence_pct: f64,
    pub score: f64,
    pub level: &'static str, // good|fair|attention|poor
    pub breaks_score: f64,
    pub stretch_score: f64,
    pub outdoor_score: f64,
    pub sleep_score: f64,
    pub minutes_to_next_break: f64,
    pub break_schedule_min: Vec<u32>,
    pub warnings: Vec<&'static str>,
    pub urgent: bool,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn clamp100(v: f64) -> f64 {
    round1(v.clamp(0.0, 100.0))
}

/// One 20-20-20 break is expected every 20 minutes of screen time.
pub fn expected_breaks(screen_hours: f64) -> u32 {
    (screen_hours * 60.0 / 20.0).floor() as u32
}

pub fn adherence_pct(expected: u32, taken: u32) -> f64 {
    if expected == 0 {
        return 100.0;
    }
    round1((taken as f64 / expected as f64 * 100.0).min(100.0))
}

/// Breaks component: 85% adherence + 15 points for a blink reminder.
pub fn breaks_score(adherence: f64, blink_reminder: bool) -> f64 {
    clamp100(adherence * 0.85 + if blink_reminder { 15.0 } else { 0.0 })
}

/// Longest uninterrupted stretch: 100 up to 20 min, then -1.25/min.
pub fn stretch_score(longest_stretch_min: f64) -> f64 {
    if longest_stretch_min <= 20.0 {
        100.0
    } else {
        clamp100(100.0 - (longest_stretch_min - 20.0) * 1.25)
    }
}

/// Outdoor time against a 120-minute daily goal (a routine goal, not a prescription).
pub fn outdoor_score(outdoor_min: f64) -> f64 {
    clamp100(outdoor_min / 120.0 * 100.0)
}

/// Sleep: 100 inside 7–9 h, scaled below, gently reduced above.
pub fn sleep_score(sleep_hours: f64) -> f64 {
    if (7.0..=9.0).contains(&sleep_hours) {
        100.0
    } else if sleep_hours < 7.0 {
        clamp100(sleep_hours / 7.0 * 100.0)
    } else {
        clamp100(100.0 - (sleep_hours - 9.0) * 10.0)
    }
}

pub fn level(score: f64) -> &'static str {
    if score >= 80.0 {
        "good"
    } else if score >= 60.0 {
        "fair"
    } else if score >= 40.0 {
        "attention"
    } else {
        "poor"
    }
}

/// Minutes until the next 20-20-20 break is due (0 = due now).
pub fn minutes_to_next_break(r: &Routine) -> f64 {
    let elapsed = match r.current_stretch_min {
        Some(c) => c,
        None => (r.screen_hours * 60.0) % 20.0,
    };
    round1((20.0 - elapsed).max(0.0))
}

/// Break offsets (minutes from the start of screen time): 20, 40, 60, …
pub fn break_schedule(screen_hours: f64) -> Vec<u32> {
    let total = (screen_hours * 60.0).floor() as u32;
    let mut out = Vec::new();
    let mut t = 20;
    while t <= total {
        out.push(t);
        t += 20;
    }
    out
}

pub fn assess(r: &Routine) -> Result<Assessment, String> {
    if !(0.0..=24.0).contains(&r.screen_hours) {
        return Err("screen_hours out of 0..24".into());
    }
    if r.breaks_taken > 200 {
        return Err("breaks_taken out of 0..200".into());
    }
    if !(0.0..=1440.0).contains(&r.longest_stretch_min) {
        return Err("longest_stretch_min out of 0..1440".into());
    }
    if let Some(c) = r.current_stretch_min {
        if !(0.0..=1440.0).contains(&c) {
            return Err("current_stretch_min out of 0..1440".into());
        }
    }
    if !(0.0..=1440.0).contains(&r.outdoor_min) {
        return Err("outdoor_min out of 0..1440".into());
    }
    if !(0.0..=24.0).contains(&r.sleep_hours) {
        return Err("sleep_hours out of 0..24".into());
    }
    let expected = expected_breaks(r.screen_hours);
    let adherence = adherence_pct(expected, r.breaks_taken);
    let bs = breaks_score(adherence, r.blink_reminder);
    let ss = stretch_score(r.longest_stretch_min);
    let os = outdoor_score(r.outdoor_min);
    let sls = sleep_score(r.sleep_hours);
    let score = round1(bs * 0.35 + ss * 0.30 + os * 0.20 + sls * 0.15);
    let next = minutes_to_next_break(r);

    let mut warnings: Vec<&'static str> = Vec::new();
    if r.sudden_vision_change {
        warnings.push("urgent_sudden_vision_change");
    }
    if next == 0.0 && r.screen_hours > 0.0 {
        warnings.push("break_due_now");
    }
    if adherence < 70.0 {
        warnings.push("breaks_low");
    }
    if r.longest_stretch_min > 40.0 {
        warnings.push("stretch_long");
    }
    if r.outdoor_min < 60.0 {
        warnings.push("outdoor_low");
    }
    if r.sleep_hours < 7.0 {
        warnings.push("sleep_low");
    } else if r.sleep_hours > 9.0 {
        warnings.push("sleep_high");
    }
    if !r.blink_reminder && r.screen_hours >= 2.0 {
        warnings.push("blink_reminder_off");
    }
    if r.screen_hours > 10.0 {
        warnings.push("screen_high");
    }
    if warnings.is_empty() {
        warnings.push("keep_it_up");
    }

    Ok(Assessment {
        expected_breaks: expected,
        breaks_taken: r.breaks_taken,
        adherence_pct: adherence,
        score,
        level: level(score),
        breaks_score: bs,
        stretch_score: ss,
        outdoor_score: os,
        sleep_score: sls,
        minutes_to_next_break: next,
        break_schedule_min: break_schedule(r.screen_hours),
        warnings,
        urgent: r.sudden_vision_change,
    })
}

pub fn demo_routine() -> Routine {
    Routine {
        screen_hours: 8.5,
        breaks_taken: 14,
        longest_stretch_min: 75.0,
        current_stretch_min: Some(35.0),
        outdoor_min: 45.0,
        sleep_hours: 6.5,
        blink_reminder: false,
        sudden_vision_change: false,
    }
}

pub fn summary_json(a: &Assessment) -> String {
    let sched: Vec<String> = a.break_schedule_min.iter().map(|t| t.to_string()).collect();
    let warns: Vec<String> = a.warnings.iter().map(|w| format!("\"{}\"", w)).collect();
    format!(
        "{{\"agent\":\"ara1135\",\"date\":\"2026-12-17\",\"expected_breaks\":{},\"breaks_taken\":{},\"adherence_pct\":{},\"score\":{},\"level\":\"{}\",\"components\":{{\"breaks\":{},\"stretch\":{},\"outdoor\":{},\"sleep\":{}}},\"minutes_to_next_break\":{},\"break_schedule_min\":[{}],\"warnings\":[{}],\"urgent\":{}}}",
        a.expected_breaks, a.breaks_taken, a.adherence_pct, a.score, a.level,
        a.breaks_score, a.stretch_score, a.outdoor_score, a.sleep_score,
        a.minutes_to_next_break, sched.join(","), warns.join(","), a.urgent
    )
}
