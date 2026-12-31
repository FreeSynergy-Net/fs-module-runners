#!/usr/bin/env bash
# check-key-fingerprint.sh <key file> <expected primary fingerprint>
# The key file may hold several keys (a keyring export): EVERY primary key in it must be the expected one, and there must be at least one.
# A different key, an extra key, or a fingerprint of the wrong shape is refused (exit 1). Reads only; uses a throw-away GNUPGHOME.
set -euo pipefail
key=${1:?key file}; want=${2:?expected fingerprint}
[[ "$want" =~ ^[0-9A-F]{40}$ ]] || { echo "::error::the expected fingerprint must be 40 uppercase hex digits"; exit 1; }
[ -s "$key" ] || { echo "::error::the key file is empty or missing"; exit 1; }
home=$(mktemp -d); trap 'rm -rf "$home"' EXIT; chmod 700 "$home"
mapfile -t fprs < <(GNUPGHOME="$home" gpg --batch --quiet --with-colons --import-options show-only --import "$key" 2>/dev/null | awk -F: '$1=="pub"{p=1;next} $1=="fpr"&&p{print $10;p=0}')
[ "${#fprs[@]}" -ge 1 ] || { echo "::error::the key file holds no readable public key"; exit 1; }
for f in "${fprs[@]}"; do
  [ "$f" = "$want" ] || { echo "::error::the key file holds a primary key $f, not the pinned $want"; exit 1; }
done
echo "key ok: ${#fprs[@]} primary key(s), all $want"
