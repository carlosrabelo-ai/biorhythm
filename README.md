# Biorhythm

Biorhythm calculator that computes the physical, emotional, and intellectual cycles from a given birth date.

## Highlights

- Computes three biorhythm cycles: physical (23 days), emotional (28 days), and intellectual (33 days)
- Accepts dates in YYYY-MM-DD (ISO 8601) format
- Rejects invalid and future birth dates
- Returns values as percentages ranging from -100 to +100
- Optional `--as-of` reference date for deterministic calculations
- Written in Rust with Cargo, rustfmt, and clippy quality checks
- Installable binary via `make install` and `.deb` packaging via `make package`

## Prerequisites

- **Rust toolchain (Cargo & rustc)** — required to build from source; [install via rustup](https://rustup.rs/)
- **dpkg-deb** — optional, required only for `make package` / `make deb`

## Installation

### Build from Source

```bash
git clone https://github.com/carlosrabelo/biorhythm.git
cd biorhythm
make build
```

Install to `~/.local/bin` (default), or set `PREFIX` for a custom prefix. System-wide install is via a `.deb`:

```bash
make install
make uninstall
make package   # build .deb into dist/
sudo dpkg -i dist/*.deb
```

## Usage

```bash
./target/release/biorhythm 2000-01-01 --as-of 2000-01-12
# Physical biorhythm     : 13.62
# Emotional biorhythm    : 62.35
# Intellectual biorhythm : 86.60
```

Omit `--as-of` to use today as the reference date:

```bash
./target/release/biorhythm 2000-01-01
```

Or after `make install`:

```bash
biorhythm 2000-01-01
biorhythm 2000-01-01 --as-of 2020-06-15
```

## Project Layout

```
biorhythm/           # Rust Cargo package (Cargo.toml, sources, tests)
.cargo/              # Cargo config pointing target/ to repo root
.make/               # Automation scripts
Makefile             # Root orchestrator Makefile
```

## Development

```bash
make build             # Release-build binary into target/release/biorhythm
make test              # Run cargo test
make quality           # Format, clippy, and test
make install           # Install binary to ~/.local/bin
make uninstall         # Remove from ~/.local/bin
make package           # Build .deb into dist/ (binary at /usr/bin)
make deb               # Alias for package
```

## License

This project is licensed under the MIT License — see [LICENSE](LICENSE) for details.
