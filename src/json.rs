//! Minimal JSON helpers (no external crates): parse the diagnosis input,
//! escape strings for output.
use crate::nucleo::{Business, ChannelInput};

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    // Scan honoring backslash escapes so an escaped quote does not end it.
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(other) => out.push(other),
                None => return None,
            },
            _ => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    let rest = obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '.' || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    if end == 0 {
        return None;
    }
    rest[..end].parse().ok()
}

/// Parse {"business":"...","channels":[{"channel":"...","score":42,
/// "impact":9,"effort":3}, ...]}.
pub fn parse_business(input: &str) -> Result<Business, String> {
    let name = field_str(input, "business").ok_or("missing business")?;
    let mut channels = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    for (i, c) in input.char_indices() {
        match c {
            '{' => {
                if depth == 1 {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if depth == 1 {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(channel) = field_str(obj, "channel") {
                            channels.push(ChannelInput {
                                channel,
                                score: field_num(obj, "score").ok_or("missing score")?,
                                impact: field_num(obj, "impact").ok_or("missing impact")?,
                                effort: field_num(obj, "effort").ok_or("missing effort")?,
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if channels.is_empty() {
        return Err("no channels found".into());
    }
    Ok(Business { name, channels })
}
