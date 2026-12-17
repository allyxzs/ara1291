use crate::nucleo::{diagnose, Business};

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Bottleneck-priority bars for a business, deterministic byte-for-byte.
/// Bar length is proportional to priority = gap * impact / effort.
pub fn chart_svg(b: &Business) -> String {
    let d = diagnose(b).expect("demo business is valid");
    let height = 150 + d.ranking.len() * 52;
    let max_priority = d
        .ranking
        .iter()
        .map(|x| x.priority)
        .fold(0.0f64, f64::max)
        .max(1.0);
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Local marketing bottlenecks by priority\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#171204\"/>",
        height
    ));
    out.push_str("<text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#fef9c3\">ARA 1291 - Local presence bottlenecks</text>\n");
    out.push_str(&format!(
        "<text x=\"40\" y=\"78\" font-family=\"monospace\" font-size=\"16\" fill=\"#fde68a\">{} - overall {:.2} ({}) - priority = gap x impact / effort</text>\n",
        xml_escape(&d.business),
        d.overall,
        d.level
    ));
    for (i, x) in d.ranking.iter().enumerate() {
        let y = 108 + i * 52;
        let w = x.priority / max_priority * 430.0;
        let color = if x.quick_win { "#facc15" } else { "#a16207" };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#fef3c7\">{}</text>",
            y + 22,
            xml_escape(&x.channel)
        ));
        out.push_str(&format!(
            "<rect x=\"230\" y=\"{}\" width=\"{:.1}\" height=\"32\" rx=\"9\" fill=\"{}\"/>",
            y, w, color
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.2} (score {:.0}){}</text>\n",
            242.0 + w,
            y + 22,
            x.priority,
            x.score,
            if x.quick_win { " quick win" } else { "" }
        ));
    }
    out.push_str("</svg>\n");
    out
}
