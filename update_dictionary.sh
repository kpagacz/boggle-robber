#!/bin/bash
# Replaces the dictionary with the latest one from sjp.pl, if there is a newer
# one. Changes nothing if it is up to date or the download looks wrong.
set -euo pipefail
cd "$(dirname "$0")"
export LC_ALL=C.UTF-8

URL="${SJP_URL:-https://sjp.pl/sl/growy/}"
WORDS=heist/src/rsc/slowa.txt
VERSION=heist/src/rsc/sjp-version

fail() { echo "error: $*" >&2; exit 1; }
fetch() { curl -fsSL --retry 3 --retry-delay 5 --connect-timeout 15 --max-time 180 "$1" -o "$2"; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

current=$(cat "$VERSION" 2>/dev/null || echo 0)
fetch "$URL" "$tmp/page.html"
latest=$(grep -oE 'sjp-[0-9]{8}\.zip' "$tmp/page.html" | grep -oE '[0-9]{8}' | sort -u | tail -n 1 || true)
[ -n "$latest" ] || fail "no sjp-YYYYMMDD.zip link on $URL, has the page changed?"

if [ "$latest" -le "$current" ]; then
  echo "up to date: sjp-$current"
  exit 0
fi

echo "new dictionary: sjp-$latest (have sjp-$current)"
fetch "${URL}sjp-$latest.zip" "$tmp/sjp.zip"
unzip -p "$tmp/sjp.zip" slowa.txt >"$tmp/slowa.txt" || fail "can't unpack slowa.txt"

# One word per line, letters only. The words end up in the page's HTML.
iconv -f UTF-8 -t UTF-8 "$tmp/slowa.txt" >/dev/null || fail "not valid UTF-8"
bad=$(grep -cvP '^\p{L}+\r?$' "$tmp/slowa.txt" || true)
[ "$bad" -eq 0 ] || fail "$bad lines are not plain words"

# GitHub rejects files over 100 MB
[ "$(stat -c %s "$tmp/slowa.txt")" -lt 95000000 ] || fail "file is too big for GitHub"

# A normal update drops 1-2% of the words
tr -d '\r' <"$WORDS" | LC_ALL=C sort -u >"$tmp/old"
tr -d '\r' <"$tmp/slowa.txt" | LC_ALL=C sort -u >"$tmp/new"
total=$(wc -l <"$tmp/old")
removed=$(LC_ALL=C comm -23 "$tmp/old" "$tmp/new" | wc -l)
added=$(LC_ALL=C comm -13 "$tmp/old" "$tmp/new" | wc -l)
[ $((removed * 10)) -lt "$total" ] || fail "$removed of $total words would disappear, not updating"
[ $((added * 4)) -lt "$total" ] || fail "$added words would be added to $total, not updating"

cp "$tmp/slowa.txt" "$WORDS"
echo "$latest" >"$VERSION"
echo "updated to sjp-$latest: $added words added, $removed removed"
