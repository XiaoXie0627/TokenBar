#!/usr/bin/env bash
# Build from the repository root or any working directory.
set -euo pipefail
root=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
cd "$root/src-tauri"
if [[ $(uname -sm) != "Linux x86_64" ]]; then
  echo "Run this build on Ubuntu amd64." >&2
  exit 1
fi
for tool in cargo python3 pkg-config dpkg-deb desktop-file-validate; do
  command -v "$tool" >/dev/null || { echo "Missing $tool. See the Ubuntu prerequisites in README.md." >&2; exit 1; }
done
if ! pkg-config --exists webkit2gtk-4.1 gtk+-3.0 librsvg-2.0; then
  echo "Install libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev and libayatana-appindicator3-dev." >&2
  exit 1
fi
if command -v cargo-tauri >/dev/null; then
  cli=(cargo tauri)
elif command -v tauri >/dev/null; then
  cli=(tauri)
elif command -v npx >/dev/null; then
  cli=(npx --yes --package=@tauri-apps/cli@2.13.1 tauri)
else
  echo 'Install Tauri CLI with cargo install tauri-cli --version "^2" --locked' >&2
  exit 1
fi
version=$(python3 -c 'import json; print(json.load(open("tauri.conf.json"))["version"])')
name="TokenBar_${version}_amd64.deb"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$PWD/target}"
"${cli[@]}" build --bundles deb -- --locked
deb="$CARGO_TARGET_DIR/release/bundle/deb/$name"
test "$(dpkg-deb -f "$deb" Package)" = token-bar
test "$(dpkg-deb -f "$deb" Architecture)" = amd64
test "$(dpkg-deb -f "$deb" Version)" = "$version"
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT
dpkg-deb -x "$deb" "$stage"
test -x "$stage/usr/bin/tokenbar"
desktop="$stage/usr/share/applications/TokenBar.desktop"
desktop-file-validate "$desktop"
grep -Eq '^Exec=(/usr/bin/)?tokenbar( |$)' "$desktop"
if [[ ${TOKENBAR_SMOKE:-0} == 1 ]]; then
  bash "$root/scripts/ci-linux-smoke.sh" "$stage/usr/bin/tokenbar"
fi
mkdir -p "$root/dist"
install -m 0644 "$deb" "$root/dist/$name"
echo "Verified $root/dist/$name"
