# exe-worlds: the original's own code on made-up inputs

Runs functions of the original program in an emulator ([Unicorn](https://www.unicorn-engine.org/))
and compares what they do with the translation: the calls they make, the memory they leave and
what they answer. A mistake that the translation and the hand-written function share shows up
here, which comparing those two can't find. `GetOwnerLastTarget` (`005deaa0`, #71) was one.

[`nv-pure`](../nv-oracle/nv-pure/README.md) does this for pure functions on the real CPU. This is
for the rest: a function's memory, objects and callees are made up. Nothing in `scripts/check` or
CI depends on it.

## Pieces

| Step | What | Output |
| --- | --- | --- |
| 1 | The `exe-worlds` program searches for inputs ("worlds") that take a function through as much of its translated code as it can. It writes down what the translation does in up to 32 of them, and compares the hand-written function in the same ones. It needs no copy of the game. | `worlds.tsv`, `functions.tsv` |
| 2 | `run.py` runs the original's function in the same worlds and compares. | one file, a line per function |

A function whose line says `equal` in both files did the same in the original, the translation and
the hand-written version, in every world that could be judged.

## What a run shows, and what it doesn't

- **A function runs alone.** The functions it calls give made-up answers, so a run says nothing
  about how they work together. Small shared helpers run as themselves.
- **The inputs are made up and few.** Some functions only end in one world. A branch that the
  search never reaches in the translation is not compared.
- **`differs` is a place to read, most often no bug.** Of 43,706 functions run so far, 934
  came out this way, and the only bug found among them is #71. What the ones we read or sorted were:
  - made-up pointers that overlap, point low in memory or into the code;
  - a word the original reads twice, or two getters it asks in the other order;
  - a helper the compiler folded into the function: "ours also calls" one that the original has
    inside;
  - a call that sets a value through a pointer, which a made-up callee doesn't;
  - a flag of the original that isn't 0 or 1, or a register half that nobody set;
  - block writes, which the translation's list of stores leaves out (the line says so).
- **`stop`, `uninit` and `order` say nothing about the function.**

`run.py` takes some differences for alike and counts them as `weak`, not `equal`, in the fourth
column: floats up to 4 steps apart, two NaNs, any non-zero flag, and a word of which only the low
byte or half can be meant. A slip that small does not show.

A function gets 25 seconds. The worlds it doesn't come to are `late` and not judged, so on a slower
machine a few functions are judged in fewer worlds.

## A run on Linux x86_64

Step 1 builds the engine, which takes about 22 GB of memory, swap included. From a clean checkout,
with the packages CONTRIBUTING.md names for a build:

```sh
cd research/exe-worlds
cargo build --release --locked
target/release/exe-worlds ~/exe-worlds/scripts --families scripts
```

`--only 005deaa0,0072e370` runs single functions, `--shard 0/4` a quarter of them, `--seconds 5`
searches for less time. Without `--families` or `--only` it lists the families. Started again with
the same folder, it goes on where it was.

Step 2 needs Python 3.10 or later and an unpacked `FalloutNV.exe` 1.4.0.525, as `nv-pure` does:

```sh
python3 -m venv ~/exe-worlds/venv
~/exe-worlds/venv/bin/pip install -r requirements.txt
export NV_ORACLE_EXE=<path to the unpacked FalloutNV.exe>
~/exe-worlds/venv/bin/python run.py ~/exe-worlds/scripts.tsv ~/exe-worlds/scripts/worlds.tsv
```

`--jobs` sets how many processes run (2), each with up to 650 MB of memory. `run.py --help` explains
the columns of its file.

Keep the outputs outside the repository, and never commit the executable or parts of it.

## To check a flagged function

The last column has the first difference, then the world: its seed, the call's words, and the words
of memory set on top of the seed's. `from` and `[...]` are addresses in the original program and in
the made-up memory (objects start at `06000000`, every `8000`). Read the original's code at that
place and the translation beside it. If the difference needs an input the game can't make, it's
none.
