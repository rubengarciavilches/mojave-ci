#!/usr/bin/env python3
"""Sums a test session up in plain words: session-summary.py SESSION_FOLDER. Writes summary.txt there and prints it."""
import array
import os
import re
import sys

S = sys.argv[1]
out = []


def path(name):
    return os.path.join(S, name)


def read(name):
    try:
        with open(path(name), errors="replace") as f:
            return f.read()
    except OSError:
        return ""


def clock(seconds):
    return f"{int(seconds) // 60}:{int(seconds) % 60:02d}"


def times(label, ms):
    if len(ms) < 30:
        return
    v = sorted(ms)
    at = lambda q: v[min(len(v) - 1, int(len(v) * q))]
    out.append(
        f"  {label}: {clock(sum(v) / 1000)} min, typical frame {at(.5):.0f} ms ({1000 / max(at(.5), .001):.0f} fps), "
        f"1 in 100 slower than {at(.99):.0f} ms, worst {v[-1]:.0f} ms, {sum(x > 100 for x in v)} over 100 ms"
    )


def plugin_calls():
    if not os.path.isfile(path("calls.tsv")):
        return
    intervals, totals = {}, {}
    with open(path("calls.tsv"), errors="replace") as f:
        header = next(f, "").split()
        if header != "time_s frame plugin calls pieces windows_calls unknown unanswered faults gave_up".split():
            out.append("No complete plugin counts. The column headings are missing or unexpected.")
            return
        for line in f:
            fields = line.rstrip("\n").split("\t")
            if not line.endswith("\n") or len(fields) != len(header):
                continue
            time, _, name, calls, _, _, *issues = fields
            try:
                counts = list(map(int, [calls, *issues]))
            except ValueError:
                continue
            if time == "total":
                totals[name] = counts
            else:
                previous = intervals.setdefault(name, [0] * len(counts))
                intervals[name] = [a + b for a, b in zip(previous, counts)]

    if not intervals and not totals:
        out.append("No complete plugin counts were written.")
        return
    out.append(
        "Calls from the game into plugins, and into game functions they changed "
        "(0 does not mean idle: a plugin's start and calls from other plugins are not counted)"
    )
    if intervals.keys() - totals.keys():
        out.append("  Added the per-second counts where final totals were missing. The last interval may be lost.")
    labels = ("unanswered Windows calls", "faults", "operations abandoned")
    by_plugin = intervals | totals
    for name, (calls, unknown, *issues) in sorted(by_plugin.items()):
        problems = [f"{label}: {n}" for label, n in zip(labels, issues) if n]
        result = "problems: " + ", ".join(problems) if problems else "no problems reported"
        if unknown:
            result += f", {unknown} {'instruction' if unknown == 1 else 'instructions'} not translated"
        if name == "(other DLLs)" and issues[-1]:
            result += " (a DLL that could not be loaded counts here. See game.log for its name.)"
        out.append(f"  {name}: {calls} {'call' if calls == 1 else 'calls'} from the game, {result}")
    if any(row[1] for row in by_plugin.values()):
        out.append("  Instructions that are not translated are normal in a healthy run. The run ends only if the game reaches one.")


log = read("game.log") or read("start.log")
session = dict(re.findall(r"^(\w[\w ]*): (.*)$", read("session.txt"), re.M))

# The hitch lines name the place. A frame's place is that of the last line before it: the log has
# no other.
places = {}
for m in re.finditer(r"^hitch: ([\d.]+) ms.*? frame (\d+) at ([\d.]+) s( in a menu)?, (.*?)(?:; stages|$)", log, re.M):
    places[int(m[2])] = m[5].removeprefix("first frame after a load, ").split(" ms:")[0]

frames = []  # (frame, start us, ms, screen, place)
place, last = "", None
for line in read("frames.tsv").splitlines()[1:]:
    f = line.split("\t")
    if line.startswith("#") or len(f) < 9:
        continue
    n, us = int(f[0]), int(f[1])
    place = places.get(n, place)
    if last is not None:
        frames.append((n, last, (us - last) / 1000, f[8], place))
    last = us

# A build with the test tools names each frame's place and its real time itself.
exact = [f for f in (l.split("\t") for l in read("times.tsv").split("\n")[1:-1]) if len(f) == 4]
if exact:
    frames, us = [], 0
    for n, ms, screen, where in exact[1:]:  # Frame zero includes startup.
        frames.append((int(n), us, float(ms), screen, where))
        us += float(ms) * 1000

out.append(f"Test run {os.path.basename(os.path.normpath(S))}")
beside = [w for w, k in (("at the start", "other games at the start"), ("at the end", "other games at the end")) if session.get(k, "0") != "0"]
if session.get("other games in between") == "yes" and not beside:
    beside = ["for a while"]
if beside:
    out.append(f"ANOTHER GAME RAN BESIDE THIS ONE ({' and '.join(beside)}): the frame times don't count.")
if frames:
    total = (frames[-1][1] - frames[0][1]) / 1e6
    out.append(f"The game drew {len(frames)} frames in {clock(total)} min.")
    kind = {}
    for n, us, ms, screen, where in frames:
        if screen == "play":
            key = "in rooms" if where.startswith("interior") else "outdoors" if "grid (" in where else "place not known"
        else:
            key = {"menu": "in menus", "loading": "loading screens"}[screen]
        kind.setdefault(key, []).append(ms)
    late = "" if exact else " (rooms and outdoors told apart by the hitch lines, so a change of place shows a little late)"
    out.append(f"Frame times{late}:")
    for key in ("in rooms", "outdoors", "place not known", "in menus", "loading screens"):
        times(key, kind.get(key, []))
    seen = {}
    for n, us, ms, screen, where in frames:
        name = re.sub(r" \(0x.*?\)", "", re.sub(r" grid \(.*", "", where)) or "not known"
        if screen == "play":
            seen[name] = seen.get(name, 0) + ms / 1000
    out.append("Where: " + (", ".join(f"{k} {clock(v)} min" for k, v in seen.items()) or "never in the world"))
    worst = sorted((f for f in frames if f[3] == "play"), key=lambda f: -f[2])[:5]
    if worst:
        out.append("The longest stops in play: " + "; ".join(f"{f[2]:.0f} ms at {clock((f[1] - frames[0][1]) / 1e6)}" for f in worst))
else:
    out.append("No frame was drawn (start.log and game.log say why).")

causes = {}
for m in re.finditer(r"^hitch: .*likely cause: ([a-zA-Z ]+)", log, re.M):
    causes[m[1].strip()] = causes.get(m[1].strip(), 0) + 1
if causes:
    out.append(f"Hitches: {sum(causes.values())}. Likely causes: " + ", ".join(f"{v}x {k}" for k, v in sorted(causes.items(), key=lambda c: -c[1])[:4]))

# The sound: how loud each second of what went to the device was, and what the output said.
if os.path.exists(path("sound.wav")) and os.path.getsize(path("sound.wav")) > 44 + 48000 * 8:
    rate, levels = 48000, []
    with open(path("sound.wav"), "rb") as f:
        head = f.read(44)
        rate, channels = int.from_bytes(head[24:28], "little"), int.from_bytes(head[22:24], "little")
        while True:
            block = f.read(rate * channels * 4)
            if len(block) < rate * channels * 4:
                break
            a = array.array("f", block)
            levels.append(max(max(a), -min(a)))
    with open(path("sound-levels.tsv"), "w") as f:
        f.write("second\tpeak\n" + "".join(f"{i}\t{v:.5f}\n" for i, v in enumerate(levels)))
    quiet, at = [], None
    for i, v in enumerate(levels + [1]):
        if v < 1e-4 and at is None:
            at = i
        elif v >= 1e-4 and at is not None:
            if i - at >= 5:
                quiet.append((at, i))
            at = None
    heard = sum(v >= 1e-4 for v in levels)
    out.append(f"Recorded sound: {clock(len(levels))} min, of it {clock(heard)} min not silent (loudest {max(levels):.2f} of 1).")
    if quiet:
        out.append("  Silent: " + ", ".join(f"{clock(a)} to {clock(b)}" for a, b in quiet[:12]) + (" and more" if len(quiet) > 12 else ""))
    if levels and max(levels[-10:]) < 1e-4:
        out.append("  THE SOUND WAS GONE AT THE END.")
elif not os.path.exists(path("sound.flac")):
    out.append("Sound: no sound was recorded.")
notes = read("sound.log")
skips, holds = len(re.findall("pace: skipped", notes)), len(re.findall("frames of silence", notes))
under = len(re.findall("underrun", notes))
if notes:
    out.append(f"  The output skipped ahead {skips}x, waited in silence {holds}x, ran dry {under}x (sound.log has the times).")
said = [l for l in log.splitlines() if re.match(r"sound: .*(lost|not heard|stopped|ran out|new default)", l)]
said += [l for l in log.splitlines() if l.startswith("test session: ") and "of sound)" in l]
if said:
    out.append("  The log says: " + " | ".join(said[:4] if len(said) < 9 else said[:4] + [f"and {len(said) - 4} more"]))

try:
    plugin_calls()
except OSError as error:
    out.append(f"The plugin counts cannot be read ({error.strerror}).")
reports = os.listdir(path("reports")) if os.path.isdir(path("reports")) else []
out.append(f"F12 reports: {len(reports)}.")
status = session.get("status")
bad = re.findall(r"^.*(?:panicked|would block forever|missing at|nv-rs stopped|MCI stopped).*$", log + read("start.log"), re.M)
if status == "0" and not bad:
    out.append("The game ended as it should.")
elif status is not None:
    out.append(f"The game did NOT end cleanly (status {status}). " + (bad[0][:300] if bad else "The last lines of game.log say more."))
else:
    out.append("The run has no end written down: it is still going, or the machine or the window was cut off.")
text = "\n".join(out) + "\n"
with open(path("summary.txt"), "w") as f:
    f.write(text)
print(text, end="")
