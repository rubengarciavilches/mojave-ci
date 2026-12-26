"""Compare the session and trace fixtures with the Rust writers without building the game."""

import json
from pathlib import Path
import re
import sys

root = Path(__file__).resolve().parents[2]
fixtures = Path(sys.argv[1])


def source(name):
    # Rust joins continued string literals, dropping indentation on the following line.
    return re.sub(r"\\\n\s*", "", (root / name).read_text(encoding="utf-8"))


def literal(text, prefix):
    match = re.search(re.escape(prefix) + r'\s*("[^"]*")', text)
    if not match:
        sys.exit(f"Cannot find the header after {prefix!r}")
    return json.loads(match[1])


def check(name, fixture, writer):
    if fixture != writer:
        sys.exit(f"{name} header differs\nfixture: {fixture!r}\nwriter:  {writer!r}")


def header(name):
    with (fixtures / name).open(encoding="utf-8") as file:
        return file.readline()


frame = source("crates/host/src/frame_log.rs")
session = source("crates/host/src/test_session.rs")
# The fixture adds one stage column where frame_log inserts the optional stage titles.
check("frames.tsv", header("fallback/frames.tsv"), literal(frame, "out,").format("\tstage") + "\n")
for name in ("track", "times"):
    check(name + ".tsv", header(f"session/{name}.tsv"), literal(session, name + ": "))

trace = source("crates/engine-core/src/call_trace.rs")
test = source("research/nv-trace/nv-trace-core/tests/port_header.rs")
check("magic", literal(test, "let mut bytes = b"), literal(trace, "pub const MAGIC: &[u8; 8] = b"))
text = literal(test, "let text = b")
lines = source("research/nv-trace/lists/random-callers.txt").splitlines()
entries = [line.split("#")[0].strip() for line in lines]
prefix = literal(trace, "let mut header = String::from(")
listing, function = map(json.loads, re.findall(r'header\.push_str\(&format!\(("[^"]*")', trace))
expected = prefix + listing.format("lists/random-callers.txt")
for entry in list(filter(None, entries))[:2]:
    expected += function.format(line=entry)
check("trace", text, expected)
