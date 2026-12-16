//! Core biorhythm calculation logic.

use std::f64::consts::PI;

use chrono::{Local, NaiveDate};

use crate::errors::BiorhythmError;

/// Length of the physical biorhythm cycle in days.
pub const PHYSICAL_CYCLE: f64 = 23.0;
/// Length of the emotional biorhythm cycle in days.
pub const EMOTIONAL_CYCLE: f64 = 28.0;
/// Length of the intellectual biorhythm cycle in days.
pub const INTELLECTUAL_CYCLE: f64 = 33.0;

/// Biorhythm values as percentages in the `-100.0..=+100.0` range.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BiorhythmResult {
    pub physical: f64,
    pub emotional: f64,
    pub intellectual: f64,
}

/// Parses a strict ISO 8601 date string (`YYYY-MM-DD`).
pub fn parse_date(date_str: &str) -> Result<NaiveDate, BiorhythmError> {
    let bytes = date_str.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(BiorhythmError::InvalidBirthDate(date_str.to_string()));
    }

    let valid_digits = bytes
        .iter()
        .enumerate()
        .all(|(i, b)| i == 4 || i == 7 || b.is_ascii_digit());
    if !valid_digits {
        return Err(BiorhythmError::InvalidBirthDate(date_str.to_string()));
    }

    let year: i32 = date_str[0..4]
        .parse()
        .map_err(|_| BiorhythmError::InvalidBirthDate(date_str.to_string()))?;
    let month: u32 = date_str[5..7]
        .parse()
        .map_err(|_| BiorhythmError::InvalidBirthDate(date_str.to_string()))?;
    let day: u32 = date_str[8..10]
        .parse()
        .map_err(|_| BiorhythmError::InvalidBirthDate(date_str.to_string()))?;

    NaiveDate::from_ymd_opt(year, month, day)
        .ok_or_else(|| BiorhythmError::InvalidBirthDate(date_str.to_string()))
}

/// Calculates whole days elapsed between `birth_date` and `as_of` (or today).
pub fn days_since_birth(
    birth_date: NaiveDate,
    as_of: Option<NaiveDate>,
) -> Result<i64, BiorhythmError> {
    let reference = as_of.unwrap_or_else(|| Local::now().date_naive());
    let days = (reference - birth_date).num_days();
    if days < 0 {
        return Err(BiorhythmError::FutureBirthDate(
            birth_date.format("%Y-%m-%d").to_string(),
        ));
    }
    Ok(days)
}

/// Computes `(physical, emotional, intellectual)` cycle percentages for `days` lived.
pub fn calculate_biorhythm(days: i64) -> (f64, f64, f64) {
    let d = days as f64;
    let physical = (2.0 * PI * d / PHYSICAL_CYCLE).sin() * 100.0;
    let emotional = (2.0 * PI * d / EMOTIONAL_CYCLE).sin() * 100.0;
    let intellectual = (2.0 * PI * d / INTELLECTUAL_CYCLE).sin() * 100.0;
    (physical, emotional, intellectual)
}

/// Parses `birth_date_str` and computes biorhythm percentages as of `as_of` (or today).
pub fn compute(
    birth_date_str: &str,
    as_of: Option<NaiveDate>,
) -> Result<BiorhythmResult, BiorhythmError> {
    let birth_date = parse_date(birth_date_str)?;
    let days = days_since_birth(birth_date, as_of)?;
    let (physical, emotional, intellectual) = calculate_biorhythm(days);
    Ok(BiorhythmResult {
        physical,
        emotional,
        intellectual,
    })
}

#[cfg(test)]
mod tests {
    use chrono::Days;

    use super::*;

    fn assert_approx(actual: f64, expected: f64, tol: f64) {
        assert!(
            (actual - expected).abs() < tol,
            "expected {actual} to be within {tol} of {expected}"
        );
    }

    #[test]
    fn zero_days_all_zero() {
        let (physical, emotional, intellectual) = calculate_biorhythm(0);
        assert_approx(physical, 0.0, 0.01);
        assert_approx(emotional, 0.0, 0.01);
        assert_approx(intellectual, 0.0, 0.01);
    }

    #[test]
    fn physical_cycle_full_period() {
        let (physical, _, _) = calculate_biorhythm(23);
        assert_approx(physical, 0.0, 0.01);
    }

    #[test]
    fn emotional_cycle_full_period() {
        let (_, emotional, _) = calculate_biorhythm(28);
        assert_approx(emotional, 0.0, 0.01);
    }

    #[test]
    fn intellectual_cycle_full_period() {
        let (_, _, intellectual) = calculate_biorhythm(33);
        assert_approx(intellectual, 0.0, 0.01);
    }

    #[test]
    fn values_always_within_range() {
        for days in [1, 10, 100, 365, 1000, 10000] {
            let (physical, emotional, intellectual) = calculate_biorhythm(days);
            for value in [physical, emotional, intellectual] {
                assert!((-100.0..=100.0).contains(&value));
            }
        }
    }

    #[test]
    fn readme_example_values() {
        let as_of = parse_date("2000-01-12").unwrap();
        let result = compute("2000-01-01", Some(as_of)).unwrap();
        assert_eq!(format!("{:.2}", result.physical), "13.62");
        assert_eq!(format!("{:.2}", result.emotional), "62.35");
        assert_eq!(format!("{:.2}", result.intellectual), "86.60");
    }

    #[test]
    fn today_returns_zero() {
        let today = Local::now().date_naive();
        assert_eq!(days_since_birth(today, None).unwrap(), 0);
    }

    #[test]
    fn yesterday_returns_one() {
        let yesterday = Local::now()
            .date_naive()
            .checked_sub_days(Days::new(1))
            .unwrap();
        assert_eq!(days_since_birth(yesterday, None).unwrap(), 1);
    }

    #[test]
    fn as_of_overrides_today() {
        let birth = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
        let as_of = NaiveDate::from_ymd_opt(2000, 1, 11).unwrap();
        assert_eq!(days_since_birth(birth, Some(as_of)).unwrap(), 10);
    }

    #[test]
    fn future_birth_returns_error() {
        let birth = NaiveDate::from_ymd_opt(2099, 1, 1).unwrap();
        let as_of = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
        assert_eq!(
            days_since_birth(birth, Some(as_of)),
            Err(BiorhythmError::FutureBirthDate("2099-01-01".to_string()))
        );
    }

    #[test]
    fn parse_date_accepts_iso_format() {
        assert_eq!(
            parse_date("2000-01-01"),
            Ok(NaiveDate::from_ymd_opt(2000, 1, 1).unwrap())
        );
    }

    #[test]
    fn parse_date_leap_years() {
        assert_eq!(
            parse_date("2000-02-29"),
            Ok(NaiveDate::from_ymd_opt(2000, 2, 29).unwrap())
        );
        assert_eq!(
            parse_date("1900-02-29"),
            Err(BiorhythmError::InvalidBirthDate("1900-02-29".to_string()))
        );
    }

    #[test]
    fn parse_date_rejects_non_iso_and_invalid_dates() {
        for bad in [
            "01/01/2000",
            "2000-01-01 12:30:00",
            "not-a-date",
            "2000-02-30",
            "2000-1-1",
            "+020-01-01",
            "",
        ] {
            assert_eq!(
                parse_date(bad),
                Err(BiorhythmError::InvalidBirthDate(bad.to_string())),
                "expected {bad:?} to fail"
            );
        }
    }

    #[test]
    fn compute_is_deterministic_with_as_of() {
        let as_of = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
        let result = compute("2000-01-01", Some(as_of)).unwrap();
        assert_approx(result.physical, 0.0, 0.01);
        assert_approx(result.emotional, 0.0, 0.01);
        assert_approx(result.intellectual, 0.0, 0.01);
    }

    #[test]
    fn compute_propagates_invalid_and_future_errors() {
        assert_eq!(
            compute("invalid", None),
            Err(BiorhythmError::InvalidBirthDate("invalid".to_string()))
        );
        let as_of = NaiveDate::from_ymd_opt(2000, 1, 1).unwrap();
        assert_eq!(
            compute("2099-01-01", Some(as_of)),
            Err(BiorhythmError::FutureBirthDate("2099-01-01".to_string()))
        );
    }
}
