#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../biorhythm" && pwd)"
CARGO="${CARGO:-cargo}"

$CARGO test --manifest-path "$ROOT_DIR/Cargo.toml" "$@"
