# Changelog

Version = tag.

## 0.1.0

Working version, only lightly tested, may change.

- Crate `fs-module-runners-natives` (AI-assisted by Claude Sonnet 5.5; Added): the native rules as pure functions without dependencies: a full commit id (40 lowercase hex), the dispatch name from runner, run and attempt, the runner choice as a filter over whole label keys, the send checks (the consent the run's own word needs, a workflow only on the allow list at its pinned commit), the answer must belong to the asked commit, and the dispatch state moves forward only and becomes `lost` after the time limit. Unit tests in every module.

- The sheet (AI-assisted by Claude Sonnet 5.5; Added, data only): the kinds `runners` and `dispatches` with a closed word list (create, update, delete for runners; send, cancel for dispatches; no word approves, unlocks or signs anything). A dispatch references the run it carries and defines no run kind.

- First version (written with AI help, Claude Sonnet 5.5): the empty sheet module fs-module-runners with its CI callers; the sheet follows.
