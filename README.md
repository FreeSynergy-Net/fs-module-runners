# fs-module-runners

Where a run happens. A run (a build, a check, a workflow) is sent to a runner and its result is read back. One runner kind for every place: the local machine is a runner of the kind `local`; others are `github-actions` and later `fs-server`.
This module holds runners and dispatches only. A dispatch references the run it carries; it does not define a run kind. There is no word that approves, unlocks or signs anything.

State: sheet head 1 (description only, nothing runs yet). Prepared with the help of an AI assistant (Claude).
