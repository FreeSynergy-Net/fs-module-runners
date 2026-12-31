# Changelog

Version = tag.

## Unreleased

- Workflow (AI-assisted by Claude Sonnet 5.5; Changed, comment only): `verify-rpm-repo.yml` states that a proof counts only from a run on main, because a run on another branch reads that branch's key fingerprint file.

- Workflow and scripts (AI-assisted by Claude Sonnet 5.5; Changed, security): `verify-rpm-repo.yml` pins the release key: the key downloaded from `gpgkey_url` must be exactly the FreeSynergy release key (primary 16A4A3EE563AEF51FCF0C55DED7B57C4A1904342, kept as data in `data/release-key-fingerprint.txt`, changed only by a reviewed commit; no workflow input overrides it; the checked fingerprint is printed in the step summary); `scripts/check-key-fingerprint.sh` refuses a different key, a keyring with an extra key, a malformed fingerprint and an empty file, and dnf then uses the checked file instead of a second download; `scripts/test_check_key_fingerprint.sh` runs the rows (including the wrong-key row) first in every run.

- Workflow (AI-assisted by Claude Sonnet 5.5; Added): `verify-rpm-repo.yml` (workflow_dispatch, read only, no secrets): in a Fedora container pinned by digest, dnf5 reads an rpm repository directory and `repoquery` must find the named package; with `repo_gpgcheck` on, dnf itself checks `repomd.xml.asc` against the given key, so a missing or wrong metadata signature stops the run. The rpm half of the publish proof.

## 0.1.0

Working version, only lightly tested, may change.

- Binary `fs-runners-proof` (AI-assisted by Claude Sonnet 5.5; Added, TEMPORARY proof): sends the check of one repository at one commit to the kind `local` and to the kind `github-actions` and prints the state of every dispatch; only the allow-listed workflows at the listed commit are dispatched; the result is read by run id and must belong to the asked commit; a run past the limit is `lost`.

- Crate `fs-module-runners-natives` (AI-assisted by Claude Sonnet 5.5; Added): the native rules as pure functions without dependencies: a full commit id (40 lowercase hex), the dispatch name from runner, run and attempt, the runner choice as a filter over whole label keys, the send checks (the consent the run's own word needs, a workflow only on the allow list at its pinned commit), the answer must belong to the asked commit, and the dispatch state moves forward only and becomes `lost` after the time limit. Unit tests in every module.

- The sheet (AI-assisted by Claude Sonnet 5.5; Added, data only): the kinds `runners` and `dispatches` with a closed word list (create, update, delete for runners; send, cancel for dispatches; no word approves, unlocks or signs anything). A dispatch references the run it carries and defines no run kind.

- First version (written with AI help, Claude Sonnet 5.5): the empty sheet module fs-module-runners with its CI callers; the sheet follows.
