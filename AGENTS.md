# AGENTS.md

Guidance for coding agents working in this repository.

## Overview

`biorhythm` is a Rust CLI and library crate that calculates physical (23-day), emotional (28-day), and intellectual (33-day) biorhythm cycles as percentages in `-100.0..=+100.0` from an ISO 8601 (`YYYY-MM-DD`) birth date.

## Project Layout

```
biorhythm/                     ← repository root
├── Makefile                   ← orchestrator only: delegates via $(MAKE) -C biorhythm
├── .cargo/
│   └── config.toml            ← sets [build] target-dir = "target" at repo root
├── .make/                     ← executable bash scripts called by biorhythm/Makefile
├── .gitignore                 ← minimal Rust ignores (target/, dist/, *.rs.bk)
├── target/                    ← Cargo build output (gitignored; release binary at target/release/biorhythm)
├── dist/                      ← .deb output directory (gitignored)
├── README.md                  ← English documentation (source of truth)
├── README-PT.md               ← Portuguese translation (must match README.md heading order)
└── biorhythm/                 ← Cargo package root
    ├── Cargo.toml             ← edition = "2024", dependency: chrono
    ├── Cargo.lock             ← committed application lockfile (do not gitignore)
    ├── Makefile               ← single-line recipes delegating to ../.make/*.sh
    ├── src/
    │   ├── main.rs            ← thin binary entry point (reads argv, locks stdio, calls cli::run)
    │   ├── lib.rs             ← public library API and re-exports
    │   ├── cli.rs             ← argument parsing, formatting, and exit codes
    │   ├── processor.rs       ← strict date parsing, day counting, sine-wave math
    │   └── errors.rs          ← BiorhythmError enum (InvalidBirthDate, FutureBirthDate)
    └── tests/
        └── integration_tests.rs
```

Key layout invariants:
- `.cargo/config.toml` lives at the repository root so Cargo resolves `target/` at the root regardless of whether commands run from the root, inside `biorhythm/`, via `--manifest-path`, or from an IDE (`rust-analyzer`). Never create a `bin/` directory or a nested `biorhythm/target/`.
- Commit `biorhythm/Cargo.lock`; do not add it to `.gitignore`.

## Commands

Always prefer `make` targets from the repository root:

```bash
make help                     # List available targets
make setup                    # Fetch crate dependencies
make check                    # Type-check all targets with cargo check
make test                     # Run unit and integration tests
make fmt                      # Format code with cargo fmt
make lint                     # Run cargo clippy --all-targets -- -D warnings
make quality                  # Run fmt, lint, and test in sequence
make build                    # Release-build binary into target/release/biorhythm
make run ARGS="2000-01-01"    # Execute target/release/biorhythm (requires prior make build)
make install                  # Install binary to ~/.local/bin (or $PREFIX/bin; requires make build)
make uninstall                # Remove installed binary from ~/.local/bin (or $PREFIX/bin)
make package                  # Build .deb into dist/ (requires make build)
make deb                      # Alias for package
make clean                    # Remove target/ and dist/
```

`install` and `package` intentionally do **not** depend on `build` — run `make build` first.

## Architecture & Contracts

- **Toolchain & dependencies:** Rust edition `2024`. Keep dependencies minimal: currently only `chrono` (`default-features = false, features = ["clock", "std"]`) with zero external CLI parsing crates.
- **Entry point & testability:** Keep `biorhythm/src/main.rs` thin. Keep CLI logic in `biorhythm/src/cli.rs::run(args, stdout, stderr)` accepting generic `impl Write` streams so CLI behavior stays unit-testable without spawning processes.
- **Strict date parsing:** `parse_date` accepts only exact `YYYY-MM-DD` dates (`10` ASCII bytes, `-` separators, valid calendar date). Reject time components, slashes, and invalid calendar dates with `BiorhythmError::InvalidBirthDate`.
- **Future date guard:** `days_since_birth` rejects birth dates after the reference date (`--as-of` or local today) with `BiorhythmError::FutureBirthDate`.
- **Exit codes & output format:**
  - `0`: valid run, `--help`, or `--version`. Standard output must preserve exact alignment:
    ```
    Physical biorhythm     : {:.2}
    Emotional biorhythm    : {:.2}
    Intellectual biorhythm : {:.2}
    ```
  - `1`: domain error (`InvalidBirthDate` / `FutureBirthDate`), written as `Error: <message>` to `stderr`.
  - `2`: CLI usage/argument error (missing `<birth_date>`, unknown flag, missing `--as-of` value, extra positional arg), written to `stderr`.
- **Quality gate:** All changes must pass `make quality` (`cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and all unit + integration tests) with zero warnings.

## Automation & Packaging Rules

- Root `Makefile` is an orchestrator only (`$(MAKE) -C biorhythm <target>`). Put no `cargo` commands directly in the root `Makefile`.
- `biorhythm/Makefile` delegates each target via one line to `../.make/<script>.sh`.
- Every script in `.make/` must start with `#!/usr/bin/env bash` and `set -euo pipefail`, and remain executable (`chmod +x`).
- System-wide installation uses `make package` (`.deb` installing to `/usr/bin/biorhythm`). Do not add `install-system`, `uninstall-system`, or `SYSTEM=1` branches.

## Documentation & Git Hygiene

- Keep `README.md` (English source of truth) and `README-PT.md` (Portuguese) synchronized with identical section structure and heading order. Verify with `diff <(grep "^[#]" README.md | sed "s/ .*//") <(grep "^[#]" README-PT.md | sed "s/ .*//")`.
- Keep `.gitignore` minimal (`target/`, `dist/`, `*.rs.bk`).
- Before concluding any task, run `make quality` (and `make build` / `make package` when build or packaging files changed) and verify `git status`.
