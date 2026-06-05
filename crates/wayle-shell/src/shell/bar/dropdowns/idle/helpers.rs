/// Parses a duration string into total minutes.
///
/// Accepts:
/// - Plain integers ("60") interpreted as minutes
/// - `Nh` for hours, `Nm` for minutes ("1h30m", "90m", "2h")
/// - Whitespace and case-insensitive
///
/// Returns `None` for empty or malformed input. `0` is a valid input meaning
/// "indefinite".
pub(super) fn parse_duration_minutes(input: &str) -> Option<u32> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    if let Ok(n) = trimmed.parse::<u32>() {
        return Some(n);
    }

    let mut total: u32 = 0;
    let mut current: u32 = 0;
    let mut saw_unit = false;
    let mut saw_digit = false;

    for ch in trimmed.chars() {
        match ch {
            d if d.is_ascii_digit() => {
                saw_digit = true;
                current = current.checked_mul(10)?.checked_add(u32::from(d as u8 - b'0'))?;
            }
            'h' | 'H' => {
                if !saw_digit {
                    return None;
                }
                total = total.checked_add(current.checked_mul(60)?)?;
                current = 0;
                saw_digit = false;
                saw_unit = true;
            }
            'm' | 'M' => {
                if !saw_digit {
                    return None;
                }
                total = total.checked_add(current)?;
                current = 0;
                saw_digit = false;
                saw_unit = true;
            }
            ' ' | '\t' => {}
            _ => return None,
        }
    }

    if saw_digit {
        return None;
    }

    if saw_unit { Some(total) } else { None }
}

/// Formats remaining seconds as `H:MM:SS` or `M:SS`.
pub(super) fn format_remaining(total_secs: u32) -> String {
    let hours = total_secs / 3600;
    let minutes = (total_secs % 3600) / 60;
    let seconds = total_secs % 60;

    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Formats a duration in minutes as a human-readable string.
pub(super) fn format_duration_mins(minutes: u32) -> String {
    if minutes == 0 {
        return String::from("\u{221e}");
    }

    let hours = minutes / 60;
    let mins = minutes % 60;

    match (hours, mins) {
        (0, m) => format!("{m}m"),
        (h, 0) => format!("{h}h"),
        (h, m) => format!("{h}h {m}m"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_plain_minutes() {
        assert_eq!(parse_duration_minutes("30"), Some(30));
        assert_eq!(parse_duration_minutes("0"), Some(0));
    }

    #[test]
    fn parse_hours_and_minutes() {
        assert_eq!(parse_duration_minutes("1h30m"), Some(90));
        assert_eq!(parse_duration_minutes("2h"), Some(120));
        assert_eq!(parse_duration_minutes("45m"), Some(45));
        assert_eq!(parse_duration_minutes("1H 30M"), Some(90));
    }

    #[test]
    fn parse_empty_or_invalid() {
        assert_eq!(parse_duration_minutes(""), None);
        assert_eq!(parse_duration_minutes("   "), None);
        assert_eq!(parse_duration_minutes("abc"), None);
        assert_eq!(parse_duration_minutes("h"), None);
        assert_eq!(parse_duration_minutes("1x"), None);
        assert_eq!(parse_duration_minutes("1h30"), None);
    }

    #[test]
    fn format_remaining_under_hour() {
        assert_eq!(format_remaining(45), "0:45");
        assert_eq!(format_remaining(125), "2:05");
    }

    #[test]
    fn format_remaining_with_hours() {
        assert_eq!(format_remaining(3661), "1:01:01");
    }

    #[test]
    fn format_duration_mins_indefinite() {
        assert_eq!(format_duration_mins(0), "\u{221e}");
    }

    #[test]
    fn format_duration_mins_under_hour() {
        assert_eq!(format_duration_mins(30), "30m");
    }

    #[test]
    fn format_duration_mins_whole_hours() {
        assert_eq!(format_duration_mins(120), "2h");
    }

    #[test]
    fn format_duration_mins_mixed() {
        assert_eq!(format_duration_mins(90), "1h 30m");
    }
}
