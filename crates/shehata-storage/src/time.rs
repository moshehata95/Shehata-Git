// Copyright (c) 2026 Dr Mohamed Shehata. All rights reserved.
// Licensed under the MIT License. See LICENSE in the project root.

//! UTC timestamps in the exact text form the database has always stored.
//!
//! Every stored time is an RFC 3339 string such as
//! `2026-11-29T19:30:20.123+00:00`. They used to come from `chrono`, which was
//! declared unmaintained with no successor release. Formatting the current UTC
//! time is all this workspace needed from it, so it is done here with the
//! standard library, producing the same text: a `+00:00` offset and a
//! fractional part of 0, 3, 6 or 9 digits, the shortest that holds the value.

use std::time::{SystemTime, UNIX_EPOCH};

const SECONDS_PER_DAY: u64 = 86_400;

/// The current UTC time as RFC 3339 text.
pub fn now_rfc3339() -> String {
    let since_epoch = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    format_rfc3339_utc(since_epoch.as_secs(), since_epoch.subsec_nanos())
}

/// Format seconds and nanoseconds after the Unix epoch as RFC 3339 UTC.
fn format_rfc3339_utc(seconds: u64, nanos: u32) -> String {
    let (year, month, day) = civil_from_days((seconds / SECONDS_PER_DAY) as i64);
    let second_of_day = seconds % SECONDS_PER_DAY;
    let hour = second_of_day / 3_600;
    let minute = (second_of_day % 3_600) / 60;
    let second = second_of_day % 60;

    let fraction = if nanos == 0 {
        String::new()
    } else if nanos.is_multiple_of(1_000_000) {
        format!(".{:03}", nanos / 1_000_000)
    } else if nanos.is_multiple_of(1_000) {
        format!(".{:06}", nanos / 1_000)
    } else {
        format!(".{nanos:09}")
    };

    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{fraction}+00:00")
}

/// Convert days since 1970-01-01 to a proleptic Gregorian date.
///
/// This is Howard Hinnant's `civil_from_days`, exact for every day this
/// application can encounter.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_index = (5 * day_of_year + 2) / 153;
    let day = (day_of_year - (153 * month_index + 2) / 5 + 1) as u32;
    let month_number = if month_index < 10 {
        month_index + 3
    } else {
        month_index - 9
    };
    let month = month_number as u32;
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_epoch_has_no_fraction() {
        assert_eq!(format_rfc3339_utc(0, 0), "1970-01-01T00:00:00+00:00");
    }

    #[test]
    fn fractions_use_the_shortest_of_three_six_or_nine_digits() {
        assert_eq!(
            format_rfc3339_utc(1_700_000_000, 123_000_000),
            "2023-11-14T22:13:20.123+00:00"
        );
        assert_eq!(
            format_rfc3339_utc(1_700_000_000, 123_456_000),
            "2023-11-14T22:13:20.123456+00:00"
        );
        assert_eq!(
            format_rfc3339_utc(1_700_000_000, 1),
            "2023-11-14T22:13:20.000000001+00:00"
        );
    }

    #[test]
    fn leap_days_are_dated_correctly() {
        assert_eq!(
            format_rfc3339_utc(951_782_400, 0),
            "2000-02-29T00:00:00+00:00"
        );
        assert_eq!(
            format_rfc3339_utc(1_709_164_800, 0),
            "2024-02-29T00:00:00+00:00"
        );
        assert_eq!(
            format_rfc3339_utc(1_709_251_199, 0),
            "2024-02-29T23:59:59+00:00"
        );
    }

    #[test]
    fn now_parses_back_as_the_stored_shape() {
        let now = now_rfc3339();
        assert!(now.ends_with("+00:00"), "{now}");
        assert_eq!(&now[4..5], "-");
        assert_eq!(&now[10..11], "T");
        assert!(now.starts_with("20"), "{now}");
    }
}
