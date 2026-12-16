#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
temp="$(mktemp -d)"
trap 'rm -rf "$temp"' EXIT
mkdir -p "$temp/work" "$temp/outputs"
cp "$root"/tools/{build.mjs,merge.py,map.html,v2.html} "$temp/work/"
cd "$temp/work"
fetch_source() {
  git init -q "$1"
  git -C "$1" fetch -q --depth=1 "https://github.com/$2.git" "$3"
  git -C "$1" checkout -q --detach FETCH_HEAD
  test "$(git -C "$1" rev-parse HEAD)" = "$3"
}
fetch_source repo WillieDaWonka/companion-module-digico-s 88e73fb0ecac5ae2c180e32b24c7fc5f09fbd74d
fetch_source hijack pob31/S21_HiJack ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e
(cd repo && node ../build.mjs)
(cd hijack && python3 ../merge.py)
python3 "$root/tools/verify.py" "$temp/outputs"
if [[ "${1:-}" == --write ]]; then
  cp "$temp"/outputs/* "$root/maps/"
else
  diff -ru "$root/maps" "$temp/outputs"
  echo "Rebuilt files match the committed reference."
fi
