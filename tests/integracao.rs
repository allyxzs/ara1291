use ara1291::grafico::chart_svg;
use ara1291::json::parse_business;
use ara1291::nucleo::{
    action_for, demo_business, diagnose, diagnosis_json, level, priority, Business,
    ChannelInput, CHANNELS,
};
use ara1291::web::PAGE;
use std::collections::BTreeSet;

fn ch(channel: &str, score: f64, impact: f64, effort: f64) -> ChannelInput {
    ChannelInput {
        channel: channel.into(),
        score,
        impact,
        effort,
    }
}

#[test]
fn demo_diagnosis() {
    let d = diagnose(&demo_business()).unwrap();
    assert_eq!(d.business, "Horizonte Bakery & Cafe");
    assert_eq!(d.count, 10);
    assert_eq!(d.overall, 51.77);
    assert_eq!(d.level, "weak");
    assert_eq!(d.ranking[0].channel, "photos");
    assert_eq!(d.ranking[0].priority, 252.0);
    assert_eq!(d.ranking[0].action, "action_photos");
    assert_eq!(d.ranking[1].channel, "google_profile");
    assert_eq!(d.ranking[1].priority, 174.0);
    assert_eq!(d.ranking[9].channel, "signage");
    assert_eq!(
        d.quick_wins,
        vec!["photos", "google_profile", "hours", "offers", "whatsapp", "social"]
    );
    // Ranking is strictly descending in the demo (no ties).
    for w in d.ranking.windows(2) {
        assert!(w[0].priority > w[1].priority);
    }
}

#[test]
fn weighted_overall_and_priority() {
    // (100*9 + 0*1) / 10 = 90: impact really weights the score.
    let b = Business {
        name: "x".into(),
        channels: vec![ch("google_profile", 100.0, 9.0, 1.0), ch("signage", 0.0, 1.0, 1.0)],
    };
    let d = diagnose(&b).unwrap();
    assert_eq!(d.overall, 90.0);
    assert_eq!(d.level, "strong");
    assert_eq!(priority(42.0, 9.0, 3.0), 174.0);
    assert_eq!(priority(100.0, 10.0, 1.0), 0.0);
    assert_eq!(priority(47.0, 5.0, 3.0), 88.33);
}

#[test]
fn levels_boundaries() {
    assert_eq!(level(100.0), "strong");
    assert_eq!(level(75.0), "strong");
    assert_eq!(level(74.99), "fair");
    assert_eq!(level(55.0), "fair");
    assert_eq!(level(54.99), "weak");
    assert_eq!(level(35.0), "weak");
    assert_eq!(level(34.99), "critical");
    assert_eq!(level(0.0), "critical");
}

#[test]
fn every_channel_has_action() {
    assert_eq!(CHANNELS.len(), 10);
    for c in CHANNELS {
        assert_eq!(action_for(c), Some(match c {
            "google_profile" => "action_google_profile",
            "reviews" => "action_reviews",
            "website" => "action_website",
            "social" => "action_social",
            "whatsapp" => "action_whatsapp",
            "photos" => "action_photos",
            "hours" => "action_hours",
            "local_seo" => "action_local_seo",
            "offers" => "action_offers",
            _ => "action_signage",
        }));
    }
    assert_eq!(action_for("tiktok"), None);
}

#[test]
fn quick_win_boundary() {
    let b = Business {
        name: "x".into(),
        channels: vec![
            ch("photos", 50.0, 5.0, 3.0),  // effort 3: quick win
            ch("reviews", 50.0, 5.0, 4.0), // effort 4: not
            ch("hours", 100.0, 5.0, 1.0),  // no gap: not
        ],
    };
    let d = diagnose(&b).unwrap();
    assert_eq!(d.quick_wins, vec!["photos"]);
}

#[test]
fn validation_errors() {
    let mk = |channels: Vec<ChannelInput>| Business {
        name: "x".into(),
        channels,
    };
    assert!(diagnose(&mk(vec![])).is_err());
    assert!(diagnose(&Business {
        name: "  ".into(),
        channels: vec![ch("photos", 50.0, 5.0, 2.0)],
    })
    .is_err());
    assert!(diagnose(&mk(vec![ch("tiktok", 50.0, 5.0, 2.0)])).is_err());
    assert!(diagnose(&mk(vec![
        ch("photos", 50.0, 5.0, 2.0),
        ch("photos", 60.0, 5.0, 2.0)
    ]))
    .is_err());
    assert!(diagnose(&mk(vec![ch("photos", 101.0, 5.0, 2.0)])).is_err());
    assert!(diagnose(&mk(vec![ch("photos", -1.0, 5.0, 2.0)])).is_err());
    assert!(diagnose(&mk(vec![ch("photos", 50.0, 0.0, 2.0)])).is_err());
    assert!(diagnose(&mk(vec![ch("photos", 50.0, 11.0, 2.0)])).is_err());
    assert!(diagnose(&mk(vec![ch("photos", 50.0, 5.0, 0.0)])).is_err());
    assert!(diagnose(&mk(vec![ch("photos", 50.0, 5.0, 11.0)])).is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/diagnostico.json").unwrap();
    let b = parse_business(&raw).unwrap();
    assert_eq!(b, demo_business());
    let d = diagnose(&b).unwrap();
    let json = diagnosis_json(&d);
    assert!(json.contains("\"business\":\"Horizonte Bakery & Cafe\""));
    assert!(json.contains("\"overall\":51.77"));
    assert!(json.contains("\"level\":\"weak\""));
    assert!(json.contains("\"quick_wins\":[\"photos\",\"google_profile\""));
    assert!(json.contains("\"action\":\"action_photos\""));
}

#[test]
fn parse_errors() {
    assert!(parse_business("{}").is_err());
    assert!(parse_business("{\"business\":\"x\"}").is_err());
    assert!(parse_business(
        "{\"business\":\"x\",\"channels\":[{\"channel\":\"photos\",\"score\":50}]}"
    )
    .is_err());
}

#[test]
fn chart_deterministic_and_escaped() {
    let svg = chart_svg(&demo_business());
    assert_eq!(svg, chart_svg(&demo_business()));
    assert!(svg.contains("photos"));
    assert!(svg.contains("252.00 (score 28) quick win"));
    assert!(svg.contains("Horizonte Bakery &amp; Cafe"));
    assert!(svg.contains("51.77 (weak)"));
}

/// Extract the key set of one i18n dictionary block (`en:{ ... },`).
fn dict_keys(lang: &str, next: &str) -> BTreeSet<String> {
    let start = PAGE
        .find(&format!("\n{}:{{\n", lang))
        .unwrap_or_else(|| panic!("dict {lang} not found"))
        + lang.len()
        + 4;
    let end = PAGE[start..]
        .find(next)
        .unwrap_or_else(|| panic!("end of dict {lang} not found"))
        + start;
    PAGE[start..end]
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            let (key, rest) = line.split_once(':')?;
            if rest.starts_with('"')
                && key.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                && !key.is_empty()
            {
                Some(key.to_string())
            } else {
                None
            }
        })
        .collect()
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{",
        "pt:{",
        "es:{",
        "localStorage",
        "ara1291-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "conic-gradient",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // English is the default when no preference is saved.
    assert!(PAGE.contains("localStorage.getItem(\"ara1291-lang\")||\"en\""));
    let en = dict_keys("en", "\n},\npt:{");
    let pt = dict_keys("pt", "\n},\nes:{");
    let es = dict_keys("es", "\n}};");
    assert!(en.len() >= 40, "only {} en keys", en.len());
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
    for key in [
        "title",
        "checklist",
        "bottlenecks",
        "quick_wins",
        "channel_google_profile",
        "channel_signage",
        "action_google_profile",
        "action_signage",
        "strong",
        "critical",
        "limits",
    ] {
        assert!(en.contains(key), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md",
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
            "assets/logo.svg",
            "assets/print.png",
            "assets/grafico.svg",
            "51.77",
            "12910",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    assert!(std::fs::read_to_string("README.md")
        .unwrap()
        .contains("Local Marketing Consultant"));
    assert!(std::fs::read_to_string("README.pt-BR.md")
        .unwrap()
        .contains("Consultor de Marketing Local"));
    assert!(std::fs::read_to_string("README.es.md")
        .unwrap()
        .contains("Consultor de Marketing Local"));
}
