use ara1135::grafico::chart_svg;
use ara1135::json::parse_routine;
use ara1135::nucleo::{assess, demo_routine, summary_json, Assessment};
use ara1135::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(a: &Assessment, lang: &str) {
    let (title, labels): (&str, [&str; 8]) = match lang {
        "pt" => (
            "ARA 1135 — Companheiro de Visão (demo, 2026-12-17)",
            ["score da rotina", "aderência 20-20-20", "pausas", "componentes pausas/período/ar livre/sono", "próxima pausa em", "min", "avisos", "agenda de pausas (min)"],
        ),
        "es" => (
            "ARA 1135 — Compañero de Visión (demo, 2026-12-17)",
            ["puntuación de la rutina", "adherencia 20-20-20", "pausas", "componentes pausas/período/aire libre/sueño", "próxima pausa en", "min", "avisos", "agenda de pausas (min)"],
        ),
        _ => (
            "ARA 1135 — Vision Companion (demo, 2026-12-17)",
            ["routine score", "20-20-20 adherence", "breaks", "components breaks/stretch/outdoor/sleep", "next break in", "min", "warnings", "break schedule (min)"],
        ),
    };
    println!("{}", title);
    if a.urgent {
        println!("URGENT: sudden vision change — seek urgent ophthalmic care immediately.");
    }
    println!("{} {:.1}/100 ({})", labels[0], a.score, a.level);
    println!("{} {:.1}% · {} {}/{}", labels[1], a.adherence_pct, labels[2], a.breaks_taken, a.expected_breaks);
    println!(
        "{} {:.1} / {:.1} / {:.1} / {:.1}",
        labels[3], a.breaks_score, a.stretch_score, a.outdoor_score, a.sleep_score
    );
    println!("{} {:.0} {}", labels[4], a.minutes_to_next_break, labels[5]);
    println!("{}: {}", labels[6], a.warnings.join(", "));
    let sched: Vec<String> = a.break_schedule_min.iter().map(|t| t.to_string()).collect();
    println!("{}: {}", labels[7], sched.join(", "));
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11350").expect("bind 127.0.0.1:11350");
    println!("ARA 1135 Vision Companion at http://127.0.0.1:11350");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1135\",\"porta\":11350}",
            );
        } else if first.starts_with("GET /api/demo") {
            let a = assess(&demo_routine()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&a));
        } else if first.starts_with("POST /api/assess") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_routine(body).and_then(|r| assess(&r)) {
                Ok(a) => respond(&mut stream, "200 OK", "application/json", &summary_json(&a)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", e),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1135 1.0.0"),
        "demo" => show(&assess(&demo_routine()).unwrap(), lang),
        "assess" | "avaliar" => {
            let path = args.get(1).expect("usage: ara1135 assess exemplo/rotina.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let routine = parse_routine(&raw).expect("parse routine");
            show(&assess(&routine).expect("assess"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_routine())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | assess <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
