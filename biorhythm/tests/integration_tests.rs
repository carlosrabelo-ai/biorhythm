//! Integration tests for the `biorhythm` library API and CLI binary.

use std::process::Command;

use biorhythm::{BiorhythmError, calculate_biorhythm, compute, parse_date};

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_biorhythm"))
}

#[test]
fn library_api_computes_cycles() {
    let as_of = parse_date("2000-01-12").unwrap();
    let result = compute("2000-01-01", Some(as_of)).unwrap();
    let tuple = calculate_biorhythm(11);
    assert!((result.physical - tuple.0).abs() < f64::EPSILON);
    assert!((result.emotional - tuple.1).abs() < f64::EPSILON);
    assert!((result.intellectual - tuple.2).abs() < f64::EPSILON);

    assert_eq!(
        compute("invalid", Some(as_of)),
        Err(BiorhythmError::InvalidBirthDate("invalid".to_string()))
    );
    assert_eq!(
        compute("2099-01-01", Some(as_of)),
        Err(BiorhythmError::FutureBirthDate("2099-01-01".to_string()))
    );
}

#[test]
fn cli_valid_date_and_as_of_outputs_expected_percentages() {
    let output = bin()
        .args(["2000-01-01", "--as-of", "2000-01-12"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(
        stdout,
        "Physical biorhythm     : 13.62\nEmotional biorhythm    : 62.35\nIntellectual biorhythm : 86.60\n"
    );
}

#[test]
fn cli_same_day_outputs_zero() {
    let output = bin()
        .args(["2000-01-01", "--as-of", "2000-01-01"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Physical biorhythm     : 0.00"));
    assert!(stdout.contains("Emotional biorhythm    : 0.00"));
    assert!(stdout.contains("Intellectual biorhythm : 0.00"));
}

#[test]
fn cli_no_args_exits_two() {
    let output = bin().output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("birth_date") || stderr.to_lowercase().contains("required"));
}

#[test]
fn cli_invalid_birth_date_exits_one() {
    let output = bin().arg("not-a-date").output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Error: invalid birth date: not-a-date"));
}

#[test]
fn cli_future_birth_date_exits_one() {
    let output = bin()
        .args(["2099-01-01", "--as-of", "2000-01-01"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Error: birth date is in the future: 2099-01-01"));
}

#[test]
fn cli_invalid_as_of_exits_one() {
    let output = bin()
        .args(["2000-01-01", "--as-of", "bad"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(stderr.contains("Error: invalid birth date: bad"));
}

#[test]
fn cli_help_and_version_exit_zero() {
    let help = bin().arg("--help").output().unwrap();
    assert_eq!(help.status.code(), Some(0));
    assert!(
        String::from_utf8(help.stdout)
            .unwrap()
            .contains("Usage: biorhythm")
    );

    let version = bin().arg("--version").output().unwrap();
    assert_eq!(version.status.code(), Some(0));
    assert!(
        String::from_utf8(version.stdout)
            .unwrap()
            .starts_with("biorhythm ")
    );
}
