# fs-module-runners

Where a run happens. A run (a build, a check, a workflow) is sent to a runner and its result is read back. One runner kind for every place: the local machine is a runner of the kind `local`; others are `github-actions` and later `fs-server`.
This module holds runners and dispatches only. A dispatch references the run it carries; it does not define a run kind. There is no word that approves, unlocks or signs anything.

State: sheet head 1 (description only, nothing runs yet). Prepared with the help of an AI assistant (Claude).

## The proof binary (temporary)

`crates/fs-runners-proof` is a TEMPORARY proof: it sends the check of one repository at one commit to the kind `local` (the build queue `fs-build`) and to the kind `github-actions` (the workflow files of `crates/fs-runners-proof/allow.txt`, dispatched with `gh`, the run read by id, its head commit must equal the asked commit, `lost` after the limit). It is replaced by the workflow run of the workflow module and has no logic beyond the rules of `fs-module-runners-natives`.

A run of `check-repository.yml` is NEVER the CI of the checked commit: the head commit of that run is the commit of this repository's main, the checked repository and commit are only in the run name and the summary. The kind `github-actions` and every reader of CI results must say so and never count such a run for the checked commit.
