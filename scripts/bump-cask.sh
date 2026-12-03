#!/bin/sh
# Points a Homebrew cask file at a release: rewrites its version and sha256 lines in place.
#
#   scripts/bump-cask.sh <version> <sha256> <path/to/eq.rb>
#
# Used by .github/workflows/cask.yml to update dylenq/homebrew-tap when a release is
# published. Exits non-zero, leaving the file untouched, unless the file has exactly one
# version line and one sha256 line.
set -eu
[ $# -eq 3 ] || { echo "usage: $0 <version> <sha256> <cask file>" >&2; exit 2; }
version=$1
sha=$2
cask=$3

printf '%s\n' "$version" | grep -Eq '^[0-9]+\.[0-9]+\.[0-9]+$' ||
    { echo "not a version: $version" >&2; exit 1; }
printf '%s\n' "$sha" | grep -Eq '^[0-9a-f]{64}$' ||
    { echo "not a SHA-256 checksum: $sha" >&2; exit 1; }
[ -f "$cask" ] || { echo "no such file: $cask" >&2; exit 1; }

for key in version sha256; do
    count=$(grep -Ec "^  $key \"[^\"]*\"\$" "$cask" || true)
    [ "$count" -eq 1 ] || { echo "$cask has $count $key lines, expected 1" >&2; exit 1; }
done

tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
sed -E \
    -e "s/^  version \"[^\"]*\"\$/  version \"$version\"/" \
    -e "s/^  sha256 \"[^\"]*\"\$/  sha256 \"$sha\"/" \
    "$cask" > "$tmp"
cat "$tmp" > "$cask"
echo "$cask: version $version, sha256 $sha"
