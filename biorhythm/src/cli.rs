//! Command-line interface for the biorhythm calculator.

use std::io::Write;

use crate::processor::{compute, parse_date};

const VERSION: &str = env!("CARGO_PKG_VERSION");

const USAGE: &str = "\
Usage: biorhythm [--as-of YYYY-MM-DD] <birth_date>

Biorhythm calculator - compute physical, emotional, and intellectual cycles from a birth date

Arguments:
  <birth_date>          Birth date in YYYY-MM-DD format

Options:
  --as-of YYYY-MM-DD   Reference date for the calculation (default: today)
  -h, --help            Print help
  -V, --version         Print version
";

/// Parses CLI arguments, computes biorhythms, writes output, and returns an exit code.
pub fn run(args: &[String], stdout: &mut impl Write, stderr: &mut impl Write) -> u8 {
    let mut birth_date: Option<String> = None;
    let mut as_of_raw: Option<String> = None;
    let mut positional_only = false;
    let mut i = 0;

    while i < args.len() {
        let arg = &args[i];
        if !positional_only && arg == "--" {
            positional_only = true;
            i += 1;
            continue;
        }

        if !positional_only && (arg == "-h" || arg == "--help") {
            let _ = write!(stdout, "{USAGE}");
            return 0;
        }

        if !positional_only && (arg == "-V" || arg == "--version") {
            let _ = writeln!(stdout, "biorhythm {VERSION}");
            return 0;
        }

        if !positional_only && arg == "--as-of" {
            if i + 1 >= args.len() {
                let _ = writeln!(stderr, "error: argument --as-of: expected one argument");
                let _ = write!(stderr, "{USAGE}");
                return 2;
            }
            as_of_raw = Some(args[i + 1].clone());
            i += 2;
            continue;
        }

        if !positional_only && let Some(val) = arg.strip_prefix("--as-of=") {
            as_of_raw = Some(val.to_string());
            i += 1;
            continue;
        }

        if !positional_only && arg.starts_with('-') && arg != "-" {
            let _ = writeln!(stderr, "error: unrecognized arguments: {arg}");
            let _ = write!(stderr, "{USAGE}");
            return 2;
        }

        if birth_date.is_none() {
            birth_date = Some(arg.clone());
        } else {
            let _ = writeln!(stderr, "error: unrecognized arguments: {arg}");
            let _ = write!(stderr, "{USAGE}");
            return 2;
        }

        i += 1;
    }

    let Some(birth_date_str) = birth_date else {
        let _ = writeln!(
            stderr,
            "error: the following arguments are required: birth_date"
        );
        let _ = write!(stderr, "{USAGE}");
        return 2;
    };

    let as_of = match as_of_raw {
        Some(raw) => match parse_date(&raw) {
            Ok(date) => Some(date),
            Err(err) => {
                let _ = writeln!(stderr, "Error: {err}");
                return 1;
            }
        },
        None => None,
    };

    let result = match compute(&birth_date_str, as_of) {
        Ok(res) => res,
        Err(err) => {
            let _ = writeln!(stderr, "Error: {err}");
            return 1;
        }
    };

    let _ = writeln!(stdout, "Physical biorhythm     : {:.2}", result.physical);
    let _ = writeln!(stdout, "Emotional biorhythm    : {:.2}", result.emotional);
    let _ = writeln!(
        stdout,
        "Intellectual biorhythm : {:.2}",
        result.intellectual
    );

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn invoke(args: &[&str]) -> (u8, String, String) {
        let owned: Vec<String> = args.iter().map(|s| (*s).to_string()).collect();
        let mut stdout = Vec::new();
        let mut stderr = Vec::new();
        let code = run(&owned, &mut stdout, &mut stderr);
        (
            code,
            String::from_utf8(stdout).unwrap(),
            String::from_utf8(stderr).unwrap(),
        )
    }

    #[test]
    fn valid_date_prints_three_lines() {
        let (code, out, err) = invoke(&["2000-01-01", "--as-of", "2000-01-01"]);
        assert_eq!(code, 0);
        assert!(err.is_empty());
        assert!(out.contains("Physical biorhythm"));
        assert!(out.contains("Emotional biorhythm"));
        assert!(out.contains("Intellectual biorhythm"));
        assert!(out.contains("0.00"));
    }

    #[test]
    fn as_of_equals_and_before_birth_date() {
        let (code, out, err) = invoke(&["--as-of=2000-01-12", "2000-01-01"]);
        assert_eq!(code, 0);
        assert!(err.is_empty());
        assert_eq!(
            out,
            "Physical biorhythm     : 13.62\nEmotional biorhythm    : 62.35\nIntellectual biorhythm : 86.60\n"
        );
    }

    #[test]
    fn missing_birth_date_exits_two() {
        let (code, out, err) = invoke(&[]);
        assert_eq!(code, 2);
        assert!(out.is_empty());
        assert!(err.contains("birth_date") && err.to_lowercase().contains("required"));
    }

    #[test]
    fn missing_as_of_value_exits_two() {
        let (code, out, err) = invoke(&["2000-01-01", "--as-of"]);
        assert_eq!(code, 2);
        assert!(out.is_empty());
        assert!(err.contains("--as-of"));
    }

    #[test]
    fn unknown_flag_exits_two() {
        let (code, out, err) = invoke(&["--unknown"]);
        assert_eq!(code, 2);
        assert!(out.is_empty());
        assert!(err.contains("--unknown"));
    }

    #[test]
    fn extra_positional_arg_exits_two() {
        let (code, out, err) = invoke(&["2000-01-01", "2000-01-02"]);
        assert_eq!(code, 2);
        assert!(out.is_empty());
        assert!(err.contains("2000-01-02"));
    }

    #[test]
    fn invalid_date_exits_one() {
        let (code, out, err) = invoke(&["not-a-date"]);
        assert_eq!(code, 1);
        assert!(out.is_empty());
        assert!(err.contains("Error:"));
        assert!(err.contains("not-a-date"));
    }

    #[test]
    fn future_date_exits_one() {
        let (code, out, err) = invoke(&["2099-01-01", "--as-of", "2000-01-01"]);
        assert_eq!(code, 1);
        assert!(out.is_empty());
        assert!(err.contains("future"));
    }

    #[test]
    fn invalid_as_of_exits_one() {
        let (code, out, err) = invoke(&["2000-01-01", "--as-of", "bad"]);
        assert_eq!(code, 1);
        assert!(out.is_empty());
        assert!(err.contains("Error:"));
    }

    #[test]
    fn help_and_version_exit_zero() {
        let (code, out, err) = invoke(&["--help"]);
        assert_eq!(code, 0);
        assert!(err.is_empty());
        assert!(out.contains("Usage: biorhythm"));

        let (code, out, err) = invoke(&["--version"]);
        assert_eq!(code, 0);
        assert!(err.is_empty());
        assert!(out.starts_with("biorhythm "));
    }
}
