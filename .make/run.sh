#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET_DIR="${TARGET_DIR:-$REPO_ROOT/target}"
BINARY_NAME="${BINARY_NAME:-biorhythm}"
BIN="$TARGET_DIR/release/$BINARY_NAME"

if [ ! -x "$BIN" ]; then
    echo "Binary not found: $BIN" >&2
    echo "Run 'make build' first." >&2
    exit 1
fi

exec "$BIN" "$@"
