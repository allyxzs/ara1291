//! Core of ARA 1291 Local Marketing Consultant: local-presence diagnosis.
//!
//! Input channels carry a score (0-100), an impact (1-10) and an effort
//! (1-10). The overall score is weighted by impact; each bottleneck gets
//! priority = gap * impact / effort, where gap = 100 - score.

pub const CHANNELS: [&str; 10] = [
    "google_profile",
    "reviews",
    "website",
    "social",
    "whatsapp",
    "photos",
    "hours",
    "local_seo",
    "offers",
    "signage",
];

#[derive(Debug, Clone, PartialEq)]
pub struct ChannelInput {
    pub channel: String,
    pub score: f64,
    pub impact: f64,
    pub effort: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Business {
    pub name: String,
    pub channels: Vec<ChannelInput>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bottleneck {
    pub channel: String,
    pub score: f64,
    pub impact: f64,
    pub effort: f64,
    pub gap: f64,
    pub priority: f64,
    /// i18n key of the recommended action for this channel.
    pub action: &'static str,
    pub quick_win: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Diagnosis {
    pub business: String,
    pub overall: f64,
    pub level: &'static str, // strong|fair|weak|critical
    pub count: usize,
    /// Bottlenecks ranked by priority, descending.
    pub ranking: Vec<Bottleneck>,
    /// Channel keys with effort <= 3 (and a real gap), in ranking order.
    pub quick_wins: Vec<String>,
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn level(overall: f64) -> &'static str {
    if overall >= 75.0 {
        "strong"
    } else if overall >= 55.0 {
        "fair"
    } else if overall >= 35.0 {
        "weak"
    } else {
        "critical"
    }
}

/// Recommended-action i18n key per known channel.
pub fn action_for(channel: &str) -> Option<&'static str> {
    Some(match channel {
        "google_profile" => "action_google_profile",
        "reviews" => "action_reviews",
        "website" => "action_website",
        "social" => "action_social",
        "whatsapp" => "action_whatsapp",
        "photos" => "action_photos",
        "hours" => "action_hours",
        "local_seo" => "action_local_seo",
        "offers" => "action_offers",
        "signage" => "action_signage",
        _ => return None,
    })
}

pub fn priority(score: f64, impact: f64, effort: f64) -> f64 {
    round2((100.0 - score) * impact / effort)
}

pub fn diagnose(b: &Business) -> Result<Diagnosis, String> {
    if b.name.trim().is_empty() {
        return Err("business without name".into());
    }
    if b.channels.is_empty() {
        return Err("no channels".into());
    }
    let mut seen: Vec<&str> = Vec::new();
    let mut ranking = Vec::new();
    let (mut weighted, mut weights) = (0.0f64, 0.0f64);
    for c in &b.channels {
        let action = action_for(&c.channel)
            .ok_or_else(|| format!("unknown channel: {}", c.channel))?;
        if seen.contains(&c.channel.as_str()) {
            return Err(format!("duplicate channel: {}", c.channel));
        }
        seen.push(c.channel.as_str());
        if !(0.0..=100.0).contains(&c.score) {
            return Err(format!("score out of 0..100 in {}", c.channel));
        }
        if !(1.0..=10.0).contains(&c.impact) {
            return Err(format!("impact out of 1..10 in {}", c.channel));
        }
        if !(1.0..=10.0).contains(&c.effort) {
            return Err(format!("effort out of 1..10 in {}", c.channel));
        }
        weighted += c.score * c.impact;
        weights += c.impact;
        let gap = round2(100.0 - c.score);
        ranking.push(Bottleneck {
            channel: c.channel.clone(),
            score: c.score,
            impact: c.impact,
            effort: c.effort,
            gap,
            priority: priority(c.score, c.impact, c.effort),
            action,
            quick_win: c.effort <= 3.0 && gap > 0.0,
        });
    }
    // Descending priority; channel name breaks ties deterministically.
    ranking.sort_by(|a, b| {
        b.priority
            .partial_cmp(&a.priority)
            .unwrap()
            .then_with(|| a.channel.cmp(&b.channel))
    });
    let overall = round2(weighted / weights);
    let quick_wins = ranking
        .iter()
        .filter(|x| x.quick_win)
        .map(|x| x.channel.clone())
        .collect();
    Ok(Diagnosis {
        business: b.name.clone(),
        overall,
        level: level(overall),
        count: ranking.len(),
        ranking,
        quick_wins,
    })
}

/// Deterministic offline demo: fictional business, reference date 2026-12-17.
pub fn demo_business() -> Business {
    let ch = |channel: &str, score: f64, impact: f64, effort: f64| ChannelInput {
        channel: channel.into(),
        score,
        impact,
        effort,
    };
    Business {
        name: "Horizonte Bakery & Cafe".into(),
        channels: vec![
            ch("google_profile", 42.0, 9.0, 3.0),
            ch("reviews", 35.0, 8.0, 4.0),
            ch("website", 58.0, 7.0, 6.0),
            ch("social", 64.0, 6.0, 3.0),
            ch("whatsapp", 78.0, 8.0, 2.0),
            ch("photos", 28.0, 7.0, 2.0),
            ch("hours", 85.0, 6.0, 1.0),
            ch("local_seo", 31.0, 9.0, 5.0),
            ch("offers", 47.0, 5.0, 3.0),
            ch("signage", 70.0, 4.0, 4.0),
        ],
    }
}

pub fn diagnosis_json(d: &Diagnosis) -> String {
    let items: Vec<String> = d
        .ranking
        .iter()
        .map(|x| {
            format!(
                "{{\"channel\":\"{}\",\"score\":{},\"impact\":{},\"effort\":{},\"gap\":{},\"priority\":{},\"action\":\"{}\",\"quick_win\":{}}}",
                crate::json::escape(&x.channel),
                x.score,
                x.impact,
                x.effort,
                x.gap,
                x.priority,
                x.action,
                x.quick_win
            )
        })
        .collect();
    let wins: Vec<String> = d
        .quick_wins
        .iter()
        .map(|x| format!("\"{}\"", crate::json::escape(x)))
        .collect();
    format!(
        "{{\"agent\":\"ara1291\",\"date\":\"2026-12-17\",\"business\":\"{}\",\"overall\":{},\"level\":\"{}\",\"count\":{},\"quick_wins\":[{}],\"ranking\":[{}]}}",
        crate::json::escape(&d.business),
        d.overall,
        d.level,
        d.count,
        wins.join(","),
        items.join(",")
    )
}
