//! Every native function of some families against its translation, in worlds a guided search finds on the translation,
//! with no row per function: what a function takes and compares with is read from its own source and its translation's.
//!
//! A world is a seed (every word of memory that nobody set is a function of it and the word's address: mostly 0, a small
//! number, an object of the arena, sometimes a float or any bits), the call's words, and the words set on top of that.
//! The arena's objects start with a table of made-up functions. The callees the native's source names (and any made-up
//! function a run reaches) answer words that sit in memory too, one per call, so that they are words a run reads like any
//! other. Leaves and shared helpers run as themselves.
//!
//! The search runs the translation alone. Each run's accesses (in order, with the stores, calls' answers included) make its
//! features: the pairs of consecutive places it touched (a field of the objects, a global, an answer; everything else is
//! one place), with how often. A world whose run has a pair no run had before joins the corpus; one with only a new count
//! of a pair joins while that pair has brought fewer than [`BUCKET_ENTRIES`]. From each world of the corpus come its
//! single-word changes: the words its run read (those the run of its parent did not read first) and the call's words,
//! each set to the words the native or the translation compares with, those ±1, 0, 1, -1, small numbers, an object or a
//! word read beside it; a pointer the call takes only to an object or 0. They go in order, the newest and the oldest
//! world that brought a new pair taking turns, those with new counts after them; when every one is done, two of them at a
//! time at random. A world that stops on memory or a function it does not have gets it and runs again.
//!
//! When the search's time or runs are spent, up to `FUZZ_COMPARE` worlds are compared: half of them from the corpus (those
//! that brought new pairs first, spread over the search), the rest each with one of its new words at 0, -1 or 1; with the
//! harness's own comparison (return value, memory, the calls to the made-up callees and their words).
//!
//! A private tool, not part of the suite: every test here is `#[ignore]`d. Each function writes one line to `FUZZ_OUT`
//! (by default `fuzz-natives.tsv` in Cargo's test directory): address, family, name, `equal`, `differs` or
//! `unusable`, the callees' mode, seconds, what the search came to, and the first difference with its world or the
//! reason. A run that the harness's watchdog ends picks up where it was when it runs again; a function that was under way
//! twice when that happened is written down as unusable.
//!
//! - `FUZZ_FAMILIES`: comma-separated family names (`interface,ai,forms,cell_refs,magic`).
//! - `FUZZ_ONLY`: comma-separated hex addresses, instead of the families.
//! - `FUZZ_SHARD`: `i/n`, every `n`th function from the `i`th.
//! - `FUZZ_SECONDS` (20) and `FUZZ_RUNS` (100000): the search's budget per function; `FUZZ_COMPARE` (500): the most
//!   worlds compared.
//! - `FUZZ_JOBS` (the processors), `FUZZ_TIMEOUT` (seconds per function, 240).
//! - `FUZZ_EXE`: the unpacked executable, whose `.rdata` then fills the pages of constants; without it they are made up,
//!   the same on both sides.

use engine as _;
use engine_core::abi::{AbiFn, Ret};
use engine_core::mem::{accesses_of, Access};
use engine_core::typed::diff::{Diff, Found, Input, Report};
use engine_core::typed::leaf::LEAVES;
use engine_core::typed::moved::{SLAB_RANGE, TOKEN_RANGE};
use engine_core::typed::shared::SHARED;
use engine_core::units::crt::set_x87_control_word;
use engine_core::x87::{set_control_word, DEFAULT_CONTROL_WORD};
use engine_core::Engine;
use engine_typed::FAMILIES;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::io::Write as _;
use std::ops::Range;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{mpsc, Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};

const DEFAULT_FAMILIES: &str = "interface,ai,forms,cell_refs,magic";
const PAGE: u32 = 0x1000;
/// The arena's objects, [`OBJECT_SPAN`] bytes each, mapped a page at a time as runs ask.
const ARENA: u32 = 0x0600_0000;
const OBJECT_SPAN: u32 = 0x8000;
const OBJECTS: u32 = 16;
/// The objects' tables, a page each, and the made-up functions they hold.
const TABLES: u32 = 0x0610_0000;
const FUNCTIONS: u32 = 0x0620_0000;
/// What the made-up callees answer, [`LOOPS`] words each.
const ANSWERS: u32 = 0x0630_0000;
const ANSWERS_END: u32 = 0x0640_0000;
const LOOPS: u32 = 32;
const CALLS: u32 = 4000;
const CODE: Range<u32> = 0x0040_1000..0x00fd_f000;
const RDATA: Range<u32> = 0x00fd_f000..0x0118_3000;
/// The executable's constants and globals (`.rdata`, `.data`, `.tls`): each word a place of its own.
const GLOBALS: Range<u32> = 0x00fd_f000..0x0127_4000;
/// How many corpus entries new counts of one pair may bring.
const BUCKET_ENTRIES: u32 = 3;
/// How often a world may grow before it is given up.
const GROWTH: usize = 120;
/// The loads and stores one run may make.
const WORK: u64 = 20_000;
/// The worlds the corpus starts from.
const BASES: u32 = 4;
/// How many of a new world's words get the values around it, for the comparison.
const VARIATION_SLOTS: usize = 4;
/// How many single-word changes one turn tries.
const TURN: usize = 16;
const KEEP_TEXT: usize = 900;
const MARK_NATIVE: &str = "// Typed from ";
const MARK_TRANSLATION: &str = "// Translated from ";

// ---- The sources ------------------------------------------------------------------------------------------------------

/// What a function's source says, with the helpers of its file it calls.
#[derive(Default, Clone)]
struct Source {
    name: String,
    /// The type it answers, "" for none.
    ret: String,
    /// Whether each word it takes is a pointer (`Ptr`, a reference), when its signature says.
    params: Option<Vec<bool>>,
    /// The literals it compares with (`==`, `<`, a match arm, a range's end).
    compared: BTreeSet<u32>,
    callees: BTreeSet<u32>,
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

/// Whether the token from `start` to `end` of `code` is compared with: after a comparison or a range's `..`, or before
/// a match arm's `=>`, a pattern's `|` or a `..`.
fn is_compared(code: &str, start: usize, end: usize) -> bool {
    let before = code[..start].trim_end();
    let after = code[end..].trim_start();
    ["==", "!=", "<=", ">=", "<", ">", ".."]
        .iter()
        .any(|op| before.ends_with(op))
        || ["=>", "|", ".."].iter().any(|op| after.starts_with(op))
}

/// The identifiers and integer literals of a line of code, its comment left out, each with whether it is compared with.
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

fn address_after(text: &str, marker: &str) -> Option<u32> {
    let rest = text.split_once(marker)?.1.trim_start();
    let rest = rest.strip_prefix("0x").unwrap_or(rest);
    u32::from_str_radix(rest.get(..8)?, 16).ok()
}

/// The name of a function defined at the start of `line`.
fn top_fn_name(line: &str) -> Option<&str> {
    let rest = ["fn ", "pub fn ", "pub(crate) fn ", "pub(super) fn "]
        .iter()
        .find_map(|p| line.strip_prefix(p))?;
    rest.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .next()
        .filter(|n| !n.is_empty())
}

/// The line after the body that starts at `from`: the first `}` in column 0.
fn body_end(lines: &[&str], from: usize) -> usize {
    (from..lines.len())
        .find(|&k| lines[k] == "}")
        .map_or(lines.len(), |k| k + 1)
}

/// The functions of a file with no address of their own, by name: where their bodies are.
fn helper_fns<'a>(lines: &[&'a str]) -> HashMap<&'a str, (usize, usize)> {
    let mut out = HashMap::new();
    for (k, line) in lines.iter().enumerate() {
        let Some(name) = top_fn_name(line) else {
            continue;
        };
        let mut above = k;
        let mut marked = false;
        while above > 0 {
            above -= 1;
            let l = lines[above].trim_start();
            if l.contains(MARK_NATIVE) || l.contains(MARK_TRANSLATION) {
                marked = true;
                break;
            }
            if !(l.starts_with("//") || l.starts_with("#[")) {
                break;
            }
        }
        if !marked {
            out.insert(name, (k, body_end(lines, k + 1)));
        }
    }
    out
}

/// The words a signature takes (`e: &mut Engine` first, then each parameter; 64-bit ones take two), each with whether
/// it is a pointer.
fn params(lines: &[&str]) -> Option<Vec<bool>> {
    let mut text = String::new();
    for line in lines {
        text.push_str(line.split("//").next().unwrap_or(""));
        text.push(' ');
        if line.contains('{') {
            break;
        }
    }
    let open = text.find('(')?;
    let mut depth = 0i32;
    let mut params = Vec::new();
    let mut current = String::new();
    let mut closed = false;
    for c in text[open + 1..].chars() {
        match c {
            ')' if depth == 0 => {
                params.push(std::mem::take(&mut current));
                closed = true;
                break;
            }
            '(' | '<' | '[' => {
                depth += 1;
                current.push(c);
            }
            ')' | '>' | ']' => {
                depth -= 1;
                current.push(c);
            }
            ',' if depth == 0 => params.push(std::mem::take(&mut current)),
            _ => current.push(c),
        }
    }
    if !closed {
        return None;
    }
    let mut params: Vec<&str> = params
        .iter()
        .map(|p| p.trim())
        .filter(|p| !p.is_empty())
        .collect();
    if params.first().is_some_and(|p| p.contains("Engine")) {
        params.remove(0);
    }
    let mut words = Vec::new();
    for p in &params {
        let ty = p.split_once(':').map_or(*p, |(_, t)| t).trim();
        if ["f64", "u64", "i64"].contains(&ty) {
            words.extend([false, false]);
        } else if ty.ends_with("ScriptArgs") {
            words.extend([true; 8]);
        } else {
            words.push(ty.starts_with("Ptr") || ty.starts_with('&'));
        }
    }
    Some(words)
}

/// Adds the literals and callees of the lines `from..to`, and of the helpers they name, to `source`.
fn collect(
    lines: &[&str],
    (from, to): (usize, usize),
    named: &BTreeMap<String, u32>,
    helpers: &HashMap<&str, (usize, usize)>,
    seen: &mut HashSet<String>,
    source: &mut Source,
) {
    for line in &lines[from.min(lines.len())..to.min(lines.len())] {
        let (names, mut numbers) = tokens(line);
        for &(name, compared) in &names {
            if let Some(&v) = named.get(name) {
                numbers.push((v, compared));
            }
            if let Some(&(a, b)) = helpers.get(name) {
                if seen.insert(name.to_string()) {
                    collect(lines, (a + 1, b), named, helpers, seen, source);
                }
            }
        }
        for (v, compared) in numbers {
            if CODE.contains(&v) {
                source.callees.insert(v);
            } else if compared && !RDATA.contains(&v) {
                source.compared.insert(v);
            }
        }
    }
}

/// The source of the function whose marker is at byte `offset` of the file at `path`.
fn source_at(path: &Path, offset: usize) -> Source {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Source::default();
    };
    let named = constants(&text);
    let lines: Vec<&str> = text.lines().collect();
    let start = text[..offset.min(text.len())].matches('\n').count();
    let end = body_end(&lines, start + 1);
    let helpers = helper_fns(&lines);
    let mut source = Source::default();
    if let Some(k) = (start + 1..end).find(|&k| top_fn_name(lines[k]).is_some()) {
        source.name = top_fn_name(lines[k]).unwrap_or("").to_string();
        source.params = params(&lines[k..end]);
        let head: String = (lines[k..end].iter())
            .map(|l| l.split("//").next().unwrap_or(""))
            .collect::<Vec<_>>()
            .join(" ");
        let head = head.split('{').next().unwrap_or("");
        source.ret = head
            .rsplit_once("->")
            .map_or(String::new(), |(_, t)| t.trim().to_string());
    }
    let mut seen = HashSet::new();
    collect(
        &lines,
        (start + 1, end),
        &named,
        &helpers,
        &mut seen,
        &mut source,
    );
    source
}

/// Where each function's marker is, native and translated: file and byte.
struct Index {
    native: HashMap<u32, (PathBuf, usize)>,
    translation: HashMap<u32, (PathBuf, usize)>,
}

static INDEX: LazyLock<Index> = LazyLock::new(|| {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut paths = Vec::new();
    if let Ok(entries) = std::fs::read_dir(&crates) {
        for entry in entries.flatten() {
            if entry.file_name().to_string_lossy().starts_with("engine-") {
                files(&entry.path().join("src"), &mut paths);
            }
        }
    }
    let mut index = Index {
        native: HashMap::new(),
        translation: HashMap::new(),
    };
    for path in paths {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (marker, map) in [
            (MARK_NATIVE, &mut index.native),
            (MARK_TRANSLATION, &mut index.translation),
        ] {
            for (at, _) in text.match_indices(marker) {
                if let Some(addr) = address_after(&text[at..], marker) {
                    map.entry(addr).or_insert_with(|| (path.clone(), at));
                }
            }
        }
    }
    index
});

fn source_of(map: &HashMap<u32, (PathBuf, usize)>, addr: u32) -> Source {
    map.get(&addr)
        .map(|(path, at)| source_at(path, *at))
        .unwrap_or_default()
}

/// The executable's `.rdata`, when `FUZZ_EXE` names it.
static RDATA_BYTES: LazyLock<Option<(u32, Vec<u8>)>> = LazyLock::new(|| {
    let path = std::env::var_os("FUZZ_EXE")?;
    let file = std::fs::read(path).ok()?;
    let sections = engine_core::exe::sections(&file).ok()?;
    let section = sections.into_iter().find(|s| s.va == RDATA.start)?;
    Some((section.va, section.raw))
});

/// The diff harness's inputs are `'static`, as its tests' rows are; a run makes one list per function and ends.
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

// ---- Worlds -----------------------------------------------------------------------------------------------------------

fn mix(seed: u32, at: u32) -> u32 {
    let mut h = seed.wrapping_mul(0x9e37_79b9) ^ at.wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    h ^ (h >> 15)
}

fn float_bits(h: u32) -> u32 {
    let whole = f32::from(((h >> 8) & 0xfff) as u16) - 1900.0;
    (whole / 7.3).to_bits()
}

fn object(n: u32) -> u32 {
    ARENA + (n % OBJECTS) * OBJECT_SPAN
}

fn word(seed: u32, at: u32) -> u32 {
    let h = mix(seed, at);
    let rest = h & 0x0fff_ffff;
    match h >> 28 {
        0..=5 => 0,
        6..=8 => object(rest),
        9 => 1,
        10 | 11 => 2 + rest % 14,
        12 => float_bits(rest),
        13 => u32::MAX,
        14 => rest % 0x100,
        _ => mix(rest, seed),
    }
}

fn held(seed: u32, at: u32) -> u32 {
    if (TABLES..TABLES + OBJECTS * PAGE).contains(&at) {
        FUNCTIONS + (at - TABLES)
    } else if (ARENA..ARENA + OBJECTS * OBJECT_SPAN).contains(&at)
        && (at - ARENA) % OBJECT_SPAN == 0
    {
        TABLES + (at - ARENA) / OBJECT_SPAN * PAGE
    } else {
        word(seed, at)
    }
}

/// Whether a world may hold this page: not where the engine keeps handles (`typed::moved`), its own routines or the end
/// of the address space.
fn may_hold(page: u32) -> bool {
    !(SLAB_RANGE.start..TOKEN_RANGE.end).contains(&page)
        && !(0x7e00_0000..0x8000_0000).contains(&page)
        && page < 0xf000_0000
}

fn put_page(e: &mut Engine, seed: u32, page: u32) {
    e.map(page, PAGE);
    let mut bytes = Vec::with_capacity(PAGE as usize);
    match RDATA_BYTES.as_ref().filter(|_| RDATA.contains(&page)) {
        Some((va, raw)) => {
            let off = (page - *va) as usize;
            bytes.extend((off..off + PAGE as usize).map(|k| raw.get(k).copied().unwrap_or(0)));
        }
        None => {
            for at in (page..page + PAGE).step_by(4) {
                bytes.extend(held(seed, at).to_le_bytes());
            }
        }
    }
    e.mem.write(page, &bytes);
}

/// What one function's worlds share.
struct Ctx {
    addr: u32,
    /// The callees that answer made-up words.
    answers: Vec<u32>,
    /// The words a changed word is set to, the likeliest first.
    favoured: Vec<u32>,
    /// Whether each of the call's words is a pointer: an object, or 0.
    pointers: Vec<bool>,
}

fn ctx_of(addr: u32, native: &Source, translation: &Source, stand_ins: bool) -> Ctx {
    let mut favoured: Vec<u32> = vec![0, 1, u32::MAX, 2, 3, 4];
    let mut add = |v: u32| {
        if !favoured.contains(&v) {
            favoured.push(v);
        }
    };
    for &v in native.compared.iter().chain(&translation.compared) {
        for w in [v, v.wrapping_sub(1), v.wrapping_add(1)] {
            add(w);
        }
    }
    for w in [
        5,
        6,
        7,
        8,
        10,
        16,
        0x64,
        0x8000_0000,
        0x7fff_ffff,
        0x3f80_0000,
        0xbf80_0000,
        0x3f00_0000,
    ] {
        add(w);
    }
    favoured.truncate(96);
    let answers = if stand_ins {
        (native.callees.iter().copied())
            .filter(|at| *at != addr && !HELPERS.contains(at))
            .collect()
    } else {
        Vec::new()
    };
    Ctx {
        addr,
        answers,
        favoured,
        pointers: native.params.clone().unwrap_or_else(|| {
            let mut words = vec![false; 8];
            words[0] = true;
            words
        }),
    }
}

#[derive(Clone, Default, Debug)]
struct World {
    seed: u32,
    args: Vec<u32>,
    pages: BTreeSet<u32>,
    /// Made-up functions a run reached, in the order they were found (their answers' place).
    functions: Vec<u32>,
    /// The words set on top of the seed's: address, bytes, value.
    mem: BTreeMap<u32, (u8, u64)>,
}

fn base_world(ctx: &Ctx, seed: u32) -> World {
    let plain = ctx.favoured.len().min(6);
    let args = (ctx.pointers.iter().enumerate())
        .map(|(k, &pointer)| {
            if pointer {
                object(k as u32)
            } else {
                ctx.favoured[mix(seed ^ 0xa5a5, k as u32) as usize % plain]
            }
        })
        .collect();
    World {
        seed,
        args,
        ..World::default()
    }
}

/// Makes the world in `e`: its pages, the answers and doubles of the made-up callees, the words set; answers the call's
/// words.
fn build(e: &mut Engine, ctx: &Ctx, w: &World) -> Vec<u32> {
    let mut pages = w.pages.clone();
    pages.extend(
        (w.mem.keys())
            .filter(|at| !(ANSWERS..ANSWERS_END).contains(*at))
            .map(|at| at & !(PAGE - 1)),
    );
    for &page in &pages {
        put_page(e, w.seed, page);
    }
    let callees: Vec<u32> = ctx.answers.iter().chain(&w.functions).copied().collect();
    let size = (callees.len() as u32 * LOOPS * 4)
        .next_multiple_of(PAGE)
        .max(PAGE);
    e.map(ANSWERS, size);
    let mut bytes = Vec::with_capacity(size as usize);
    for &at in &callees {
        for ran in 1..=LOOPS {
            let key = at.wrapping_add(ran.wrapping_mul(0x0011_0003));
            bytes.extend(word(w.seed ^ 0x5bd1, key).to_le_bytes());
        }
    }
    e.mem.write(ANSWERS, &bytes);
    for (&at, &(n, value)) in &w.mem {
        e.mem.write(at, &value.to_le_bytes()[..usize::from(n)]);
    }
    let count: Rc<RefCell<BTreeMap<u32, u32>>> = Rc::default();
    for (k, &at) in callees.iter().enumerate() {
        let slots = ANSWERS + k as u32 * LOOPS * 4;
        let count = Rc::clone(&count);
        e.register_double(at, move |e: &mut Engine, words: &[u32]| {
            CALLED.with(|log| {
                if let Some(log) = log.borrow_mut().as_mut() {
                    log.push((at, words.to_vec()));
                }
            });
            let mut count = count.borrow_mut();
            let ran = count.entry(at).or_default();
            *ran += 1;
            assert!(*ran < CALLS, "made-up {at:08x} ran {CALLS} times");
            // A loop up to a callee's answer of 0, or of 1, ends in the end.
            let eax = match *ran {
                r if r <= LOOPS => e.mem.u32(slots + 4 * (r - 1)),
                r if r % (4 * LOOPS) < 2 * LOOPS => 0,
                _ => 1,
            };
            Ret {
                eax,
                edx: !eax,
                st0: f64::from(f32::from_bits(float_bits(eax))),
            }
        });
    }
    w.args.clone()
}

thread_local! {
    /// The calls to made-up callees with their words, while a world is recorded.
    static CALLED: RefCell<Option<Vec<(u32, Vec<u32>)>>> = const { RefCell::new(None) };
}

/// Writes what the translation does in each world to `FUZZ_DUMP`, for a run of the executable elsewhere: address,
/// return types, seed, words, made-up callees in order, words set, eax, edx, st0's bits, a stack address, calls, stores.
fn dump(ctx: &Ctx, worlds: &[World]) {
    static FILE: LazyLock<Option<Mutex<std::fs::File>>> = LazyLock::new(|| {
        let path = std::env::var_os("FUZZ_DUMP")?;
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .ok()?;
        Some(Mutex::new(file))
    });
    let Some(file) = FILE.as_ref() else {
        return;
    };
    let hex = |words: &[u32]| {
        (words.iter())
            .map(|v| format!("{v:x}"))
            .collect::<Vec<_>>()
            .join(",")
    };
    let native = source_of(&INDEX.native, ctx.addr).ret;
    let translation = source_of(&INDEX.translation, ctx.addr).ret;
    let mut text = String::new();
    for w in worlds {
        let mut e = Engine::new_untyped_from_kept_table();
        let stack = e.with_stack(8, |_, p| p.addr());
        e.tls();
        set_x87_control_word(&mut e, DEFAULT_CONTROL_WORD);
        let args = build(&mut e, ctx, w);
        e.mem.limit_work(WORK);
        CALLED.with(|log| *log.borrow_mut() = Some(Vec::new()));
        let (run, accesses) =
            accesses_of(|| catch_unwind(AssertUnwindSafe(|| e.call(ctx.addr, &args))));
        let calls = CALLED
            .with(|log| log.borrow_mut().take())
            .unwrap_or_default();
        set_control_word(DEFAULT_CONTROL_WORD);
        let Ok(ret) = run else {
            continue;
        };
        let stored: BTreeSet<u32> = (accesses.iter())
            .filter(|a| a.store)
            .flat_map(|a| a.at..a.at.saturating_add(u32::from(a.bytes)))
            .collect();
        if stored.len() > 4096 || calls.len() > 400 {
            continue;
        }
        let Ok(stores) = catch_unwind(AssertUnwindSafe(|| {
            (stored.iter())
                .map(|&at| format!("{at:x}={:x}", e.mem.u8(at)))
                .collect::<Vec<_>>()
                .join(",")
        })) else {
            continue;
        };
        let callees: Vec<u32> = ctx.answers.iter().chain(&w.functions).copied().collect();
        let set: Vec<String> = (w.mem.iter())
            .map(|(at, (n, v))| format!("{at:x}:{n}:{v:x}"))
            .collect();
        let calls: Vec<String> = (calls.iter())
            .map(|(at, words)| format!("{at:x}({})", hex(words)))
            .collect();
        text += &format!(
            "{:08x}\t{native}|{translation}\t{:x}\t{}\t{}\t{}\t{:x}\t{:x}\t{:x}\t{stack:x}\t{}\t{stores}\n",
            ctx.addr,
            w.seed,
            hex(&w.args),
            hex(&callees),
            set.join(","),
            ret.eax,
            ret.edx,
            ret.st0.to_bits(),
            calls.join(";"),
        );
    }
    let _ = file.lock().unwrap().write_all(text.as_bytes());
}

fn stop_text(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<String>()
        .cloned()
        .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_string()))
        .unwrap_or_else(|| "a stop with no message".to_string())
}

/// What a run of the translation did.
struct Run {
    /// The pairs of consecutive places it touched, each with its count's bucket.
    features: Vec<(u64, u64)>,
    /// The words of the world it read before it stored there, in order: address, bytes, value.
    reads: Vec<(u32, u8, u64)>,
}

/// The place an access touched, the same for the same field of another object; every place outside the objects, the
/// globals and the answers is one place, so that loops and stray addresses do not make features.
fn place(at: u32) -> u64 {
    if (ARENA..ARENA + OBJECTS * OBJECT_SPAN).contains(&at) {
        1 << 32 | u64::from((at - ARENA) % OBJECT_SPAN)
    } else if (ANSWERS..ANSWERS_END).contains(&at) {
        2 << 32 | u64::from(at - ANSWERS)
    } else if (TABLES..FUNCTIONS).contains(&at) {
        3 << 32 | u64::from((at - TABLES) % PAGE)
    } else if GLOBALS.contains(&at) {
        u64::from(at)
    } else {
        4 << 32
    }
}

fn bucket(n: u32) -> u64 {
    match n {
        0..=3 => u64::from(n),
        4..=7 => 4,
        8..=15 => 5,
        16..=31 => 6,
        _ => 7,
    }
}

/// Whether a run may set the word at `at` another way: one of the world's pages or answers, no constant, table or table
/// pointer.
fn changeable(w: &World, at: u32) -> bool {
    let arena = (ARENA..ARENA + OBJECTS * OBJECT_SPAN).contains(&at);
    (w.pages.contains(&(at & !(PAGE - 1))) || (ANSWERS..ANSWERS_END).contains(&at))
        && !RDATA.contains(&at)
        && !(TABLES..TABLES + OBJECTS * PAGE).contains(&at)
        && !(arena && (at - ARENA) % OBJECT_SPAN < 4)
}

fn digest(w: &World, accesses: &[Access]) -> Run {
    let mut pairs: HashMap<u64, u32> = HashMap::new();
    let mut before = 0u64;
    let mut stored = HashSet::new();
    let mut reads = Vec::new();
    for a in accesses {
        let here = place(a.at) << 5 | u64::from(a.bytes) << 1 | u64::from(a.store);
        *pairs
            .entry(before.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ here)
            .or_default() += 1;
        before = here;
        if a.store {
            stored.extend(a.at..a.at.saturating_add(u32::from(a.bytes)));
        } else if stored.insert(a.at) && changeable(w, a.at) {
            reads.push((a.at, a.bytes, a.value));
        }
    }
    let mut features: Vec<(u64, u64)> = pairs
        .into_iter()
        .map(|(pair, n)| (pair, bucket(n)))
        .collect();
    features.sort_unstable();
    Run { features, reads }
}

fn named(text: &str, before: &str) -> Option<u32> {
    let at = text.split_once(before)?.1.get(..8)?;
    u32::from_str_radix(at, 16).ok()
}

/// Runs the translation in `w`, giving the world the pages and functions it stops at; or why it does not end.
fn run_world(ctx: &Ctx, w: &mut World) -> Result<Run, String> {
    for _ in 0..GROWTH {
        let mut e = Engine::new_untyped_from_kept_table();
        // A comparison starts with these, so its addresses are the ones found here.
        e.with_stack(8, |_, _| ());
        e.tls();
        set_x87_control_word(&mut e, DEFAULT_CONTROL_WORD);
        let args = build(&mut e, ctx, w);
        e.mem.limit_work(WORK);
        let (run, accesses) =
            accesses_of(|| catch_unwind(AssertUnwindSafe(|| e.call(ctx.addr, &args))));
        set_control_word(DEFAULT_CONTROL_WORD);
        let payload = match run {
            Ok(_) => return Ok(digest(w, &accesses)),
            Err(payload) => payload,
        };
        let text = stop_text(payload.as_ref());
        if let Some(at) = named(&text, "unmapped memory at ") {
            let page = at & !(PAGE - 1);
            if !may_hold(page) || !w.pages.insert(page) {
                return Err(text);
            }
        } else if let Some(at) = named(&text, "open function ") {
            if w.functions.contains(&at) || ctx.answers.contains(&at) {
                return Err(text);
            }
            w.functions.push(at);
        } else {
            return Err(text);
        }
    }
    Err(format!("still growing after {GROWTH} runs"))
}

// ---- The search -------------------------------------------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq)]
enum Slot {
    Arg(usize),
    Mem(u32, u8),
}

fn changed(w: &World, slot: Slot, v: u64) -> World {
    let mut w = w.clone();
    match slot {
        Slot::Arg(k) => w.args[k] = v as u32,
        Slot::Mem(at, n) => {
            w.mem.insert(at, (n, v));
        }
    }
    w
}

fn mask(bytes: u8) -> u64 {
    if bytes >= 8 {
        u64::MAX
    } else {
        (1u64 << (8 * u32::from(bytes))) - 1
    }
}

fn is_pointer(v: u64) -> bool {
    (u64::from(ARENA)..u64::from(ANSWERS_END)).contains(&v)
}

struct Entry {
    world: World,
    run: Run,
    /// The addresses its parent's run read.
    parent_reads: HashSet<u32>,
    reads_at: HashSet<u32>,
    children: Option<Vec<(Slot, u64)>>,
    next: usize,
    /// Whether it joined with a new pair, not only a pair's new count.
    new_pair: bool,
}

/// The values a word is tried with: the favoured ones, the words read beside it and objects.
fn values(
    ctx: &Ctx,
    reads: &[(u32, u8, u64)],
    bytes: u8,
    current: u64,
    k: Option<usize>,
) -> Vec<u64> {
    if bytes == 8 {
        return [0.0f64, 1.0, -1.0, 0.5]
            .iter()
            .map(|f| f.to_bits())
            .filter(|v| *v != current)
            .collect();
    }
    let near = match k {
        Some(k) => k.saturating_sub(2)..(k + 3).min(reads.len()),
        None => 0..0,
    };
    let copies = reads[near].iter().filter(|r| r.1 == bytes).map(|r| r.2);
    let objects = (0..4).map(|n| u64::from(object(n)));
    let mut out: Vec<u64> = Vec::new();
    for v in (ctx.favoured.iter().map(|v| u64::from(*v)))
        .chain(copies)
        .chain(objects)
    {
        let v = v & mask(bytes);
        if v != current && !out.contains(&v) {
            out.push(v);
        }
    }
    out
}

/// A world's single-word changes: the words its run read first that its parent's did not, then the call's words, then
/// its other words.
fn singles(ctx: &Ctx, entry: &Entry) -> Vec<(Slot, u64)> {
    let reads = &entry.run.reads;
    let mut slots: Vec<(Slot, u64, Option<usize>)> = Vec::new();
    for (k, r) in reads.iter().enumerate() {
        if !entry.parent_reads.contains(&r.0) {
            slots.push((Slot::Mem(r.0, r.1), r.2, Some(k)));
        }
    }
    for (k, &a) in entry.world.args.iter().enumerate() {
        slots.push((Slot::Arg(k), u64::from(a), None));
    }
    for (k, r) in reads.iter().enumerate() {
        if entry.parent_reads.contains(&r.0) {
            slots.push((Slot::Mem(r.0, r.1), r.2, Some(k)));
        }
    }
    let mut out = Vec::new();
    for (slot, current, k) in slots {
        let choices: Vec<u64> = match slot {
            Slot::Arg(arg) if ctx.pointers.get(arg).copied().unwrap_or(false) => (0..4)
                .map(|n| u64::from(object(n)))
                .chain([0])
                .filter(|v| *v != current)
                .collect(),
            Slot::Arg(_) => values(ctx, reads, 4, current, k),
            Slot::Mem(_, n) => values(ctx, reads, n, current, k),
        };
        for v in choices {
            out.push((slot, v));
        }
    }
    out
}

/// A new world with one of its new words (then its others) at 0, -1 or 1: the values around it, for the comparison.
fn variations(w: &World, run: &Run, parent_reads: &HashSet<u32>) -> Vec<World> {
    let new = run.reads.iter().filter(|r| !parent_reads.contains(&r.0));
    let old = run.reads.iter().filter(|r| parent_reads.contains(&r.0));
    let mut out = Vec::new();
    for r in new
        .chain(old)
        .filter(|r| r.1 <= 4 && !is_pointer(r.2))
        .take(VARIATION_SLOTS)
    {
        for v in [0, u64::MAX, 1] {
            let v = v & mask(r.1);
            if v != r.2 {
                out.push(changed(w, Slot::Mem(r.0, r.1), v));
            }
        }
    }
    out
}

#[derive(Clone, Copy)]
struct Budget {
    runs: usize,
    time: Duration,
    compare: usize,
}

impl Budget {
    fn from_env() -> Budget {
        Budget {
            runs: env_number("FUZZ_RUNS", 100_000),
            time: Duration::from_secs(env_number("FUZZ_SECONDS", 20) as u64),
            compare: env_number("FUZZ_COMPARE", 500),
        }
    }
}

#[derive(Default)]
struct Search {
    corpus: Vec<Entry>,
    /// The pairs seen, and the pairs with each count's bucket.
    pairs: HashSet<u64>,
    buckets: HashSet<(u64, u64)>,
    /// How many corpus entries joined by a new count of each pair.
    bucket_entries: HashMap<u64, u32>,
    runs: usize,
    last_new: usize,
    stopped: usize,
    first_stop: Option<String>,
    /// For each of a self-check's wanted words, the run that first met it; and the first that met them all.
    met: Vec<Option<usize>>,
    all_met: Option<usize>,
    /// Why it ended.
    end: &'static str,
}

impl Search {
    /// Whether `run` brought a new pair (`Some(true)`), only new counts of pairs that have brought few entries
    /// (`Some(false)`), or nothing new.
    fn novelty(&mut self, run: &Run) -> Option<bool> {
        let new_pair = run.features.iter().any(|(p, _)| !self.pairs.contains(p));
        let mut counted = Vec::new();
        for &(p, b) in &run.features {
            if self.buckets.insert((p, b))
                && self.pairs.contains(&p)
                && self.bucket_entries.get(&p).copied().unwrap_or(0) < BUCKET_ENTRIES
            {
                counted.push(p);
            }
        }
        self.pairs.extend(run.features.iter().map(|f| f.0));
        if new_pair {
            return Some(true);
        }
        if counted.is_empty() {
            return None;
        }
        for p in counted {
            *self.bucket_entries.entry(p).or_default() += 1;
        }
        Some(false)
    }

    fn note_wants(&mut self, w: &World, run: &Run, wants: &[Want]) {
        let mut all = true;
        for (k, (_, probe, ok)) in wants.iter().enumerate() {
            let meets = probe_value(w, run, *probe).is_some_and(ok);
            if meets && self.met[k].is_none() {
                self.met[k] = Some(self.runs);
            }
            all &= meets;
        }
        if all && !wants.is_empty() && self.all_met.is_none() {
            self.all_met = Some(self.runs);
        }
    }

    /// Runs `w`; with a new pair, or a new count of a pair that has brought few entries, it joins the corpus.
    fn try_world(&mut self, ctx: &Ctx, mut w: World, parent: HashSet<u32>, wants: &[Want]) {
        self.runs += 1;
        let run = match run_world(ctx, &mut w) {
            Ok(run) => run,
            Err(why) => {
                self.stopped += 1;
                self.first_stop.get_or_insert(why);
                return;
            }
        };
        self.note_wants(&w, &run, wants);
        let Some(new_pair) = self.novelty(&run) else {
            return;
        };
        self.last_new = self.runs;
        let reads_at = run.reads.iter().map(|r| r.0).collect();
        self.corpus.push(Entry {
            world: w,
            run,
            parent_reads: parent,
            reads_at,
            children: None,
            next: 0,
            new_pair,
        });
    }
}

struct Random(u64);

impl Random {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 16) % n.max(1) as u64) as usize
    }
}

/// The corpus entries of one kind with single changes left.
fn open_entries(corpus: &[Entry], new_pair: bool) -> Vec<usize> {
    (0..corpus.len())
        .filter(|&k| {
            let entry = &corpus[k];
            entry.new_pair == new_pair
                && entry.children.as_ref().is_none_or(|c| entry.next < c.len())
        })
        .collect()
}

/// Searches the translation's worlds until the run or time budget is spent; the entries that brought new pairs are
/// changed first.
fn search(ctx: &Ctx, budget: &Budget, wants: &[Want]) -> Search {
    let started = Instant::now();
    let mut s = Search {
        met: vec![None; wants.len()],
        ..Search::default()
    };
    let spent = |s: &Search| {
        if s.runs >= budget.runs {
            Some("run budget spent")
        } else if started.elapsed() >= budget.time {
            Some("time budget spent")
        } else {
            None
        }
    };
    for seed in 0..BASES {
        let w = base_world(ctx, seed);
        s.try_world(ctx, w, HashSet::new(), wants);
    }
    let mut random = Random(u64::from(mix(ctx.addr, 7)) | 1);
    let mut turn = 0usize;
    loop {
        if let Some(why) = spent(&s) {
            s.end = why;
            break;
        }
        if s.corpus.is_empty() {
            s.end = "no world ends";
            break;
        }
        turn += 1;
        let mut open = open_entries(&s.corpus, true);
        if open.is_empty() {
            open = open_entries(&s.corpus, false);
        }
        let pick = if turn % 2 == 0 {
            open.last()
        } else {
            open.first()
        };
        if let Some(&k) = pick {
            if s.corpus[k].children.is_none() {
                let children = singles(ctx, &s.corpus[k]);
                s.corpus[k].children = Some(children);
            }
            for _ in 0..TURN {
                let entry = &mut s.corpus[k];
                let Some(&(slot, v)) = entry.children.as_ref().and_then(|c| c.get(entry.next))
                else {
                    break;
                };
                entry.next += 1;
                let child = changed(&entry.world, slot, v);
                let parent = entry.reads_at.clone();
                s.try_world(ctx, child, parent, wants);
                if spent(&s).is_some() {
                    break;
                }
            }
            continue;
        }
        // Every single change made: two at a time, at random, mostly in the entries that brought new pairs.
        if s.corpus
            .iter()
            .all(|e| e.children.as_ref().is_some_and(Vec::is_empty))
        {
            s.end = "nothing to change";
            break;
        }
        let by_pairs: Vec<usize> = (0..s.corpus.len())
            .filter(|&k| {
                s.corpus[k].new_pair && s.corpus[k].children.as_ref().is_some_and(|c| !c.is_empty())
            })
            .collect();
        let k = if !by_pairs.is_empty() && random.below(4) != 0 {
            by_pairs[random.below(by_pairs.len())]
        } else {
            random.below(s.corpus.len())
        };
        let entry = &s.corpus[k];
        let children = entry.children.as_deref().unwrap_or(&[]);
        if children.is_empty() {
            continue;
        }
        let (a, va) = children[random.below(children.len())];
        let (b, vb) = children[random.below(children.len())];
        let child = changed(&changed(&entry.world, a, va), b, vb);
        let parent = entry.reads_at.clone();
        s.try_world(ctx, child, parent, wants);
    }
    s
}

/// Every `list.len() / n`th of `list`, at most `n`.
fn spread(list: Vec<usize>, n: usize) -> Vec<usize> {
    if list.len() <= n {
        list
    } else {
        (0..n).map(|i| list[i * list.len() / n]).collect()
    }
}

/// The worlds to compare, at most `budget.compare`: up to half of them corpus worlds, those that brought new pairs
/// first, spread over the search, then those with only new counts; the rest the values around them, in turns.
fn choose(ctx: &Ctx, s: &Search, budget: &Budget) -> Vec<World> {
    let limit = budget.compare.max(1);
    let half = limit.div_ceil(2);
    let by_pairs: Vec<usize> = (0..s.corpus.len())
        .filter(|&k| s.corpus[k].new_pair)
        .collect();
    let by_counts: Vec<usize> = (0..s.corpus.len())
        .filter(|&k| !s.corpus[k].new_pair)
        .collect();
    let mut picked = spread(by_pairs, half);
    let room = half - picked.len();
    picked.extend(spread(by_counts, room));
    picked.sort_unstable();
    let mut worlds: Vec<World> = picked.iter().map(|&k| s.corpus[k].world.clone()).collect();
    let mut around: Vec<VecDeque<World>> = (picked.iter())
        .map(|&k| {
            let e = &s.corpus[k];
            variations(&e.world, &e.run, &e.parent_reads).into()
        })
        .collect();
    while worlds.len() < limit && around.iter().any(|a| !a.is_empty()) {
        for list in &mut around {
            if worlds.len() >= limit {
                break;
            }
            if let Some(mut v) = list.pop_front() {
                if run_world(ctx, &mut v).is_ok() {
                    worlds.push(v);
                }
            }
        }
    }
    worlds
}

fn stats(s: &Search, compared: usize) -> String {
    let by_pairs = s.corpus.iter().filter(|e| e.new_pair).count();
    let mut text = format!(
        "{} runs, {} pairs, {} pair counts, corpus {} ({by_pairs} by new pairs), {compared} compared, last new at run {}, {} did not end, {}",
        s.runs,
        s.pairs.len(),
        s.buckets.len(),
        s.corpus.len(),
        s.last_new,
        s.stopped,
        s.end
    );
    if let Some(stop) = &s.first_stop {
        text += &format!(" (first stop: {})", one_line(stop, 200));
    }
    text
}

// ---- The comparison ---------------------------------------------------------------------------------------------------

fn one_line(text: &str, keep: usize) -> String {
    let flat: String = text
        .chars()
        .map(|c| if c == '\n' || c == '\t' { ' ' } else { c })
        .collect();
    flat.chars().take(keep).collect()
}

fn describe(w: &World) -> String {
    let set: Vec<String> = (w.mem.iter())
        .map(|(at, (n, v))| format!("[{at:08x}]={v:0width$x}", width = 2 * usize::from(*n)))
        .collect();
    format!(
        "seed {}, words {:08x?}, set {}",
        w.seed,
        w.args,
        set.join(" ")
    )
}

enum Outcome {
    Equal(String),
    Differs(String),
    Unusable(String),
}

fn judge(report: &Report, worlds: &[World]) -> Outcome {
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
    let world = |d: &engine_core::typed::diff::Difference| {
        worlds
            .get(d.case.word(0) as usize)
            .map_or_else(String::new, describe)
    };
    match real {
        None if report.found <= report.stopped => Outcome::Equal(format!(
            "{} runs, {} stopped alike",
            report.runs, report.stopped
        )),
        None => Outcome::Differs(format!(
            "{} of {} runs differ, the kept ones stopped alike: {}",
            report.found,
            report.runs,
            one_line(&report.first[0].to_string(), KEEP_TEXT)
        )),
        Some(d) => Outcome::Differs(format!(
            "{} of {} runs differ: {} | world {}",
            report.found,
            report.runs,
            one_line(&d.to_string(), KEEP_TEXT),
            world(d)
        )),
    }
}

/// The native against its translation in each of `worlds`.
fn compare_worlds(native: (u32, AbiFn), ctx: Rc<Ctx>, worlds: Rc<Vec<World>>) -> Report {
    let indices = leak((0..worlds.len() as u32).collect());
    FAMILIES
        .iter()
        .copied()
        .chain([&LEAVES, &SHARED])
        .fold(Diff::new(native), |diff, family| {
            diff.family_with_doubles(family)
        })
        .compares_calls_to_stand_ins()
        .max_calls(100_000)
        .inputs(&[Input::Of(indices)])
        .setup(move |e, case| build(e, &ctx, &worlds[case.word(0) as usize]))
        .run()
}

/// On a thread of its own with a deep stack (a made-up tree can send a function a few thousand calls deep into itself),
/// within `timeout`.
fn in_thread<T: Send + 'static>(
    timeout: Duration,
    f: impl FnOnce() -> T + Send + 'static,
) -> Result<T, String> {
    let (send, receive) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            let run = catch_unwind(AssertUnwindSafe(f));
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

/// A word a self-check looks at in the corpus: one of the call's, or a field of the object the call names first.
#[derive(Clone, Copy)]
enum Probe {
    Arg(usize),
    Field(u32),
}

type Want = (&'static str, Probe, fn(u32) -> bool);

fn probe_value(world: &World, run: &Run, probe: Probe) -> Option<u32> {
    match probe {
        Probe::Arg(k) => world.args.get(k).copied(),
        Probe::Field(off) => {
            let at = object(0) + off;
            (run.reads.iter()).find(|r| r.0 == at).map(|r| r.2 as u32)
        }
    }
}

/// The corpus world that meets the most of `wants`, what each of those words was in it, and the run that first met each.
fn best_state(s: &Search, wants: &[Want]) -> String {
    if wants.is_empty() {
        return String::new();
    }
    let corpus = &s.corpus;
    let first: Vec<String> = (wants.iter().zip(&s.met))
        .map(|((what, ..), met)| match met {
            Some(run) => format!("{what} at run {run}"),
            None => format!("{what} never"),
        })
        .collect();
    let all = s
        .all_met
        .map_or_else(|| "never".to_string(), |run| format!("at run {run}"));
    let first = format!("first met: {}; all at once {all}", first.join(", "));
    let score = |e: &Entry| {
        (wants.iter())
            .filter(|(_, probe, ok)| probe_value(&e.world, &e.run, *probe).is_some_and(ok))
            .count()
    };
    let Some(best) = corpus.iter().max_by_key(|e| score(*e)) else {
        return format!("no corpus; {first}");
    };
    let shown: Vec<String> = (wants.iter())
        .map(
            |(what, probe, ok)| match probe_value(&best.world, &best.run, *probe) {
                Some(v) => format!(
                    "{what}={v:#x}{}",
                    if ok(v) { "" } else { " (wanted other)" }
                ),
                None => format!("{what} not read"),
            },
        )
        .collect();
    format!(
        "{first}; best of {}: {} of {} met: {}; {}",
        corpus.len(),
        score(best),
        wants.len(),
        shown.join(", "),
        describe(&best.world)
    )
}

struct ModeResult {
    outcome: Option<Outcome>,
    stats: String,
    best: String,
}

fn mode(native: (u32, AbiFn), ctx: Ctx, budget: Budget, wants: &'static [Want]) -> ModeResult {
    let s = search(&ctx, &budget, wants);
    let worlds = choose(&ctx, &s, &budget);
    let stats = stats(&s, worlds.len());
    let best = best_state(&s, wants);
    if worlds.is_empty() {
        return ModeResult {
            outcome: None,
            stats,
            best,
        };
    }
    dump(&ctx, &worlds);
    let worlds = Rc::new(worlds);
    let report = compare_worlds(native, Rc::new(ctx), Rc::clone(&worlds));
    ModeResult {
        outcome: Some(judge(&report, &worlds)),
        stats,
        best,
    }
}

struct Line {
    family: &'static str,
    name: String,
    outcome: Outcome,
    mode: &'static str,
    seconds: f64,
    best: String,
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
        one_line(detail, 2 * KEEP_TEXT)
    )
}

fn timeout() -> Duration {
    Duration::from_secs(env_number("FUZZ_TIMEOUT", 240) as u64)
}

/// Compares one function: its callees made up first, then running as themselves when no world ends that way.
fn fuzz_one(
    addr: u32,
    native: AbiFn,
    family: &'static str,
    budget: Budget,
    wants: &'static [Want],
) -> Line {
    let started = Instant::now();
    let source = source_of(&INDEX.native, addr);
    let translation = source_of(&INDEX.translation, addr);
    let mut tried = Vec::new();
    let mut best = String::new();
    for (stand_ins, mode_name) in [(true, "stand-ins"), (false, "real-callees")] {
        let ctx = ctx_of(addr, &source, &translation, stand_ins);
        if !stand_ins
            && !tried.is_empty()
            && ctx_of(addr, &source, &translation, true).answers.is_empty()
        {
            break;
        }
        match in_thread(timeout(), move || mode((addr, native), ctx, budget, wants)) {
            Ok(result) => {
                best = result.best;
                if let Some(outcome) = result.outcome {
                    let stats = result.stats;
                    let outcome = match outcome {
                        Outcome::Equal(d) => Outcome::Equal(format!("{stats}; {d}")),
                        Outcome::Differs(d) => Outcome::Differs(format!("{stats}; {d}")),
                        Outcome::Unusable(d) => Outcome::Unusable(format!("{stats}; {d}")),
                    };
                    return Line {
                        family,
                        name: source.name,
                        outcome,
                        mode: mode_name,
                        seconds: started.elapsed().as_secs_f64(),
                        best,
                    };
                }
                tried.push(format!("{mode_name}: {}", result.stats));
            }
            Err(why) => {
                let timed_out = why.starts_with("still running");
                tried.push(format!("{mode_name}: {}", one_line(&why, 300)));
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
        best,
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
                    "{at:08x}\t-\t-\tunusable\t-\t0\tthe process ended twice while it ran (a loop past the watchdog)"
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
        if RDATA_BYTES.is_some() {
            "with the executable's constants"
        } else {
            "constants made up"
        }
    );
    let budget = Budget::from_env();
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
                let line = fuzz_one(at, native, family, budget, &[]);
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

// ---- The self-check ---------------------------------------------------------------------------------------------------

fn is_0(v: u32) -> bool {
    v == 0
}
fn is_4(v: u32) -> bool {
    v == 4
}
fn is_7(v: u32) -> bool {
    v == 7
}
fn is_17(v: u32) -> bool {
    v == 0x17
}
fn not_above_0(v: u32) -> bool {
    (v as i32) <= 0
}
fn above_0(v: u32) -> bool {
    (v as i32) > 0
}

const SECOND_OBJECT: u32 = ARENA + OBJECT_SPAN;

/// `BarterMenu::DoEnter`: id 0x17 with no current list (+0x108).
const BARTER_WANTS: &[Want] = &[
    ("id (word 1)", Probe::Arg(1), is_17),
    ("current list +0x108", Probe::Field(0x108), is_0),
];
/// `RouletteMenu::DoClick`: state 4, id 7, a bet of 0 or less, then the minimum and maximum the translation compares.
const ROULETTE_WANTS: &[Want] = &[
    ("state +0x28", Probe::Field(0x28), is_4),
    ("id (word 1)", Probe::Arg(1), is_7),
    ("bet +0x3fe8", Probe::Field(0x3fe8), not_above_0),
    ("minimum +0x3ffc", Probe::Field(0x3ffc), above_0),
    ("maximum +0x4000", Probe::Field(0x4000), above_0),
];

/// The world a self-check builds by hand: the call's words and the fields of its first object set.
fn hand_built(
    addr: u32,
    native: AbiFn,
    args: &'static [u32],
    set: &'static [(u32, u32)],
) -> String {
    let source = source_of(&INDEX.native, addr);
    let translation = source_of(&INDEX.translation, addr);
    let ctx = ctx_of(addr, &source, &translation, true);
    let run = in_thread(timeout(), move || {
        let mut w = World {
            seed: 0,
            args: args.to_vec(),
            ..World::default()
        };
        for &(off, v) in set {
            w.mem.insert(object(0) + off, (4, u64::from(v)));
        }
        if let Err(why) = run_world(&ctx, &mut w) {
            return format!("the translation does not end: {}", one_line(&why, 300));
        }
        let worlds = Rc::new(vec![w]);
        let report = compare_worlds((addr, native), Rc::new(ctx), Rc::clone(&worlds));
        match judge(&report, &worlds) {
            Outcome::Equal(d) => format!("equal: {d}"),
            Outcome::Differs(d) => format!("differs: {d}"),
            Outcome::Unusable(d) => format!("unusable: {d}"),
        }
    });
    run.unwrap_or_else(|why| format!("stopped: {why}"))
}

/// The tool finds the two native slips main 5848a1e1 is known to have: `BarterMenu::DoEnter` (`0072e370`, issue #27)
/// hands `007242f0` the menu where the executable hands it the vendor's list, and `RouletteMenu::DoClick` (`007bc870`)
/// compares a lowered bet of -1 with the minimum unsigned where the executable compares it signed. For each it also says
/// what a world built by hand shows, which tells a search that misses from a comparison that can't see it.
#[test]
#[ignore = "a private tool: cargo test -p engine --test typed_fuzz -- --ignored self_check"]
fn self_check() {
    silence_panics();
    let budget = Budget {
        time: Duration::from_secs(env_number("FUZZ_SECONDS", 60) as u64),
        ..Budget::from_env()
    };
    type Check = (u32, &'static [Want], &'static [u32], &'static [(u32, u32)]);
    let checks: [Check; 2] = [
        (
            0x0072_e370,
            BARTER_WANTS,
            &[ARENA, 0x17, SECOND_OBJECT],
            &[(0x108, 0)],
        ),
        (
            0x007b_c870,
            ROULETTE_WANTS,
            &[ARENA, 7, 0],
            &[
                (0x28, 4),
                (0x3fe4, 0),
                (0x3fe8, 0),
                (0x3fec, 0),
                (0x3ff0, 1000),
                (0x3ffc, 10),
                (0x4000, 100),
            ],
        ),
    ];
    let mut missed = Vec::new();
    for (addr, wants, args, set) in checks {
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
        let line = fuzz_one(addr, native, family, budget, wants);
        let text = line_text(addr, &line);
        eprintln!("{text}");
        eprintln!("{addr:08x} search: {}", line.best);
        eprintln!(
            "{addr:08x} hand-built world: {}",
            hand_built(addr, native, args, set)
        );
        if !matches!(line.outcome, Outcome::Differs(_)) {
            missed.push(text);
        }
    }
    assert!(missed.is_empty(), "not flagged:\n{}", missed.join("\n"));
}
