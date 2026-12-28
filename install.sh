#!/bin/sh
# ctxscrub installer (Linux/macOS): downloads the latest GitHub release
# archive for this platform, verifies SHA256SUMS.txt, installs to
# ${CTXSCRUB_INSTALL_DIR:-$HOME/.local/bin}.
set -eu
REPO="xiaoyuzhou21/ctxscrub"
INSTALL_DIR="${CTXSCRUB_INSTALL_DIR:-$HOME/.local/bin}"
os="$(uname -s)"
arch="$(uname -m)"
case "$os/$arch" in
  Linux/x86_64) label="linux-x86_64" ;;
  Linux/aarch64|Linux/arm64) label="linux-arm64" ;;
  Darwin/arm64) label="macos-arm64" ;;
  Darwin/x86_64) label="macos-x86_64" ;;
  *) echo "unsupported platform: $os/$arch (build from source: cargo build --release)" >&2; exit 1 ;;
esac
tag="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | sed -n 's/.*"tag_name": *"\([^"]*\)".*/\1/p' | head -n1)"
[ -n "$tag" ] || { echo "could not resolve latest release" >&2; exit 1; }
archive="ctxscrub-$tag-$label.tar.gz"
base="https://github.com/$REPO/releases/download/$tag"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT
echo "downloading $archive ($tag)..."
curl -fsSL "$base/$archive" -o "$tmp/$archive"
curl -fsSL "$base/SHA256SUMS.txt" -o "$tmp/SHA256SUMS.txt"
(cd "$tmp" && grep " $archive\$" SHA256SUMS.txt | sha256sum -c - 2>/dev/null) \
  || (cd "$tmp" && grep " $archive\$" SHA256SUMS.txt | shasum -a 256 -c -)
tar -xzf "$tmp/$archive" -C "$tmp"
mkdir -p "$INSTALL_DIR"
install -m 0755 "$tmp/ctxscrub-$tag-$label/ctxscrub" "$INSTALL_DIR/ctxscrub"
echo "installed: $INSTALL_DIR/ctxscrub"
"$INSTALL_DIR/ctxscrub" --version
case ":$PATH:" in *":$INSTALL_DIR:"*) ;; *) echo "note: $INSTALL_DIR is not on PATH" ;; esac
