#!/usr/bin/env bash
# Rows of check-key-fingerprint.sh with throw-away keys: the right key passes; a wrong key, a keyring that holds an extra key, a bad fingerprint and an empty file are refused.
set -uo pipefail
here=$(cd "$(dirname "$0")" && pwd); s="$here/check-key-fingerprint.sh"
t=$(mktemp -d); trap 'rm -rf "$t"' EXIT; fails=0
mk() { # name -> $t/name.asc and prints the primary fingerprint
  local h="$t/h-$1"; mkdir -m 700 "$h"
  GNUPGHOME="$h" gpg --batch --quiet --passphrase '' --quick-generate-key "row $1 <$1@example.invalid>" ed25519 sign never 2>/dev/null
  GNUPGHOME="$h" gpg --batch --quiet --armor --export > "$t/$1.asc"
  GNUPGHOME="$h" gpg --batch --with-colons --list-keys 2>/dev/null | awk -F: '$1=="fpr"{print $10; exit}'
}
row() { local name=$1 want=$2; shift 2; if "$@" >"$t/out" 2>&1; then got=0; else got=1; fi; if [ "$got" = "$want" ]; then echo "ok   $name"; else echo "FAIL $name (rc-class $got, wanted $want)"; sed 's/^/     /' "$t/out"; fails=$((fails+1)); fi; }
A=$(mk a); mk b >/dev/null; cat "$t/a.asc" "$t/b.asc" > "$t/ab.asc"; : > "$t/empty.asc"
row "the pinned key passes" 0 bash "$s" "$t/a.asc" "$A"
row "a different key is refused (the wrong-key row)" 1 bash "$s" "$t/b.asc" "$A"
row "a keyring with an extra key is refused" 1 bash "$s" "$t/ab.asc" "$A"
row "a lowercase fingerprint is refused" 1 bash "$s" "$t/a.asc" "$(tr 'A-F' 'a-f' <<<"$A")"
row "a short fingerprint is refused" 1 bash "$s" "$t/a.asc" "${A:0:20}"
row "an empty key file is refused" 1 bash "$s" "$t/empty.asc" "$A"
[ "$fails" = 0 ] && echo "test_check_key_fingerprint: all ok" || { echo "test_check_key_fingerprint: $fails FAILED"; exit 1; }
