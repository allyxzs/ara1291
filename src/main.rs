use ara1291::grafico::chart_svg;
use ara1291::json::parse_business;
use ara1291::nucleo::{demo_business, diagnose, diagnosis_json, Diagnosis};
use ara1291::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(d: &Diagnosis, lang: &str) {
    let (title, overall, priority, quick) = match lang {
        "pt" => (
            "ARA 1291 — Consultor de Marketing Local (demo, 2026-12-17)",
            "score geral",
            "prioridade",
            "vitória rápida",
        ),
        "es" => (
            "ARA 1291 — Consultor de Marketing Local (demo, 2026-12-17)",
            "puntuación general",
            "prioridad",
            "victoria rápida",
        ),
        _ => (
            "ARA 1291 — Local Marketing Consultant (demo, 2026-12-17)",
            "overall score",
            "priority",
            "quick win",
        ),
    };
    println!("{}", title);
    println!("{} — {} {:.2} ({})", d.business, overall, d.overall, d.level);
    for (i, x) in d.ranking.iter().enumerate() {
        println!(
            "{:>2}. {:<15} score {:>5.1} gap {:>5.1} impact {:>4.1} effort {:>4.1} {} {:>7.2} -> {}{}",
            i + 1,
            x.channel,
            x.score,
            x.gap,
            x.impact,
            x.effort,
            priority,
            x.priority,
            x.action,
            if x.quick_win {
                format!(" [{}]", quick)
            } else {
                String::new()
            }
        );
    }
    println!(
        "{} channels · {} quick wins: {}",
        d.count,
        d.quick_wins.len(),
        d.quick_wins.join(", ")
    );
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:12910").expect("bind 127.0.0.1:12910");
    println!("ARA 1291 Local Marketing Consultant at http://127.0.0.1:12910");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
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
                "{\"ok\":true,\"agente\":\"ara1291\",\"porta\":12910}",
            );
        } else if first.starts_with("GET /api/demo") {
            let d = diagnose(&demo_business()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &diagnosis_json(&d));
        } else if first.starts_with("POST /api/diagnose") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_business(body).and_then(|b| diagnose(&b)) {
                Ok(d) => respond(&mut stream, "200 OK", "application/json", &diagnosis_json(&d)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1291::json::escape(&e)),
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
    if !["en", "pt", "es"].contains(&lang) {
        eprintln!("--lang must be en, pt or es");
        std::process::exit(2);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1291 1.0.0"),
        "demo" => show(&diagnose(&demo_business()).unwrap(), lang),
        "diagnose" | "diagnosticar" => {
            let path = args
                .get(1)
                .expect("usage: ara1291 diagnose exemplo/diagnostico.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let business = parse_business(&raw).expect("parse diagnosis input");
            show(&diagnose(&business).expect("diagnose"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_business())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!(
                "commands: demo | diagnose <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]"
            );
            std::process::exit(2);
        }
    }
}
