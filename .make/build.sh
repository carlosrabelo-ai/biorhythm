#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "$0")/../biorhythm" && pwd)"
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET_DIR="${TARGET_DIR:-$REPO_ROOT/target}"
BINARY_NAME="${BINARY_NAME:-biorhythm}"
CARGO="${CARGO:-cargo}"

echo "Building $BINARY_NAME..."
$CARGO build --release --manifest-path "$ROOT_DIR/Cargo.toml"
echo "Done: $TARGET_DIR/release/$BINARY_NAME"
