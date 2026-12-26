<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/mci-logo-dark.svg">
    <img src="docs/mci-logo.svg" alt="Mojave Conservation Initiative (MCI)" width="420">
  </picture>
</h1>

[![Download source ZIP](https://img.shields.io/badge/Download-source-brightgreen)](https://github.com/phase-1ne/mojave-ci/archive/refs/heads/main.zip)
[![Rust 2021 edition](https://img.shields.io/badge/Rust-2021%20edition-orange)](Cargo.toml)
[![Original code license: GPLv3 or later](https://img.shields.io/badge/License-GPLv3%2B-blue)](LEGAL.md#licence)
[![Target platforms: Windows, Linux and macOS](https://img.shields.io/badge/Platform-Windows%20%7C%20Linux%20%7C%20macOS-purple)](.github/workflows/rust.yml "Target platforms")
[![Join Discord](https://img.shields.io/badge/Discord-join-5865F2?logo=discord&logoColor=white)](https://discord.gg/c4G6PZBrdK)

We're building a native 64-bit Rust engine for Fallout: New Vegas
that anyone in the community can read and build on. Vanilla New Vegas
comes first. Our goal for MCI 1.0 is to run it on a clean install and
load your old saves. Dedicated mod and NVSE support comes after MCI 1.0.

[Website](https://mojaveconservationinitiative.org/) · [3D map](https://mojaveconservationinitiative.org/map) · [Roadmap](#roadmap) · [Open issues](https://github.com/phase-1ne/mojave-ci/issues) · [Contributing](CONTRIBUTING.md)

## Why we're doing this

The original 32-bit engine can run out of memory while your PC still
has gigabytes free. MCI runs in 64 bits, but much of the game still
uses the 32-bit memory layout. We want to remove that limit while
keeping the file formats that saves and mods rely on.

We use the unmodded PC game as our reference. A normal start doesn't
match it yet because it still turns on fixes that change gameplay. New
mechanics, balance changes and extra content belong in mods.

Whether you're fixing one bug or making a total conversion, you can
use our original code, change it, fork it or build your own version.
The [GPLv3+ license](LEGAL.md#licence) covers our original work. It
grants no rights to the game or anything translated from it.

MCI is independent of New Vegas Forever. We're building on
[slaterain's nv-rs](https://github.com/slaterain/nv-rs) conversion of the
original game's program to Rust. We started from
[the nv-rs community fork](https://github.com/phase-1ne/nv-rs/commit/873bbf78be0ca809b4dc6e2b32ce72c8ae92e050)
and kept its development history.

## Try it

You'll need your own PC copy of Fallout: New Vegas, version `1.4.0.525`.
MCI is available as source code. Its own packages are test builds, and
any that are out are on the
[releases page](https://github.com/phase-1ne/mojave-ci/releases). The
nv-rs community fork has ready-to-run packages too. Neither project
includes the game or its add-ons.

- **[Download the nv-rs playtest](https://github.com/phase-1ne/nv-rs/releases/tag/playtest-2026-12-23.1)**
  for Windows, Linux or an Apple silicon Mac. See the release notes
  for setup and known problems.
- **[Build MCI from source](CONTRIBUTING.md#build-mci)** to work on the
  engine. The guide covers installation checks and how to launch the
  game on Linux and macOS. Back up your saves before testing.

## Roadmap

Updated 2026-12-26

### Project Purity: MCI 1.0

Project Purity is our plan to get vanilla New Vegas right, down to
which dialogue options you get when you load an old save. MCI 1.0
leaves out the script extender and three of its plugins (JIP LN NVSE,
JohnnyGuitar NVSE and UI Organizer).

Cleaning up the Rust code is part of the release too. We want small
modules that other people can read, maintain and build on. The
milestones from Foundations through Release lead to MCI 1.0.

| Milestone | Status | Tasks done | What we're working toward |
| --- | --- | --- | --- |
| Foundations | Complete | 1 of 1 | Agree on what to preserve, how the engine fits together and how people can contribute. |
| Baseline | In progress | 12 of 16 | Bring in the nv-rs code, map its limits and dependencies, and set up repeatable comparisons with the original game. |
| Engine review | In progress | 11 of 52 | Review the converted code and split it into readable modules. Remove the script extender, its three plugins and unnecessary dependencies. Move game data beyond the 32-bit memory limit. |
| Game testing | Planned | 0 of 33 | Play through the game, load old saves, try mods that need no script extender, and check for stutter on the same hardware. |
| Release | In progress | 1 of 9 | Test installation and recovery, check credits and licenses, then verify the MCI 1.0 downloads against the build we tested. |
| After the first release | Planned | 0 of 6 | Add dedicated mod and NVSE support. How it will work is still open. Explore engine modules that players can install separately. |

### After MCI 1.0: mods and NVSE

Once MCI 1.0 is finished, we'll use it as the vanilla reference for
dedicated mod and NVSE support. How that support will work is still
open.

Fixes for the original's own bugs and crashes stay out until then,
because many mods already fix them. Our plan, which isn't built yet:
when a mod changes the same place in the game's code as one of our
fixes, our fix turns itself off and the mod wins. A fix comes back only
after we've tested it with mods.

For MCI 1.0 we plan to playtest mods that need no script extender.
Our [automated load order tests](crates/esm/tests/mods.rs) use small
plugins made for the tests.

Work can overlap. The counts track completed tasks, which vary in size
and can change as we find problems. They don't predict a release date.
[See the roadmap on the website](https://mojaveconservationinitiative.org/#roadmap)
or [follow recent changes](https://github.com/phase-1ne/mojave-ci/commits/main/).

## What's left to do?

**Memory.** The program runs in 64 bits, but much of the game still uses
[the original 32-bit address space](crates/engine-core/src/mem.rs).
Some data [is already stored outside that limit](crates/engine-core/src/typed/moved.rs).
The goal is to move live game data beyond the 32-bit address space while
keeping the file formats that saves and mods expect.

**Performance.** A frame rate average can hide a long pause when you
cross into a new area. We want to compare the time each frame takes
along the same route on the same machine. Faster rendering should not
change movement, combat or script timing.

**Mods.** Full compatibility is a goal. For Project Purity we need to
check which mods work without a script extender, including what happens
when you save, quit and come back. Support for mods that need NVSE or
its plugins comes after MCI 1.0. How they'll run is still open.

MCI is built without the script extender and the three plugins, and
their code is gone from the repository. The nv-rs playtest above has
the script extender, JIP LN NVSE and UI Organizer built in. In normal play
MCI can't load external 32-bit plugin DLLs. The Linux package has an
experimental mode that loads your own xNVSE and its plugins, with the
GOG version of the game only: its READ ME says how.

**Maintenance.** As part of Project Purity we're cleaning up the code
and splitting it into modules so it stays easy to read, maintain and
build on. Our [target architecture](ARCHITECTURE.md) keeps the engine
in one application. We want to change how the engine draws a scene
without changing the rules that decide who's in it.

## What's compared with the original?

Updated 2026-12-26. The original is the game's own program,
`FalloutNV.exe` of the unmodded PC game, version `1.4.0.525`, running
on Linux under Proton. Nothing here is compared with nv-rs or another
port. MCI ran on the same x86-64 Linux machine with its fixes off
(`NV_PRESET=vanilla`). A normal start turns most of them on. Some of
them change what a player sees, and none of them is compared here.
None of this runs automatically. A person
with a copy of the game runs each comparison, and CI only checks that a
record of the run is committed.

**Before a change to the engine lands.** We run 5,637 of the game's
47,770 functions on their own. These functions only compute a result
from their inputs. Each runs in the original program and in MCI with the
same 241,792 inputs, and we compare the results bit for bit. With the
code translated from the original by machine alone, 108 inputs of 4
functions differ. With the hand-written parts that are on by default,
565 inputs of 49 functions differ, 459 of them only with those parts
on. At the lower floating-point precision the game itself runs at, 112
inputs of 5 functions and 488 inputs of 41 functions differ. Of the
488, 378 differ only with those parts on. About 900 inputs give no
comparison because the original calls Windows or doesn't finish in
time, both fail, or MCI stops at memory outside the game's program that
the original may have read. For 1,508 of the functions, the
original gave the same result for every input or only failed, so they
show little. We list the differences in
[pure-default.tsv](research/original-check/pure-default.tsv), and a
change to the engine
[mustn't add to them](CONTRIBUTING.md#changes-to-the-games-behavior).

**Once, by hand.** We ran these checks once, by hand, using one save in
Goodsprings and the same key presses in both games.

- **Load, then save.** We compare 1.5 million bytes of the two saves,
  leaving out the screenshot and about 17,800 bytes of fields that also
  differ between two saves of the original. All but one byte match, and
  the original saves that one without ever setting it.
- **Console commands.** After 24 commands that change items, skills,
  perks, karma, factions and quest stages, we compare the saves the same
  way. They differ only in play time.
- **72 seconds, frame by frame.** The run starts in the menu and loads
  the save in frame 576 of 4,351. Both games get the same random
  numbers. We watched the 201 functions around the random numbers. Of
  those 201 functions, 58 ran, and 32 of them make the same calls in
  the same frames. That totals 362,062 calls with the machine-translated
  code alone, which the figures below use, and 362,060 with the
  hand-written parts on. They include the calls that move characters and
  pick their animations, the sky and the weather. Equal calls don't
  guarantee equal positions. We compare arguments, and we compare
  pointers only as null or not null. Eight more functions make the same
  calls in other frames. The other 18 differ in how often they run or
  with which values. MCI creates 508 sound buffers where the original
  creates 330, and the clock of each particle effect is off by its own
  constant. Some of that we can't explain yet.
- **The start of a fight.** In three runs, the first attack came within
  two frames of a run of the original. Two runs of the original can be
  40 frames apart, so the start is as close as the original is to
  itself. After the first few hits they drift apart even when they
  started together, so there's nothing to compare with yet.
- **Pictures.** We count the pixels that differ by more than 8 of 255
  steps. Indoors it's about 3%, against 0.1% between two runs of the
  original. Outdoors, MCI differs from the original in 10 to 41% of
  pixels, and two runs of the original differ in 8 to 16%. The widest
  gap is in the picture after saving, at 21 to 41% against 9% between
  the two originals. In every picture of the world, MCI is further from
  the original than the original is from itself, on the street only
  slightly. The pictures don't meet
  [our own standard](#project-principles) yet.

**Not yet.** We haven't compared fights after the first hit, quests and
dialogue in play, physics, sound, frame times, play on several threads,
the fixes a normal start turns on, the code around the engine such as
the window and input, mods, Windows, Apple silicon, or most of the other
42,000 functions. These checks show where we've looked. They don't show
that MCI plays like the original.

## Project principles

- **Build for reuse.** Write code someone else can use, change or fork
  for their own project. See [LEGAL.md](LEGAL.md#licence) for what
  the license covers.
- **Continuity.** Improve the existing nv-rs conversion in small, tested steps.
- **Preserve gameplay.** Match PC version 1.4.0.525, down to quest outcomes,
  odds, quirks and bugs. MCI 1.0 is the base version: it behaves like the
  original, so that mods find the game they were made for. We repair what
  MCI gets wrong, crashes and damaged saves included. Fixes for the
  original's own problems, balance changes and new content belong in mods:
  many mods fix those problems, and a fix of ours could get in their way.
  When in doubt, keep the original behavior.
- **Protect saves and mods.** Keep installations, saves and companion files
  safe across upgrades. Aim for full mod compatibility. Support for mods
  that need the script extender comes after MCI 1.0. Report which versions
  work together.
- **Go 64-bit and measure performance.** Move live game data beyond 32-bit limits. Match
  or improve frame times on the same hardware in the same scene. Use
  multiple cores where they help without changing simulation timing.
- **Keep modules small.** Give each subsystem a clear owner, a narrow
  interface and its own tests so future maintainers can change one part
  without having to understand the whole engine. Write idiomatic Rust,
  remove duplication, report failures and justify each dependency.
  Keep documentation brief.
- **Make comparisons repeatable.** For example, load the same save, take
  the same dialogue option and compare the quest stage in both engines.
- **Prove what the original lets us prove.** The goal is a game that
  behaves like the original. How we show it depends on the original.
  Where it always gives the same result, MCI has to match it
  exactly: functions that only compute a result, the parts of a save
  that two saves of the original agree on, and the state after a run with
  the same keys and random numbers.
  Where two runs of the original differ, as in a long fight, in
  pictures and in timing, MCI has to be as close to the original as
  those two runs are to each other. What we can't test, we
  [name as unchecked](#whats-compared-with-the-original) and never call
  equal. That list should shrink, but it doesn't have to become empty.

## Get involved

**Players and mod authors** can [share a repeatable example](https://github.com/phase-1ne/mojave-ci/issues/new)
from the original PC game. Include the steps, what happened, your game version,
platform and relevant mods. Keep game files, private saves and personal data out of reports.

**Developers** can [find a task](https://github.com/phase-1ne/mojave-ci/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22help%20wanted%22),
check the replies and comment to claim it. Read the [contributor guide](CONTRIBUTING.md)
before opening a pull request, including the rules for AI-generated code.

## Origins

MCI is an independent fan project. See the [license](LICENSE) for
original contributions (GPLv3 or later) and the [legal notices](LEGAL.md)
for inherited code, translations and third-party material.
