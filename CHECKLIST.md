# CHECKLIST fs-module-runners

- [ ] 29.12. Natives, done as pure rules in `crates/fs-module-runners-natives` (commit check, dispatch name, runner choice, send consent and allow list, state and `lost`); open: the composition root that reads the host and calls them, and the kind packages.
- [ ] 29.12. Kit rows with a fake connection per kind and the row "the word list is closed: no approve word" .
- [ ] 29.12. Kind `local` first (hands the run to fs-module-build); then github-actions (read-only first, dispatch second); fs-server later. Proof run steps: one small module on Linux + Windows, more repositories, more checks, a release dry run of the small module.
- [ ] 29.12. `connection` (runner), `run` and `result` (dispatch) are plain text references today: make them real references; `run` and `result` point to one of two targets (a build-run or a workflow run), which the sheet grammar must allow or a card for the host.
- [ ] 29.12. `send` refuses a commit that is not 40 hex characters; the dispatch name is composed from runner, run and attempt.
- [ ] 29.12. The labels and the runner kinds are registry keys: the two registries (labels, runner kinds) as cards of their own.
- [ ] 29.12. Land and tag only after the repo-init CI head of this repository is on main.
- [ ] 29.12. German text file (de.mf2), samples, metainfo, icon, the catalog files: when the module is created as a repository.
- [ ] 30.12. The result of the kind `local` references the build run object (its id) of the build queue, not copied text; the build queue binary comes from configuration, not from a guessed name on the path.
- [ ] 30.12. A dispatch references the workflow run record (subject, consent, result) of the workflow module; the proof binary is replaced by that run.
