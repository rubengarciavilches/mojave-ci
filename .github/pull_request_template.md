<!--
Read https://github.com/phase-1ne/mojave-ci/blob/main/CONTRIBUTING.md first.
Keep the pull request to one change, or bundle small fixes of the same kind in
one area with one commit each. Please keep at most three open at a time. These
comments don't show up in the finished text, so you can leave them in.
-->

## Problem

<!-- What is wrong or missing? Link the issue: "Fixes #123" or "Part of #123". -->

## Change

<!--
What does this change, and how?
If you bring over work from nv-rs, link it and keep its author on the commits.
-->

## Original game

<!--
If this changes the game: what does the original (PC version 1.4.0.525) do
here, and how do you know? MCI 1.0 behaves like the original, bugs included,
so a fix for a problem the original has too doesn't go into MCI 1.0.
Otherwise write "Not a game change".
-->

## Tested

<!--
List what you ran, on which system, and the results. The commands are under
https://github.com/phase-1ne/mojave-ci/blob/main/CONTRIBUTING.md#checks
CI does not test the engine crates on a pull request. For engine changes, say what
you built and tested yourself. Also say what you did not test.

For game code, show the same comparison with the original before and after your
change, and name what nothing can check yet. If you can't run the original, say
so and a maintainer runs the comparisons. The rules are under
https://github.com/phase-1ne/mojave-ci/blob/main/CONTRIBUTING.md#changes-to-the-games-behavior
-->

## AI disclosure

<!--
Name each model and version, and what it did, including reviews.
Codex, OpenCode or Claude Code is a tool, not a model. Write "None" if you used
no AI. CONTRIBUTING.md lists the models we accept for generated code. We don't
review generated code without the model and version, and we close pull requests
with code from other models unless we've evaluated them for that task beforehand.
-->

## Before you submit

- [ ] I reviewed the whole change, resolved the issues I know of and believe it is ready to merge.
- [ ] It contains no game files, saves, recordings, raw decompiler output, credentials or personal data.
- [ ] Code translated from the game or taken from another project, and names or types from debug symbols, are marked in the source. Any third-party notice is included. [LEGAL.md](https://github.com/phase-1ne/mojave-ci/blob/main/LEGAL.md) shows how we record it.
