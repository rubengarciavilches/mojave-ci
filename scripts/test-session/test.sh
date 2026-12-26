#!/bin/sh
# Tests of session-summary.py and session-replay.py on a session made here.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
t=$(mktemp -d)
trap 'rm -rf "$t"' EXIT
fail() { echo "FAIL: $1"; cat "$t/out"; exit 1; }
has() { grep -qF -- "$1" "$t/out" || fail "missing: $1"; }

# With no times.tsv, the summary takes frame, us and screen from the frame log.
# Extra stage columns follow the base columns. A hitch gives the place from its frame on.
mkdir "$t/fallback"
cat > "$t/fallback/game.log" <<'LOG'
hitch: 64.0 ms big (typical 11.9) frame 1 at 0.1 s, interior Doc Mitchell's House (0x00104c1c); stages ms: update 40.1, before draw 0.2, culling and set-up 3.1, world draw 6.0, after world 1.2, present 2.3, after present 11.0; work: main's memory blocks 0 allocated, 22,093 freed; likely cause: freed 22,093 memory blocks
hitch: 52.3 ms big (typical 8.1) frame 2 at 0.2 s, first frame after a load, interior Doc Mitchell's House (0x00104c1c)
LOG
python3 - "$t/fallback/frames.tsv" <<'PY'
import sys
with open(sys.argv[1], "w") as f:
    f.write("frame\tus\tm_fdelta\thk_count\thk_time\tpx\tpy\tpz\tscreen\tqpc\tpoll_qpc\tpresent\t"
            "shown\tshown_qpc\tinput_to_present_us\tstage\n")
    for n in range(31):
        f.write(f"{n}\t{n * 40000}\t0\t0\t0\t0\t0\t0\tplay\t0\t0\t0\t0\t0\t0\t0\n")
PY
python3 -I "$here/session-summary.py" "$t/fallback" > "$t/out"
has "in rooms: 0:01 min, typical frame 40 ms (25 fps)"
has "Where: interior Doc Mitchell's House 0:01 min"
has "Likely causes: 1x freed"
# Change the screen field in one row. The 30-frame sample must no longer qualify.
sed '3s/play/menu/' "$t/fallback/frames.tsv" > "$t/changed"
mv "$t/changed" "$t/fallback/frames.tsv"
python3 -I "$here/session-summary.py" "$t/fallback" > "$t/out"
if grep -qF 'typical frame 40 ms' "$t/out"; then fail "changed screen counted as play"; fi

# A session of 100 frames in a room and 100 outdoors. Recording 1 ended, recording 2 was cut off by
# a crash.
s=$t/session
mkdir -p "$s/reports" "$s/recordings/01"
python3 - "$s" <<'PY'
import array, sys
s = sys.argv[1]
head = "frame\tclock_us\tcalls\tclock_calls\tpresent\tscreen\tcell\tx\ty\tz\theading\n"
line = lambda i: f"{i}\t{i * 20000}\t{i * 9}\t4\t{i + 5}\tplay\t0000000a\t{i}.0\t2.0\t3.0\t0.5\n"
open(s + "/track.tsv", "w").write(head + "".join(map(line, range(200))) + "200\t40")
place = lambda i: "interior Doc's House (0x00000001)" if i < 100 else "Mojave (0x00000002) grid (1, 2)"
open(s + "/times.tsv", "w").write(
    "frame\treal_ms\tscreen\tplace\n" + "".join(f"{i}\t{21000 if i == 0 else 900 if i == 150 else 20 if i < 100 else 50}\tplay\t{place(i)}\n" for i in range(200))
)
marks = {10: "r 1 1\n", 90: "r 1 0\n", 120: "r 2 1\n"}
open(s + "/input.tsv", "w").write("mci-input 1\nt 7\n" + "".join(marks.get(i, "") + "f 20000\n" for i in range(200)))
wav = array.array("f", [0.3] * 48000 * 2 * 4 + [0.0] * 48000 * 2 * 12)
open(s + "/sound.wav", "wb").write(b"RIFF" + bytes(18) + (2).to_bytes(2, "little") + (48000).to_bytes(4, "little") + bytes(16) + wav.tobytes())
PY
python3 -I "$here/check-headers.py" "$t"
printf 'other games in between: yes\nstatus: 0\nwords: --mods\n' > "$s/session.txt"
printf 'from: 10\nto: 90\n' > "$s/recordings/01/recording.txt"
cp "$s/input.tsv" "$s/recordings/01/"

python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "ANOTHER GAME RAN BESIDE THIS ONE"
has "in rooms: 0:01 min, typical frame 20 ms (50 fps)"
has "outdoors: 0:05 min, typical frame 50 ms (20 fps)"
has "Where: interior Doc's House 0:01 min, Mojave 0:05 min"
has "The longest stops in play: 900 ms at 0:04"
has "Recorded sound: 0:16 min"
has "Silent: 0:04 to 0:16"
has "THE SOUND WAS GONE AT THE END."

if grep -qF "Calls from the game into plugins" "$t/out"; then fail "counts when off"; fi

# Prefer final counts. If the run stopped during the totals, add the complete intervals
# for each missing DLL. An incomplete last line is never a count.
printf 'time_s\tframe\tplugin\tcalls\tpieces\twindows_calls\tunknown\tunanswered\tfaults\tgave_up\n' > "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "No complete plugin counts were written."
printf '1.0\t10\tone.dll\t3\t0\t0\t0\t0\t0\t0\n2.0\t20\tone.dll\t4\t0\t0\t0\t0\t0\t0\n' >> "$s/calls.tsv"
printf 'total\t20\t(other DLLs)\t5\t0\t0\t0\t1\t0\t0\n' >> "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "Calls from the game into plugins"
if grep -q "not translated\|could not be loaded" "$t/out"; then fail "a sentence without its number"; fi
printf '2.0\t20\ttwo.dll\t0\t5\t7\t1\t2\t3\t4\n' >> "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "Added the per-second counts"
has "one.dll: 7 calls from the game, no problems reported"
has "two.dll: 0 calls from the game, problems: unanswered Windows calls: 2"
has "faults: 3, operations abandoned: 4, 1 instruction not translated"
printf 'total\t20\tone.dll\t9\t0\t0\t0\t0\t0\t0\ntotal\t20\ttwo.dll\t8\t5\t7\t1\t2\t3\t4' >> "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "one.dll: 9 calls"
has "two.dll: 0 calls"
has "Added the per-second counts"
printf '\n' >> "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "two.dll: 8 calls"
if grep -qF "Added the per-second" "$t/out"; then fail "ignored totals"; fi
printf 'total\t20\tthree.dll\t1\t1\t0\t5\t0\t0\t0\n' >> "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "three.dll: 1 call from the game, no problems reported, 5 instructions not translated"
has "0 does not mean idle"
has "The run ends only if the game reaches one."
printf 'total\t20\tshort.dll\t1\ntotal\t20\ttext.dll\t1\t0\t0\tx\t0\t0\t0\n' >> "$s/calls.tsv"
printf 'total\t20\t(other DLLs)\t0\t0\t0\t0\t0\t0\t1\n' >> "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "three.dll: 1 call"
has "a DLL that could not be loaded counts here"
if grep -Eq 'short[.]dll|text[.]dll' "$t/out"; then fail "broken line counted"; fi
printf 'time_s\tframe\tother\n1.0\t10\tone.dll\n' > "$s/calls.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "column headings are missing or unexpected"
chmod 0 "$s/calls.tsv"
if [ ! -r "$s/calls.tsv" ]; then
  python3 -I "$here/session-summary.py" "$s" > "$t/out"
  has "The plugin counts cannot be read"
  has "F12 reports"
fi
rm -f "$s/calls.tsv"

python3 -I "$here/session-replay.py" pack "$s" > "$t/out"
has "Recording 01: frames 10 to 90."
has "Recording 02 was still running when the game ended"
has "Recording 02: frames 120 to 200."
[ -s "$s/recordings/02/replay.sh" ] || fail "no replay.sh"

python3 -I "$here/session-replay.py" plan "$s/recordings/01" > "$t/out"
has "NV_TEST_REPLAY_TO=90"
has "NV_SHOT_LIST=15,25,35,45,55,65,75,85,94"

# Three replays: the second equal to the first, the third another save and another way from
# frame 50 on.
for r in 1 2 3; do
  d=$s/recordings/01/replays/$r
  mkdir -p "$d/state/after/Saves"
  cp "$s/recordings/01/track.tsv" "$d/"
  echo save > "$d/state/after/Saves/replayend.fos"
done
awk -F '\t' -v OFS='\t' '$1 == 50 { $3 = 1 } { print }' "$s/recordings/01/track.tsv" > "$d/track.tsv"
echo other > "$d/state/after/Saves/replayend.fos"
if python3 -I "$here/session-replay.py" compare "$s/recordings/01" > "$t/out"; then fail "difference passed"; fi
has "against the first replay: equal in all 90 frames"
has "saves: all 1 equal, byte for byte"
has "against the first replay: equal up to frame 50 of 90, then different (game calls); place and screen equal in 90 frames"
has "saves: 0 of 1 equal; different: replayend.fos"
# The same save by another way is still a difference from the recorded run.
echo save > "$d/state/after/Saves/replayend.fos"
if python3 -I "$here/session-replay.py" compare "$s/recordings/01" > "$t/out"; then fail "another way passed"; fi
# A replay can run past the recording to save. Missing or repeated frames never prove equality.
r=$s/recordings/01
# The reader skips the header and names differences by position. Change each field alone.
column=1
for label in clock "game calls" "clock calls" "pictures drawn" screen cell x y z heading; do
  column=$((column + 1))
  awk -F '\t' -v OFS='\t' -v c="$column" 'NR == 2 { $c = "changed" } { print }' \
    "$r/track.tsv" > "$d/track.tsv"
  if python3 -I "$here/session-replay.py" compare "$r" > "$t/out"; then fail "$label passed"; fi
  has "equal up to frame 0 of 90, then different ($label)"
done
for change in empty header gap duplicate truncated extra; do
  case $change in
    empty) : > "$d/track.tsv" ;;
    header) head -1 "$r/track.tsv" > "$d/track.tsv" ;;
    gap) sed '15d' "$r/track.tsv" > "$d/track.tsv" ;;
    duplicate) sed '15p' "$r/track.tsv" > "$d/track.tsv" ;;
    truncated) sed '$d' "$r/track.tsv" > "$d/track.tsv" ;;
    extra) awk 'NR == 2 { $0 = $0 "\textra" } { print }' "$r/track.tsv" > "$d/track.tsv" ;;
  esac
  if python3 -I "$here/session-replay.py" compare "$r" > "$t/out"; then fail "$change passed"; fi
  has "incomplete"
  case $change in empty|header) has "3: incomplete track: no frames" ;; esac
done
cp "$r/track.tsv" "$d/track.tsv"
echo save > "$d/state/after/Saves/replayend.fos"
sed -n '92p' "$s/track.tsv" >> "$d/track.tsv"
python3 -I "$here/session-replay.py" compare "$r" > "$t/out"
has "3: 91 frames"
has "3: no start.log: the GPU's answers were not checked"
has "equal in all 90 frames"
# Version 2 groups polls between frame markers. The session tools count only the frames.
sed '1s/mci-input 1/mci-input 2/; 3i\
q 0 12 1 10000 1 0
' "$s/input.tsv" > "$t/input"
mv "$t/input" "$s/input.tsv"
cp "$s/input.tsv" "$r/input.tsv"
python3 -I "$here/session-summary.py" "$s" > "$t/out"
has "typical frame 20 ms"
python3 -I "$here/session-replay.py" pack "$s" > "$t/out"
has "Recording 01: frames 10 to 90."
python3 -I "$here/session-replay.py" plan "$r" > "$t/out"
has "NV_TEST_REPLAY_TO=90"
python3 -I "$here/session-replay.py" compare "$r" > "$t/out"
has "equal in all 90 frames"
echo "test session: query mismatch in frame 89: unused reads" > "$d/start.log"
if python3 -I "$here/session-replay.py" compare "$r" > "$t/out"; then fail "query mismatch passed"; fi
has "query mismatch in frame 89"
echo "invalid query in frame 89 at line 99" > "$d/start.log"
if python3 -I "$here/session-replay.py" compare "$r" > "$t/out"; then fail "invalid query passed"; fi
has "invalid query in frame 89"
rm "$d/start.log"
echo sound > "$d/sound.flac"
if python3 -I "$here/session-replay.py" compare "$r" > "$t/out"; then fail "different sound passed"; fi
has "sound: 0 of 1 equal"
rm "$d/sound.flac"
mkdir "$d/pictures"
touch "$d/pictures/wgpu-loading-000004.bmp"
python3 -I "$here/session-replay.py" compare "$r" > "$t/out"
has "different: wgpu-loading-000004.bmp"
mv "$d/pictures/wgpu-loading-000004.bmp" "$d/pictures/wgpu-frame-000004.bmp"
if python3 -I "$here/session-replay.py" compare "$r" > "$t/out"; then fail "world picture passed"; fi
rm "$d/pictures/wgpu-frame-000004.bmp"
mv "$r/replays/2" "$r/replays/3" "$t/"
python3 -I "$here/session-replay.py" compare "$r" > "$t/out"
has "A second replay is needed"
rm "$r/replays/1/state/after/Saves/replayend.fos"
if python3 -I "$here/session-replay.py" compare "$r" > "$t/out"; then fail "missing save passed"; fi
has "NO SAVE AT THE END"
# The audio monitor follows whole samples and skips a backlog after loading.
python3 -I - "$here/listen.py" <<'PYTHON'
import os, runpy, sys, tempfile
latest = runpy.run_path(sys.argv[1])["latest"]
with tempfile.TemporaryFile() as wav:
    wav.write(bytes(44) + bytes(16000) + b"1234")
    wav.seek(44)
    assert len(latest(wav, 8, 4000)) == 8000
    assert latest(wav, 8, 4000) == b""
    os.pwrite(wav.fileno(), b"5678", 16048)
    assert latest(wav, 8, 4000) == b"12345678"
PYTHON
echo "test-session: ok"
