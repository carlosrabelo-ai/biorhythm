#!/usr/bin/env bash
set -euo pipefail

BINARY_NAME="${BINARY_NAME:-biorhythm}"
PACKAGE_NAME="${PACKAGE_NAME:-$BINARY_NAME}"
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
TARGET_DIR="${TARGET_DIR:-$REPO_ROOT/target}"
SRC="$TARGET_DIR/release/$BINARY_NAME"
DIST_DIR="$REPO_ROOT/dist"
STAGE="$DIST_DIR/deb-root"

VERSION="${VERSION:-$(git -C "$REPO_ROOT" describe --tags --always --dirty 2>/dev/null || echo 0.0.0)}"
# Debian versions cannot have a leading "v" and must start with a digit.
VERSION="${VERSION#v}"
if [[ ! "$VERSION" =~ ^[0-9] ]]; then
  VERSION="0.0.0+${VERSION}"
fi

ARCH="$(dpkg --print-architecture 2>/dev/null || echo amd64)"
MAINTAINER="${MAINTAINER:-$(git -C "$REPO_ROOT" config user.email 2>/dev/null || echo unknown@localhost)}"
MAINTAINER_NAME="${MAINTAINER_NAME:-$(git -C "$REPO_ROOT" config user.name 2>/dev/null || echo Unknown)}"
DESCRIPTION="${DESCRIPTION:-Biorhythm calculator - physical, emotional, and intellectual cycles}"

if [ ! -x "$SRC" ]; then
  echo "error: missing binary: $SRC" >&2
  echo "hint:  run make build first" >&2
  exit 1
fi

if ! command -v dpkg-deb >/dev/null 2>&1; then
  echo "error: dpkg-deb not found (install dpkg)" >&2
  exit 1
fi

rm -rf "$STAGE"
install -d -m 755 "$STAGE/DEBIAN"
install -D -m 755 "$SRC" "$STAGE/usr/bin/$BINARY_NAME"

cat >"$STAGE/DEBIAN/control" <<EOF
Package: ${PACKAGE_NAME}
Version: ${VERSION}
Section: utils
Priority: optional
Architecture: ${ARCH}
Maintainer: ${MAINTAINER_NAME} <${MAINTAINER}>
Description: ${DESCRIPTION}
EOF

OUT="${DIST_DIR}/${PACKAGE_NAME}_${VERSION}_${ARCH}.deb"
mkdir -p "$DIST_DIR"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
rm -rf "$STAGE"

echo "Package ready: $OUT"
echo "Install with: sudo dpkg -i $OUT"
