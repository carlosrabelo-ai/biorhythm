//! Domain error types for the biorhythm calculator.

use std::error::Error;
use std::fmt;

/// Errors returned during date parsing and biorhythm calculation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BiorhythmError {
    /// Raised when a date string does not match valid `YYYY-MM-DD` format.
    InvalidBirthDate(String),
    /// Raised when the birth date is after the reference date.
    FutureBirthDate(String),
}

impl BiorhythmError {
    /// Returns the raw date string associated with the error.
    pub fn value(&self) -> &str {
        match self {
            Self::InvalidBirthDate(value) | Self::FutureBirthDate(value) => value,
        }
    }
}

impl fmt::Display for BiorhythmError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidBirthDate(value) => write!(f, "invalid birth date: {value}"),
            Self::FutureBirthDate(value) => write!(f, "birth date is in the future: {value}"),
        }
    }
}

impl Error for BiorhythmError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_birth_date_formats_and_exposes_value() {
        let err = BiorhythmError::InvalidBirthDate("bad-date".to_string());
        assert_eq!(err.value(), "bad-date");
        assert_eq!(err.to_string(), "invalid birth date: bad-date");
    }

    #[test]
    fn future_birth_date_formats_and_exposes_value() {
        let err = BiorhythmError::FutureBirthDate("2099-01-01".to_string());
        assert_eq!(err.value(), "2099-01-01");
        assert_eq!(err.to_string(), "birth date is in the future: 2099-01-01");
    }

    #[test]
    fn implements_std_error() {
        let invalid: Box<dyn Error> = Box::new(BiorhythmError::InvalidBirthDate("x".to_string()));
        let future: Box<dyn Error> = Box::new(BiorhythmError::FutureBirthDate("y".to_string()));
        assert!(invalid.to_string().contains("invalid birth date"));
        assert!(future.to_string().contains("birth date is in the future"));
    }
}
