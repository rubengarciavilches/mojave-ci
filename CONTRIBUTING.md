# Contributing

Browse [open issues](https://github.com/phase-1ne/mojave-ci/issues).
Check the replies and comment on the issue to claim work. For a new idea,
open an issue or discuss it on [Discord](https://discord.gg/c4G6PZBrdK).

Players and mod authors can help with a short reproduction. Include what
you expected, what happened, your build, platform and relevant mods.
Keep game files, private saves, credentials and personal data out of reports,
tests and commits.

## Where to start

We’re working on [Project Purity](README.md#roadmap), the plan for
MCI 1.0. Fixes that bring MCI closer to vanilla New Vegas are welcome,
as are cleanups that split the code into smaller, clearer modules.
NVSE and plugin features come after MCI 1.0.

If you play or make mods, a comparison with the original game is useful
even if you’ve never built MCI. Tell us how to get to the same point in
the game and what to look for. For a mod, include its version, dependencies
and load order. Say which build you tried if you also ran MCI or the
nv-rs playtest.

For code, start with the [roadmap](README.md#roadmap) and
[target architecture](ARCHITECTURE.md). Here are a few places to look.

- The [game folders crate](crates/game-folders/src/lib.rs) finds installations on
  Linux and macOS. [Mod installation](crates/mod-install/src/lib.rs)
  handles the order in which mod files override each other.
- [The viewer](viewer/src/main.rs) starts the game. The
  [platform layer](crates/engine-platform/src/lib.rs) handles the window,
  graphics, audio and input.
- [Save output](crates/host/src/save_out.rs) writes saves and companion
  files to disk. Test changes with disposable copies.

## Submit a change

Fork this repository and open a focused pull request against `main`. Link
the issue, explain the change and include your test results. If you already
submitted work to nv-rs, you don't need to submit it again. We review
changes brought over from nv-rs in pull requests and preserve authorship.

Every pull request, however small, needs its own review, test run and merge,
and often a comparison with the original game. Many small ones at once are
more than we can keep up with, so please:

- **Bundle small fixes of the same kind.** Put them in one pull request for one
  area of the code, with one commit per fix so that each can be checked by
  itself. Keep it small enough to review in one go, and don't mix in unrelated
  changes.
- **Keep at most three pull requests open at a time.** Wait until one is merged
  or closed before you open the next. Ones we've labelled
  `waiting` don't count.

## Your entry on the website

[The rangers' page](https://mojaveconservationinitiative.org/rangers) shows what
each contributor did, from public activity on GitHub and by GitHub login. Did we
miss something you did, here, in nv-rs or on Discord? Tell us in an issue or on
Discord, and we'll add it. Tell us too if you don't want to be on the page.
[How the page gets its data](docs/site-data.md) says what we keep.

## Changes to the game's behavior

The original game is the reference. A change to game code has to show
that the game still behaves the same, as far as the original lets us
show it. Game code is every file the game program is built from.

MCI 1.0 is the base version. It behaves like the original, bugs
included, so that mods find the game they were made for. We repair
what MCI gets wrong: where it differs from the original, crashes and
damaged saves included. That includes a fault the original's code has
but practically never shows, when MCI's threads, timing or memory bring
it out. A fix for a problem the original has too, a convenience or an
addition to the game doesn't go into MCI 1.0, even as an option that is
off by default. Many mods fix those problems, and a fix of ours could
get in their way. We keep pull requests that fix the original's crashes
open. A later version can take them only if we can test that they
don't collide with mods. Work on memory, 64 bits and speed is welcome
when the game computes the same with the same timing. So is a tool that
only shows or records what the game does, such as a frame rate display
or a log, when it is off by default and changes nothing while it's off.
If your change touches the game, say in the pull request what the
original does and how you know.

How much you have to show depends on the original itself:

- **Exactly equal** where the original always gives the same result:
  functions that only compute a result, the parts of a save that two
  saves of the original agree on, the state after a run with the same
  keys and random numbers.
- **Within the original's own spread** where two runs of the original
  differ, as in a long fight, in pictures and in timing. MCI has to be
  as close to the original as those two runs are to each other, so
  measure both.
- **Named as unchecked** where nothing can test it yet. Say so in the
  pull request and don't call it equal. A maintainer decides whether
  the change can land that way, and the README then
  [names it](README.md#whats-compared-with-the-original).

MCI doesn't meet all of this yet, and the README
[says where](README.md#whats-compared-with-the-original). Where it
misses the standard today, your change must not take it further from
the original. Run the same comparison before and after your change and
show both results. If a picture changes, say why.

CI has no copy of the game, so it can't run the original. A person runs
the comparisons and commits a record of the run, and `scripts/check`
checks that the record names the code it's given. Maintainers rerun the
comparisons before merging a pull request from outside.

- **Rerun the comparisons when you change the engine.** The engine is
  the `engine` crate with everything it's built from, and the
  comparison's own tools and lists.
  [`research/original-check/run.py`](research/original-check/run.py)
  runs the 5,637 functions that only compute a result from their inputs
  in the original program and in MCI, and compares the results bit for
  bit. It needs your own copy of the game. On Linux it runs the original
  under Proton. It fails when an input comes out differently from the
  lists beside it, apart from up to 10 where the original itself varies.
  When it passes, it writes the
  [record](research/original-check/record.tsv). Merge the current `main`
  into your branch first. `scripts/check` fails when the engine changes
  and the record doesn't name the engine's new files. The script says
  what belongs to the engine: a new crate does until the script lists
  it among the crates around the engine. A change to the script itself
  needs a record that names the current files. Rust files count by their
  code: a change of only comments, of line breaks between words or of test
  code under `#[cfg(test)]`, such as a test module, usually needs no new
  comparison. `scripts/check` says when one is needed.
- **Cover what they don't reach.** Those functions are about one in
  eight. The comparisons run none of the crates around the engine, such
  as the viewer and the host. Most game logic depends on the game's
  state, and nothing checks it automatically yet. Record the same route
  before and after your change with
  [`nv-trace`](research/nv-trace/README.md) and compare the two call for
  call, or compare with a recording of the original. Say in the pull
  request what you ran and what it showed.
- **Nothing reaches your change? Add that first.** Put the function on
  nv-pure's list, which `run.py --accept` then takes into its lists, or
  record a route that runs it, and show the result before your change.
  A change to game logic waits for that wherever something can test
  it. Where nothing can yet, it's unchecked: say why in the pull
  request.
- **Don't add to the lists.** They hold the inputs where MCI still
  differs from the original or can't be compared. When your change fixes
  one, run `run.py --accept`, check that the diff of the lists shows
  only your fix, commit it and bring the README's numbers along. A new
  line needs an issue and a maintainer's decision.

If you can't run the original, say so in the pull request, and a
maintainer runs the comparisons. We don't merge a change to the engine
without them.

## AI-assisted contributions

We welcome AI-assisted and fully AI-generated contributions. For generated
code we accept the frontier model families Fable, Opus, Astra, Sol and Neon,
and other models only after the project team has evaluated them for a
defined task. Disclose the models and versions used, verify your changes and
take responsibility for the submitted work.

We apply this rule strictly. We don't review a pull request with AI-generated
code until its description names each model and version. A tool such as Codex,
OpenCode or Claude Code isn't a model. We close pull requests with code from
any other model unless we've evaluated it for that task beforehand.

## Respect maintainers' time

Submit work you believe is ready to merge. Review it thoroughly first,
ideally also with another model. Resolve known issues, run the checks and
provide evidence that it works. Discuss an uncertain approach in an issue
before building it. Repeated incomplete or unverified submissions may be
closed without review.

## Build MCI

From the repository root, build the game program with Rust and Cargo.

```sh
cargo build --locked --profile play -p nv-viewer
```

With the default Cargo output directory, run
`target/play/nv-viewer --help` for options. On Windows the program is
`target\play\nv-viewer.exe`. Pass the path to your own Fallout: New Vegas
installation or its `Data` folder, followed by `--check`, to check the
installation without starting a game.

### Run a source build on Linux or macOS

The [launcher script](distribution/unix/play.sh) keeps MCI's saves and
settings in a `mojave-ci` folder of its own. It takes nothing over from
an nv-rs playtest and leaves the playtest's folder as it is. On x86-64
Linux or an Apple silicon Mac, point it at the program you just built and
the folder that contains the game’s `Data` directory.

```sh
MOJAVE_CI_PROGRAM="$PWD/target/play/nv-viewer" MOJAVE_CI_GAME="/path/to/Fallout New Vegas" sh distribution/unix/play.sh --check
```

If the check passes, repeat the command without `--check` to play.
The script sets up graphics, sound and the folder used to save and load
games. Running `nv-viewer` directly skips that setup. Setting `NV_SAVE_OUT`
alone writes saves to disk but doesn’t change where the game looks for them.

## Checks

The [test suite](test-suite/README.md) has its own workspace. Run its
formatting check and tests from the repository root with the other checks.

```sh
scripts/check
scripts/check-format   # cargo fmt --all -- --check, on every core
cargo clippy --locked -p game-folders -p mod-archive -p mod-install --all-targets -- -D warnings
cargo test --locked -p game-folders -p mod-archive -p mod-install
cargo test --locked -p nvinspect
cargo fmt --manifest-path test-suite/Cargo.toml -- --check
cargo test --locked --manifest-path test-suite/Cargo.toml
sh scripts/test-package-licences.sh
sh scripts/test-check.sh
sh scripts/test-check-format.sh
bash scripts/test-test-engine.sh
python3 -I scripts/test-site-data.py
```

CI does not test the engine crates on a pull request. The
[engine tests](.github/workflows/engine-tests.yml) run every crate's tests once a
day on `main` when it has changed, and on a branch when started by hand. For
engine changes, describe what you built and tested in the pull request, and see
[Changes to the game's behavior](#changes-to-the-games-behavior).
