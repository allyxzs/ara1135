//! Minimal JSON helpers (no external crates): parse one routine object.
use crate::nucleo::Routine;

pub fn escape(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn rest_after<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    obj[i..].trim_start().strip_prefix(':').map(|r| r.trim_start())
}

fn field_num(obj: &str, key: &str) -> Option<f64> {
    let rest = rest_after(obj, key)?;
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

fn field_bool(obj: &str, key: &str) -> Option<bool> {
    let rest = rest_after(obj, key)?;
    if rest.starts_with("true") {
        Some(true)
    } else if rest.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

/// Parse {"screen_hours":8.5,"breaks_taken":14,...}.
/// `current_stretch_min` is optional; booleans default to false.
pub fn parse_routine(input: &str) -> Result<Routine, String> {
    if !input.contains('{') {
        return Err("expected a JSON object".into());
    }
    Ok(Routine {
        screen_hours: field_num(input, "screen_hours").ok_or("missing screen_hours")?,
        breaks_taken: field_num(input, "breaks_taken").ok_or("missing breaks_taken")? as u32,
        longest_stretch_min: field_num(input, "longest_stretch_min")
            .ok_or("missing longest_stretch_min")?,
        current_stretch_min: field_num(input, "current_stretch_min"),
        outdoor_min: field_num(input, "outdoor_min").ok_or("missing outdoor_min")?,
        sleep_hours: field_num(input, "sleep_hours").ok_or("missing sleep_hours")?,
        blink_reminder: field_bool(input, "blink_reminder").unwrap_or(false),
        sudden_vision_change: field_bool(input, "sudden_vision_change").unwrap_or(false),
    })
}
