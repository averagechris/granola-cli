use crate::error::CliError;
use jiff::{civil::Date, tz::Offset, Timestamp};
use std::time::Duration;

fn utc_seconds(timestamp: Timestamp) -> String {
    format!("{timestamp:.0}")
}

pub fn now() -> String {
    utc_seconds(Timestamp::now())
}

pub fn today_utc() -> Date {
    Offset::UTC.to_datetime(Timestamp::now()).date()
}

pub fn midnight(date: Date) -> String {
    format!("{date}T00:00:00Z")
}

pub fn relative_time_after(input: &str) -> Result<String, CliError> {
    relative_to(Timestamp::now(), input)
}

fn relative_to(now: Timestamp, input: &str) -> Result<String, CliError> {
    let input = input.trim();
    let invalid = || {
        CliError::invalid_input(format!(
            "invalid relative duration '{input}'; use a positive value ending in d, h, or m (for example 7d, 24h, 30m)"
        ))
    };
    let mut chars = input.chars();
    let seconds_per_unit = match chars.next_back() {
        Some('d') => 86_400,
        Some('h') => 3_600,
        Some('m') => 60,
        _ => return Err(invalid()),
    };
    let amount = chars.as_str().parse::<u64>().map_err(|_| invalid())?;
    if amount == 0 {
        return Err(invalid());
    }
    let seconds = amount.checked_mul(seconds_per_unit).ok_or_else(invalid)?;
    now.checked_sub(Duration::from_secs(seconds))
        .map(utc_seconds)
        .map_err(|_| invalid())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_filters_use_whole_utc_seconds() {
        let now = "2024-03-01T00:15:00.987Z".parse().unwrap();
        for (input, expected) in [
            (" 7d ", "2024-02-23T00:15:00Z"),
            ("24h", "2024-02-29T00:15:00Z"),
            ("30m", "2024-02-29T23:45:00Z"),
        ] {
            assert_eq!(relative_to(now, input).unwrap(), expected);
        }
        for input in ["0d", "7w", "1é", "9223372036854775807d"] {
            assert!(relative_to(now, input).is_err());
        }
    }
}
