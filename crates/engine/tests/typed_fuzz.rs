//! Every native function of some families against its translation, in worlds made up as the translation asks for them
//! (`explore`), with no row per function: what a function takes and compares with is read from its own source.
//!
//! For each `// Typed from` function the source gives the literals of its body (and of the constants of its file it
//! names): small ones are the words its worlds favour and its arguments are made of, code addresses are the callees
//! that answer made-up words (leaves and shared helpers run as themselves), and with `FUZZ_EXE` naming the unpacked
//! executable the constants of `.rdata` it names are the executable's. Without it they are made-up words, the same on
//! both sides. When no world ends with those callees made up, it tries again with every callee running as itself.
//!
//! A private tool, not part of the suite: every test here is `#[ignore]`d. Each function writes one line to `FUZZ_OUT`
//! (by default `fuzz-natives.tsv` in Cargo's test directory): address, family, name, `equal`, `differs` or
//! `unusable`, the callees' mode, seconds, and the seed with the first difference or the reason. A run that the
//! harness's watchdog ends picks up where it was when it runs again; a function that was under way twice when that
//! happened is written down as unusable.
//!
//! - `FUZZ_FAMILIES`: comma-separated family names (`interface,ai,forms,cell_refs,magic`).
//! - `FUZZ_ONLY`: comma-separated hex addresses, instead of the families.
//! - `FUZZ_SHARD`: `i/n`, every `n`th function from the `i`th.
//! - `FUZZ_SEEDS` (32), `FUZZ_VARY` (8), `FUZZ_JOBS` (the processors), `FUZZ_TIMEOUT` (seconds, 180), `FUZZ_EXE`.

use engine as _;
use engine_core::abi::AbiFn;
use engine_core::typed::diff::{Diff, Found, Report};
use engine_core::typed::leaf::LEAVES;
use engine_core::typed::shared::SHARED;
use engine_typed::FAMILIES;
use explore::{Arg, Explore, Worlds};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::io::Write as _;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

#[allow(dead_code)]
mod explore;

const DEFAULT_FAMILIES: &str = "interface,ai,forms,cell_refs,magic";
/// The arena's objects (`explore`'s `ARENA`, a page each).
const ARENA: u32 = 0x0600_0000;
const CODE: std::ops::Range<u32> = 0x0040_1000..0x00fd_f000;
const RDATA: std::ops::Range<u32> = 0x00fd_f000..0x0118_3000;
/// The words every world favours besides a function's own: what counts, flags and signed compares turn on.
const PLAIN_WORDS: [u32; 8] = [0, 1, 2, 3, 4, 10, 0xffff_ffff, 0x8000_0000];
/// How many words the call is given: a function takes what it reads and leaves the rest.
const ARGUMENTS: usize = 8;
const KEEP_TEXT: usize = 600;

/// What a function's source says.
#[derive(Default, Clone)]
struct Source {
    name: String,
    /// The literals it compares with (`==`, `<`, a match arm, a range's end): the words its worlds favour.
    compared: BTreeSet<u32>,
    /// Its other small literals, which its arguments are made of beside those.
    words: BTreeSet<u32>,
    callees: BTreeSet<u32>,
    constants: BTreeSet<u32>,
}

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

fn env_number(key: &str, default: usize) -> usize {
    std::env::var(key)
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(default)
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            files(&path, out);
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
}

/// A Rust integer literal's value: `0x0045_cd60`, `0x17u32`, `200`, `1_000i32`.
fn literal(token: &str) -> Option<u32> {
    let clean: String = token.chars().filter(|c| *c != '_').collect();
    if let Some(hex) = clean
        .strip_prefix("0x")
        .or_else(|| clean.strip_prefix("0X"))
    {
        let end = hex
            .find(|c: char| !c.is_ascii_hexdigit())
            .unwrap_or(hex.len());
        let rest = &hex[end..];
        if !(rest.is_empty() || rest.starts_with('u') || rest.starts_with('i')) {
            return None;
        }
        return u64::from_str_radix(&hex[..end], 16).ok().map(|v| v as u32);
    }
    let end = clean
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(clean.len());
    let rest = &clean[end..];
    if !(rest.is_empty() || rest.starts_with('u') || rest.starts_with('i')) {
        return None;
    }
    clean[..end].parse::<u64>().ok().map(|v| v as u32)
}

/// Whether the literal from `start` to `end` of `code` is compared with: after a comparison or a range's `..`, or
/// before a match arm's `=>`, a pattern's `|` or a `..`.
fn is_compared(code: &str, start: usize, end: usize) -> bool {
    let before = code[..start].trim_end();
    let after = code[end..].trim_start();
    ["==", "!=", "<=", ">=", "<", ">", ".."]
        .iter()
        .any(|op| before.ends_with(op))
        || ["=>", "|", ".."].iter().any(|op| after.starts_with(op))
}

/// The identifiers and integer literals of a line of code, its comment left out, each literal with whether it is
/// compared with.
fn tokens(line: &str) -> (Vec<(&str, bool)>, Vec<(u32, bool)>) {
    let code = line.split("//").next().unwrap_or("");
    let bytes = code.as_bytes();
    let mut names = Vec::new();
    let mut numbers = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let c = bytes[i];
        if c.is_ascii_alphanumeric() || c == b'_' {
            let start = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let token = &code[start..i];
            let float =
                bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit);
            let compared = is_compared(code, start, i);
            if c.is_ascii_digit() {
                if !float {
                    numbers.extend(literal(token).map(|v| (v, compared)));
                }
            } else {
                names.push((token, compared));
            }
        } else {
            i += 1;
        }
    }
    (names, numbers)
}

/// The integer constants a file defines: `const NAME: u32 = 0x011d_ea3c;`.
fn constants(text: &str) -> BTreeMap<String, u32> {
    let mut out = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim_start();
        let Some(at) = line.find("const ") else {
            continue;
        };
        if !(at == 0 || line.starts_with("pub")) {
            continue;
        }
        let rest = &line[at + 6..];
        let Some((name, rest)) = rest.split_once(':') else {
            continue;
        };
        let Some((_, value)) = rest.split_once('=') else {
            continue;
        };
        let value = value.trim().trim_end_matches(';').trim();
        if let Some(v) = literal(value) {
            out.insert(name.trim().to_string(), v);
        }
    }
    out
}

fn address_after(line: &str, marker: &str) -> Option<u32> {
    let rest = line.split_once(marker)?.1.trim_start();
    let rest = rest.strip_prefix("0x").unwrap_or(rest);
    u32::from_str_radix(rest.get(..8)?, 16).ok()
}

/// The sources of every native function, by address.
fn sources() -> &'static BTreeMap<u32, Source> {
    &SOURCES
}

static SOURCES: LazyLock<BTreeMap<u32, Source>> = LazyLock::new(|| {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../engine-typed/src");
    let mut paths = Vec::new();
    files(&root, &mut paths);
    let mut out = BTreeMap::new();
    for path in paths {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let named = constants(&text);
        let lines: Vec<&str> = text.lines().collect();
        for (k, line) in lines.iter().enumerate() {
            let Some(addr) = address_after(line, "// Typed from ") else {
                continue;
            };
            let mut source = Source::default();
            for line in &lines[k + 1..] {
                if *line == "}" {
                    break;
                }
                if source.name.is_empty() {
                    if let Some(rest) = line.trim_start().split("fn ").nth(1) {
                        if line.contains("fn ") && !line.trim_start().starts_with("//") {
                            source.name = rest
                                .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                                .next()
                                .unwrap_or("")
                                .to_string();
                        }
                    }
                }
                let (names, mut numbers) = tokens(line);
                numbers.extend(
                    (names.iter()).filter_map(|(n, compared)| Some((*named.get(*n)?, *compared))),
                );
                for (v, compared) in numbers {
                    if compared && !(CODE.contains(&v) || RDATA.contains(&v)) {
                        source.compared.insert(v);
                    } else if v < 0x1_0000 {
                        source.words.insert(v);
                    } else if CODE.contains(&v) {
                        source.callees.insert(v);
                    } else if RDATA.contains(&v) {
                        source.constants.insert(v);
                    }
                }
            }
            out.entry(addr).or_insert(source);
        }
    }
    out
});

/// The executable's `.rdata`, when `FUZZ_EXE` names it.
fn rdata() -> Option<&'static (u32, Vec<u8>)> {
    RDATA_BYTES.as_ref()
}

static RDATA_BYTES: LazyLock<Option<(u32, Vec<u8>)>> = LazyLock::new(|| {
    let path = std::env::var_os("FUZZ_EXE")?;
    let file = std::fs::read(path).ok()?;
    let sections = engine_core::exe::sections(&file).ok()?;
    let section = sections.into_iter().find(|s| s.va == RDATA.start)?;
    Some((section.va, section.raw))
});

/// `explore`'s worlds hold `'static` lists, as its own tests' rows are; a run makes a few per function and ends.
fn leak<T>(v: Vec<T>) -> &'static [T] {
    Vec::leak(v)
}

/// The addresses of the functions that run as themselves.
static HELPERS: LazyLock<HashSet<u32>> = LazyLock::new(|| {
    [&LEAVES, &SHARED]
        .iter()
        .flat_map(|family| (family.funcs)())
        .map(|(at, _)| at)
        .collect()
});

/// What a function's worlds hold, from its source.
fn worlds_of(addr: u32, source: &Source, stand_ins: bool, seeds: u32, varied: usize) -> Worlds {
    let mut words: Vec<u32> = PLAIN_WORDS.to_vec();
    words.extend((source.compared.iter().copied()).filter(|w| !PLAIN_WORDS.contains(w)));
    words.truncate(32);
    let mut pool: Vec<u32> = words.clone();
    pool.extend((source.words.iter().copied()).filter(|w| !words.contains(w)));
    pool.truncate(64);
    pool.extend((5..16).filter(|w| !words.contains(w)));
    let objects = (pool.len() / 4).max(4);
    pool.extend((0..objects as u32).map(|n| ARENA + (1 + n % 4) * 0x1000));
    let pool = leak(pool);
    let mut args = vec![Arg::Object(0)];
    args.extend((1..ARGUMENTS).map(|_| Arg::Of(pool)));
    let answers: Vec<u32> = if stand_ins {
        (source.callees.iter().copied())
            .filter(|at| *at != addr && !HELPERS.contains(at))
            .collect()
    } else {
        Vec::new()
    };
    let mut data = Vec::new();
    if let Some((va, raw)) = rdata() {
        let mut seen = BTreeSet::new();
        for &at in &source.constants {
            for word in 0..4 {
                let at = (at & !3).wrapping_add(4 * word);
                let off = (at - va) as usize;
                if let Some(bytes) = raw.get(off..off + 4) {
                    if seen.insert(at) {
                        data.push((at, u32::from_le_bytes(bytes.try_into().unwrap())));
                    }
                }
            }
        }
    }
    Worlds {
        args: leak(args),
        answers: leak(answers),
        data: leak(data),
        fills: &[],
        words: leak(words),
        seeds,
        chosen: &[],
        floats: false,
        varied,
    }
}

fn stop_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_else(|| "a stop with no message".to_string())
}

fn one_line(text: &str) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c == '\n' || c == '\t' { ' ' } else { c })
        .collect();
    flat.chars().take(KEEP_TEXT).collect()
}

enum Outcome {
    Equal(String),
    Differs(String),
    Unusable(String),
}

fn judge(report: &Report) -> Outcome {
    if report.runs == 0 {
        return Outcome::Unusable("nothing ran".into());
    }
    if report.found == 0 {
        return Outcome::Equal(format!("{} runs", report.runs));
    }
    let real = report
        .first
        .iter()
        .find(|d| !matches!(d.what, Found::StoppedAlike { .. }));
    match real {
        None if report.found <= report.stopped => Outcome::Equal(format!(
            "{} runs, {} stopped alike",
            report.runs, report.stopped
        )),
        None => Outcome::Differs(format!(
            "{} of {} runs differ, the kept ones stopped alike: {}",
            report.found,
            report.runs,
            one_line(&report.first[0].to_string())
        )),
        Some(d) => Outcome::Differs(format!(
            "seed {:#x}, {} of {} runs differ: {}",
            d.case.word(0),
            report.found,
            report.runs,
            one_line(&d.to_string())
        )),
    }
}

/// One comparison, on a thread of its own with a deep stack: a made-up tree can send a function a few thousand calls
/// deep into itself.
fn compare(native: (u32, AbiFn), said: Worlds, timeout: Duration) -> Result<Outcome, String> {
    let (send, receive) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            let run = catch_unwind(AssertUnwindSafe(|| {
                FAMILIES
                    .iter()
                    .chain([&&LEAVES, &&SHARED])
                    .fold(Diff::new(native), |diff, family| {
                        diff.family_with_doubles(family)
                    })
                    .compares_calls_to_stand_ins()
                    .explore(native.0, said)
                    .run()
            }));
            let run = run.map(|report| judge(&report));
            let _ = send.send(run.map_err(|stop| stop_text(stop.as_ref())));
        });
    if let Err(why) = spawned {
        return Err(format!("no thread: {why}"));
    }
    match receive.recv_timeout(timeout) {
        Ok(result) => result,
        Err(_) => Err(format!("still running after {}s", timeout.as_secs())),
    }
}

struct Line {
    family: &'static str,
    name: String,
    outcome: Outcome,
    mode: &'static str,
    seconds: f64,
}

fn line_text(addr: u32, line: &Line) -> String {
    let (status, detail) = match &line.outcome {
        Outcome::Equal(d) => ("equal", d),
        Outcome::Differs(d) => ("differs", d),
        Outcome::Unusable(d) => ("unusable", d),
    };
    format!(
        "{addr:08x}\t{}\t{}\t{status}\t{}\t{:.1}\t{}",
        line.family,
        line.name,
        line.mode,
        line.seconds,
        one_line(detail)
    )
}

/// Compares one function: its callees made up first, then running as themselves when no world ends that way.
fn fuzz_one(addr: u32, native: AbiFn, family: &'static str, seeds: u32, varied: usize) -> Line {
    let started = Instant::now();
    let source = sources().get(&addr).cloned().unwrap_or_default();
    let timeout = Duration::from_secs(env_number("FUZZ_TIMEOUT", 180) as u64);
    let mut tried = Vec::new();
    let with_stand_ins = worlds_of(addr, &source, true, seeds, varied);
    let modes = if with_stand_ins.answers.is_empty() {
        vec![(with_stand_ins, "real-callees")]
    } else {
        vec![
            (with_stand_ins, "stand-ins"),
            (
                worlds_of(addr, &source, false, seeds, varied),
                "real-callees",
            ),
        ]
    };
    for (said, mode) in modes {
        match compare((addr, native), said, timeout) {
            Ok(outcome) => {
                return Line {
                    family,
                    name: source.name,
                    outcome,
                    mode,
                    seconds: started.elapsed().as_secs_f64(),
                };
            }
            Err(why) => {
                let timed_out = why.starts_with("still running");
                tried.push(format!("{mode}: {}", one_line(&why)));
                if timed_out {
                    break;
                }
            }
        }
    }
    Line {
        family,
        name: source.name,
        outcome: Outcome::Unusable(tried.join(" | ")),
        mode: "-",
        seconds: started.elapsed().as_secs_f64(),
    }
}

fn silence_panics() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| std::panic::set_hook(Box::new(|_| {})));
}

/// The functions to compare: `FUZZ_ONLY`'s, or the members of `FUZZ_FAMILIES`, then `FUZZ_SHARD`'s share.
fn selected() -> Vec<(u32, AbiFn, &'static str)> {
    let only: Vec<u32> = env_or("FUZZ_ONLY", "")
        .split(',')
        .filter_map(|a| {
            let a = a.trim().trim_start_matches("0x").replace('_', "");
            u32::from_str_radix(&a, 16).ok()
        })
        .collect();
    let wanted = env_or("FUZZ_FAMILIES", DEFAULT_FAMILIES);
    let wanted: Vec<&str> = wanted.split(',').map(str::trim).collect();
    let mut out = Vec::new();
    for family in FAMILIES.iter() {
        if only.is_empty() && !wanted.contains(&family.name) {
            continue;
        }
        for (at, f) in (family.funcs)() {
            if only.is_empty() || only.contains(&at) {
                out.push((at, f, family.name));
            }
        }
    }
    out.sort_by_key(|(at, ..)| *at);
    out.dedup_by_key(|(at, ..)| *at);
    if let Some((i, n)) = env_or("FUZZ_SHARD", "")
        .split_once('/')
        .and_then(|(i, n)| {
            Some((
                i.trim().parse::<usize>().ok()?,
                n.trim().parse::<usize>().ok()?,
            ))
        })
        .filter(|(i, n)| *n > 0 && i < n)
    {
        out = out
            .into_iter()
            .enumerate()
            .filter(|(k, _)| k % n == i)
            .map(|(_, f)| f)
            .collect();
    }
    out
}

fn addresses_in(path: &Path) -> Vec<u32> {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    text.lines()
        .filter_map(|l| u32::from_str_radix(l.get(..8)?, 16).ok())
        .collect()
}

fn append(path: &Path, text: &str) {
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .expect("the output file opens");
    writeln!(file, "{text}").expect("the output file takes a line");
    file.flush().expect("the output file flushes");
}

#[test]
#[ignore = "a private tool: cargo test -p engine --test typed_fuzz -- --ignored fuzz_natives"]
fn fuzz_natives() {
    silence_panics();
    let out = PathBuf::from(env_or(
        "FUZZ_OUT",
        concat!(env!("CARGO_TARGET_TMPDIR"), "/fuzz-natives.tsv"),
    ));
    let started_path = PathBuf::from(format!("{}.started", out.display()));
    let done: HashSet<u32> = addresses_in(&out).into_iter().collect();
    let mut starts = BTreeMap::<u32, u32>::new();
    for at in addresses_in(&started_path) {
        *starts.entry(at).or_default() += 1;
    }
    // Under way twice when the watchdog ended the process: that function ends it.
    for (&at, &n) in &starts {
        if n >= 2 && !done.contains(&at) {
            append(
                &out,
                &format!(
                    "{at:08x}\t-\t{}\tunusable\t-\t0\tthe process ended twice while it ran (a loop past the watchdog)",
                    sources().get(&at).map_or("", |s| s.name.as_str())
                ),
            );
        }
    }
    let done: HashSet<u32> = addresses_in(&out).into_iter().collect();
    let todo: VecDeque<_> = selected()
        .into_iter()
        .filter(|(at, ..)| !done.contains(at))
        .collect();
    let total = todo.len();
    eprintln!(
        "typed_fuzz: {total} functions to compare, into {} ({})",
        out.display(),
        if rdata().is_some() {
            "with the executable's constants"
        } else {
            "constants made up"
        }
    );
    let seeds = env_number("FUZZ_SEEDS", 32) as u32;
    let varied = env_number("FUZZ_VARY", 8);
    let jobs = env_number(
        "FUZZ_JOBS",
        std::thread::available_parallelism().map_or(2, usize::from),
    )
    .max(1);
    let todo = Arc::new(Mutex::new(todo));
    let files = Arc::new(Mutex::new((out, started_path)));
    let counts = Arc::new(Mutex::new([0usize; 3]));
    let workers: Vec<_> = (0..jobs)
        .map(|_| {
            let todo = Arc::clone(&todo);
            let files = Arc::clone(&files);
            let counts = Arc::clone(&counts);
            std::thread::spawn(move || loop {
                let Some((at, native, family)) = todo.lock().unwrap().pop_front() else {
                    break;
                };
                {
                    let files = files.lock().unwrap();
                    append(&files.1, &format!("{at:08x}"));
                }
                let line = fuzz_one(at, native, family, seeds, varied);
                let k = match line.outcome {
                    Outcome::Equal(_) => 0,
                    Outcome::Differs(_) => 1,
                    Outcome::Unusable(_) => 2,
                };
                counts.lock().unwrap()[k] += 1;
                let text = line_text(at, &line);
                let files = files.lock().unwrap();
                append(&files.0, &text);
                if k == 1 {
                    eprintln!("{text}");
                }
            })
        })
        .collect();
    for worker in workers {
        let _ = worker.join();
    }
    let [equal, differs, unusable] = *counts.lock().unwrap();
    eprintln!("typed_fuzz: {equal} equal, {differs} differ, {unusable} unusable of {total}");
}

/// The tool finds the two native slips main 5848a1e1 is known to have: `BarterMenu::DoEnter` (`0072e370`, issue #27)
/// hands `007242f0` the menu where the executable hands it the vendor's list, and `RouletteMenu::DoClick` (`007bc870`)
/// compares the bet unsigned where the executable compares it signed.
#[test]
#[ignore = "a private tool: cargo test -p engine --test typed_fuzz -- --ignored self_check"]
fn self_check() {
    silence_panics();
    let seeds = env_number("FUZZ_SEEDS", 96) as u32;
    let varied = env_number("FUZZ_VARY", 48);
    let mut missed = Vec::new();
    for addr in [0x0072_e370u32, 0x007b_c870] {
        let native = FAMILIES
            .iter()
            .flat_map(|family| {
                (family.funcs)()
                    .into_iter()
                    .map(move |(at, f)| (at, f, family.name))
            })
            .find(|(at, ..)| *at == addr);
        let Some((_, native, family)) = native else {
            panic!("{addr:08x} has no native function");
        };
        let line = fuzz_one(addr, native, family, seeds, varied);
        let text = line_text(addr, &line);
        eprintln!("{text}");
        if !matches!(line.outcome, Outcome::Differs(_)) {
            missed.push(text);
        }
    }
    assert!(missed.is_empty(), "not flagged:\n{}", missed.join("\n"));
}
