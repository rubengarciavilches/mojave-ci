#!/usr/bin/env python3
"""Run the original program's own functions on made-up inputs and compare them with the translation.

Usage: research/exe-worlds/run.py [options] OUT WORLDS...

WORLDS are files that the exe-worlds program beside this script wrote (plain or .gz): for each
function a few made-up states of memory ("worlds"), and what the translation did in each. This
script runs the function of the original program in an emulator (Unicorn) in the same worlds and
compares the calls it makes, the memory it leaves and what it answers. README.md says what a run
shows and what it doesn't.

OUT gets a line per function, tab-separated: address, verdict, worlds alike/worlds judged, how many
worlds came out how, and the first difference with the world it is from. The verdicts:

  equal    every world that could be judged came out alike
  differs  at least one did not: something to read, most often no bug (README.md)
  order    the same functions were called, in another order or another number of times
  uninit   the original read memory that nobody had set, so that no world says anything
  stop     the original did not finish in any world

Needs your own copy of the game: an unpacked FalloutNV.exe 1.4.0.525, named by --exe or
NV_ORACLE_EXE. Keep OUT outside the repository.
"""

import argparse
import collections
import functools
import gzip
import itertools
import multiprocessing
import os
import re
import struct
import sys
import threading
import time

import numpy as np
from capstone import CS_ARCH_X86, CS_MODE_32, Cs
from unicorn import (
    UC_ARCH_X86,
    UC_HOOK_CODE,
    UC_HOOK_MEM_FETCH_UNMAPPED,
    UC_HOOK_MEM_READ,
    UC_HOOK_MEM_READ_UNMAPPED,
    UC_HOOK_MEM_WRITE,
    UC_HOOK_MEM_WRITE_UNMAPPED,
    UC_MODE_32,
    Uc,
    UcError,
)
from unicorn import x86_const as x86

HERE = os.path.dirname(os.path.realpath(__file__))
CRATES = os.path.join(HERE, "..", "..", "crates")

ONES = 0xFFFFFFFF
PAGE = 0x1000
IMAGE = 0x400000
CODE = range(0x401000, 0xFDF000)

# The worlds' own places: as in src/world.rs.
ARENA, OBJECT_SPAN, OBJECTS = 0x06000000, 0x8000, 16
TABLES = 0x06100000
FUNCTIONS = range(0x06200000, 0x06210000)
ANSWERS = range(0x06300000, 0x06400000)
LOOPS = 32
CALLS = 4000

# Pages the engine makes when it starts (`Engine::new`): the translation finds zeros there and these
# words, unless the world sets a word of the page, which fills it like any other. 012705bc is the C
# runtime's heap: without one the original's malloc ends the program, while the engine has its own.
ENGINE_PAGES = {
    0x011C2000: {0x011C2B60: 0x2694},
    0x0126F000: {},
    0x01270000: {0x012705BC: 1},
}

# The emulator's own places, where no world has anything.
TLS = range(0x6C000000, 0x6C002000)
GDT = 0x6D000000
FS = range(0x6E000000, 0x6E001000)
STOP = 0x6F000000
STACK = range(0x70000000, 0x70200000)
STACK_TOP = STACK.start + 0x180000
HEAP = STACK.start + 0x190000
HEAP_END = STACK.start + 0x1F0000
# Code at STOP: where a run ends (st0 kept), a return with a float answer, a return that takes st0.
END = STOP + 6
RETURN_FLOAT, RETURN_TAKING_ST0 = STOP + 0x100, STOP + 0x200
FLOAT_ANSWER, RETURN_TO, ST0, TAKEN = STOP + 0x800, STOP + 0x804, STOP + 0x810, STOP + 0x818

# The translation's stack and heap (`Engine::with_stack`, its allocations).
THEIR_HEAP = range(0x20000000, 0x20200000)

# Windows calls the translation makes without recording them, with the words each takes: HeapAlloc,
# HeapFree, GetModuleHandleW, LeaveCriticalSection, EnterCriticalSection.
HEAP_ALLOC = 0xFDF1A0
QUIET = {HEAP_ALLOC: 3, 0xFDF1A4: 3, 0xFDF198: 1, 0xFDF100: 1, 0xFDF05C: 1}
TLS_INDEX = 0x126FD98
# __ftol, which takes st0, and others that take or answer in st0: the words of a call say nothing.
FTOL = 0xEC62C0
IN_ST0 = {FTOL, 0xEC9F70, 0xEC6040, 0xECA1D0, 0x457990}
# Makes room for a large stack frame, before the function reads ecx.
STACK_PROBE = 0xEC8660

MAX_PAGES = 400
MAX_INSTRUCTIONS = 400_000
FUNCTION_SECONDS = 25
CONVENTION_SECONDS = 15

ALIKE = ("equal", "weak")
UNJUDGED = ("stop", "uninit", "late")

REGISTERS = {
    "eax": x86.UC_X86_REG_EAX,
    "ecx": x86.UC_X86_REG_ECX,
    "edx": x86.UC_X86_REG_EDX,
    "ebx": x86.UC_X86_REG_EBX,
    "esi": x86.UC_X86_REG_ESI,
    "edi": x86.UC_X86_REG_EDI,
}
WHOLE_REGISTER = {
    part: whole
    for whole, parts in {
        "eax": "eax ax al ah",
        "ecx": "ecx cx cl ch",
        "edx": "edx dx dl dh",
        "ebx": "ebx bx bl bh",
        "esi": "esi si",
        "edi": "edi di",
    }.items()
    for part in parts.split()
}


# ---- The original program ------------------------------------------------------------------------


class Program:
    """The unpacked executable's code and constants."""

    VERSION = (1, 4, 0, 525)
    ENTRY = 0x00ECC4DB

    def __init__(self, path):
        with open(path, "rb") as file:
            data = file.read()
        at = data.find(b"\xbd\x04\xef\xfe")  # VS_FIXEDFILEINFO
        if data[:2] != b"MZ" or at < 0:
            sys.exit(f"{path} is not FalloutNV.exe")
        high, low = struct.unpack_from("<II", data, at + 8)
        version = (high >> 16, high & 0xFFFF, low >> 16, low & 0xFFFF)
        if version != self.VERSION:
            sys.exit(f"{path} is version {'.'.join(map(str, version))}, not 1.4.0.525")
        pe = struct.unpack_from("<I", data, 0x3C)[0]
        if IMAGE + struct.unpack_from("<I", data, pe + 24 + 16)[0] != self.ENTRY:
            sys.exit(f"{path} does not start at the program's own entry: it must be unpacked")
        table = pe + 24 + struct.unpack_from("<H", data, pe + 20)[0]
        sections = {}
        for at in range(table, table + 40 * struct.unpack_from("<H", data, pe + 6)[0], 40):
            address, size, offset = struct.unpack_from("<III", data, at + 12)
            sections[IMAGE + address] = data[offset : offset + size]
        self.text = sections[CODE.start]
        self.constants_at, self.constants = CODE.stop, sections[CODE.stop]
        imports, size = struct.unpack_from("<II", data, pe + 24 + 96 + 12 * 8)
        self.imports = range(IMAGE + imports, IMAGE + imports + size)

    def code(self, at, size=16):
        return self.text[at - CODE.start :][:size]

    def constants_page(self, page):
        """The bytes of a page of constants, None for another page."""
        off = page - self.constants_at
        if 0 <= off < len(self.constants):
            return self.constants[off : off + PAGE].ljust(PAGE, b"\0")
        return None


PROGRAM = None
# The functions that answer a float, by the signatures in the engine's sources.
ANSWERS_FLOAT = set()

LITE = Cs(CS_ARCH_X86, CS_MODE_32)
DETAIL = Cs(CS_ARCH_X86, CS_MODE_32)
DETAIL.detail = True


def instruction(at):
    """The size, name and operands of the instruction at `at`, None where there is none."""
    found = next(LITE.disasm_lite(PROGRAM.code(at), at, 1), None)
    return found and found[1:]


@functools.lru_cache(None)
def bytes_removed(function):
    """The bytes of arguments the function removes (its first `ret` in a walk over its branches)."""
    seen, todo = set(), [function]
    while todo and len(seen) < 6000:
        at = todo.pop()
        while at not in seen and at in CODE:
            seen.add(at)
            found = instruction(at)
            if not found:
                break
            size, name, operands = found
            if name.startswith("ret"):
                return int(operands, 16) if operands else 0
            if name == "int3":
                break
            if name[0] == "j" and operands.startswith("0x"):
                if name == "jmp":
                    at = int(operands, 16)
                    continue
                todo.append(int(operands, 16))
            elif name == "jmp":
                break
            at += size
    return None


@functools.lru_cache(None)
def takes_ecx(function):
    """Whether the function reads ecx before it sets it: it takes `this`."""
    listing = LITE.disasm_lite(PROGRAM.code(function, 160), function)
    for _, _, name, operands in itertools.islice(listing, 40):
        if name == "call" and operands == hex(STACK_PROBE):
            continue
        if name == "call" or name.startswith("ret") or name[0] == "j":
            return False
        if name == "push" and operands == "ecx":
            continue  # room for a local
        parts = operands.split(", ")
        if len(parts) > 1 and re.search(r"\bc[xl]\b|\becx\b", operands):
            target = parts[0]
            sets = name in ("mov", "movzx", "movsx", "lea", "xor") and target in ("ecx", "cx", "cl")
            return not (sets and (name == "xor" or "ecx" not in operands[len(target) :]))
    return False


def registers_taken(function):
    """The registers the function reads before it sets them, in a straight line from its entry and
    into its calls; then those it only pushes, which may be words it passes on."""
    return _registers_taken(function, 0)


@functools.lru_cache(None)
def _registers_taken(function, depth):
    taken, pushed, done, at = [], [], set(), function
    for _ in range(120):
        found = next(DETAIL.disasm(PROGRAM.code(at), at, 1), None)
        if not found or found.mnemonic.startswith("ret") or found.mnemonic == "int3":
            break
        at += found.size
        name, operands = found.mnemonic, found.op_str
        if name == "jmp":
            if not operands.startswith("0x"):
                break
            at = int(operands, 16)
            continue
        if name == "push" and operands in REGISTERS:  # saved, room for a local, or passed on
            if operands not in done and operands in ("eax", "ecx", "edx"):
                pushed.append(operands)
            continue
        read, wrote = (
            {WHOLE_REGISTER[found.reg_name(r)] for r in some if found.reg_name(r) in WHOLE_REGISTER}
            for some in found.regs_access()
        )
        parts = operands.split(", ")
        cleared = len(parts) == 2 and (
            parts[0] == parts[1] or name == "or" and parts[1] in ("0xffffffff", "-1")
        )
        if cleared or name == "pop":
            read = set()
        if name == "call":
            read, wrote = set(), {"eax", "ecx", "edx"}
            if operands.startswith("0x") and depth < 4 and int(operands, 16) in CODE:
                read = set(_registers_taken(int(operands, 16), depth + 1))
        for register in ("ecx", "edx", "eax", "esi", "edi", "ebx"):
            if register in read and register not in done and register not in taken:
                taken.append(register)
        done |= wrote
    if depth == 0:
        taken += [r for r in dict.fromkeys(pushed) if r not in taken]
    return taken


def conventions(function, words):
    """How the function may take its words: which register has which; the others are on the stack."""
    registers = registers_taken(function)[: min(words, 4)]
    for count in range(len(registers), 0, -1):
        for order in itertools.islice(itertools.permutations(range(words), count), 130):
            yield dict(zip(registers[:count], order))


FLOAT_TWO = "fcompp faddp fmulp fsubp fsubrp fdivp fdivrp fucompp fxch".split()


@functools.lru_cache(None)
def caller_takes_float(at, back, floaty):
    """Whether the caller takes st0 from the call to `at` that returns to `back`: an x87 instruction
    uses st0 before any load, or the function ends and answers a float itself (`floaty`)."""
    takes, depth, pc = None, 0, back
    for _ in range(40):
        found = instruction(pc)
        if not found:
            break
        size, name, operands = found
        pc += size
        if name.startswith("ret"):
            takes = floaty and depth == 0
            break
        if name == "jmp" and operands.startswith("0x"):
            pc = int(operands, 16)
            continue
        if name == "call" and operands == hex(FTOL):
            takes = depth < 1
            break
        if name in ("call", "int3") or name[0] == "j":
            break
        if name[0] != "f" or name in ("fnstcw", "fldcw", "fnstsw", "fwait"):
            continue
        if name.startswith(("fld", "fild")):
            depth += 1
            continue
        if depth < (2 if name in FLOAT_TWO else 1):
            takes = True
            break
        if name in ("fcompp", "fucompp"):
            depth -= 2
        elif name in ("fstp", "fistp", "fcomp", "fucomp"):
            depth -= 1
        elif name.endswith("p") and name[:4] in ("fadd", "fmul", "fsub", "fdiv"):
            depth -= 1
    if not takes and at in CODE:
        return at in ANSWERS_FLOAT
    return bool(takes)


def functions_that_answer_floats():
    marked = re.compile(
        r"// (?:Typed|Translated) from (?:0x)?([0-9a-f]{8})\b[^{]*?\bfn \w+[^{]*?\{"
    )
    found = set()
    for folder, _, names in os.walk(CRATES):
        for name in names:
            if name.endswith(".rs"):
                with open(os.path.join(folder, name), encoding="utf-8") as file:
                    for match in marked.finditer(file.read()):
                        if re.search(r"->\s*f(32|64)\s*(where[^{]*)?\{$", match.group(0)):
                            found.add(int(match.group(1), 16))
    return found


# ---- The worlds ----------------------------------------------------------------------------------
# What a word of memory holds that no one set: the same as in src/world.rs.


def mix(seed, at):
    h = (seed * 0x9E3779B9 & ONES) ^ (at * 0x85EBCA6B & ONES)
    h = (h ^ h >> 15) * 0x2C1B3C6D & ONES
    h = (h ^ h >> 12) * 0x297A2D39 & ONES
    return h ^ h >> 15


def float_bits(h):
    return int((np.float32((h >> 8 & 0xFFF) - 1900) / np.float32(7.3)).view(np.uint32))


def word(seed, at):
    h = mix(seed, at)
    rest, kind = h & 0x0FFFFFFF, h >> 28
    if kind < 6:
        return 0
    if kind < 9:
        return ARENA + rest % OBJECTS * OBJECT_SPAN
    if kind == 9:
        return 1
    if kind < 12:
        return 2 + rest % 14
    if kind == 12:
        return float_bits(rest)
    if kind == 13:
        return ONES
    if kind == 14:
        return rest % 0x100
    return mix(rest, seed)


@functools.lru_cache(1024)
def made_up_page(seed, page):
    """The words of a page: `word` for 1024 addresses at a time, the objects' tables apart."""
    if page in range(TABLES, TABLES + OBJECTS * PAGE):
        first = FUNCTIONS.start + page - TABLES
        return struct.pack("<1024I", *range(first, first + PAGE, 4))
    u = np.uint32

    def mixed(first, second):
        h = first * u(0x9E3779B9) ^ second * u(0x85EBCA6B)
        h = (h ^ h >> u(15)) * u(0x2C1B3C6D)
        h = (h ^ h >> u(12)) * u(0x297A2D39)
        return h ^ h >> u(15)

    with np.errstate(over="ignore"):
        h = mixed(np.full(1024, seed, u), np.arange(page, page + PAGE, 4, dtype=u))
        rest, kind = h & u(0x0FFFFFFF), h >> u(28)
        floats = ((rest >> u(8) & u(0xFFF)).astype(np.float32) - np.float32(1900)) / np.float32(7.3)
        words = np.select(
            [kind < 6, kind < 9, kind == 9, kind < 12, kind == 12, kind == 13, kind == 14],
            [
                np.zeros(1024, u),
                u(ARENA) + rest % u(OBJECTS) * u(OBJECT_SPAN),
                np.ones(1024, u),
                u(2) + rest % u(14),
                floats.view(u),
                np.full(1024, ONES, u),
                rest % u(0x100),
            ],
            mixed(rest, np.full(1024, seed, u)),
        ).astype(u)
    if page in range(ARENA, ARENA + OBJECTS * OBJECT_SPAN, OBJECT_SPAN):
        words[0] = TABLES + (page - ARENA) // OBJECT_SPAN * PAGE
    return words.tobytes()


class World:
    """A line of a worlds file: a made-up state, and what the translation did in it."""

    def __init__(self, fields):
        def words(text):
            return [int(x, 16) for x in text.split(",")] if text else []

        self.function = int(fields[0], 16)
        native, translation = fields[1].split("|")
        self.returns = translation or native
        self.seed = int(fields[2], 16)
        self.args = words(fields[3])
        self.callees = words(fields[4])
        self.words = {}
        for item in filter(None, fields[5].split(",")):
            at, size, value = item.split(":")
            self.words[int(at, 16)] = (int(size), int(value, 16))
        self.eax = int(fields[6], 16)
        self.st0 = struct.unpack("<d", struct.pack("<Q", int(fields[8], 16)))[0]
        self.stack = int(fields[9], 16)
        self.calls = []
        for item in filter(None, fields[10].split(";")):
            at, taken = item[:-1].split("(")
            self.calls.append((int(at, 16), words(taken)))
        self.stores = {}
        for item in filter(None, fields[11].split(",")):
            at, value = item.split("=")
            self.stores[int(at, 16)] = int(value, 16)

    def is_local(self, at):
        """Whether `at` is on the translation's stack or heap, which lie elsewhere here."""
        return at in range(self.stack - 0x100000, self.stack + 0x1000) or at in THEIR_HEAP

    def describe(self):
        words = " ".join(f"{at:x}:{n}={v:x}" for at, (n, v) in self.words.items())
        return f"seed {self.seed:x} args {','.join(f'{a:x}' for a in self.args)} set {words}"


def read_worlds(path):
    with (gzip.open if path.endswith(".gz") else open)(path, "rt") as file:
        for line in file:
            fields = line.rstrip("\n").split("\t")
            if len(fields) == 12:  # a run that was ended may leave half a line
                yield World(fields)


# ---- The emulator --------------------------------------------------------------------------------

Call = collections.namedtuple("Call", "at ecx edx stack removed back registers")


class Emulator:
    """The original's code with made-up memory around it, a page at a time as a run asks."""

    def __init__(self):
        self.uc = uc = Uc(UC_ARCH_X86, UC_MODE_32)
        uc.ctl_set_tcg_buffer_size(32 << 20)  # 1 GB by default
        uc.mem_map(CODE.start, len(CODE))
        uc.mem_write(CODE.start, PROGRAM.text[: len(CODE)])
        for area in (STACK, FS, TLS, FUNCTIONS):
            uc.mem_map(area.start, len(area))
        uc.mem_map(STOP, PAGE)
        uc.mem_map(GDT, PAGE)

        def absolute(opcode, at):
            return opcode + struct.pack("<I", at)

        fld, fstp, jump = b"\xd9\x05", b"\xdd\x1d", absolute(b"\xff\x25", RETURN_TO)
        uc.mem_write(STOP, absolute(fstp, ST0))
        uc.mem_write(RETURN_FLOAT, absolute(fld, FLOAT_ANSWER) + jump)
        uc.mem_write(RETURN_TAKING_ST0, absolute(fstp, TAKEN) + jump)

        def segment(base, limit, access, flags):
            low = limit & 0xFFFF | (base & 0xFFFFFF) << 16 | access << 40
            high = (limit >> 16 & 15) << 48 | flags << 52 | base >> 24 << 56
            return struct.pack("<Q", low | high)

        # Flat code and data segments, and fs with a page of its own.
        uc.mem_write(
            GDT,
            bytes(8)
            + segment(0, 0xFFFFF, 0x9B, 0xC)
            + segment(0, 0xFFFFF, 0x93, 0xC)
            + segment(FS.start, 0xFFF, 0x93, 4),
        )
        uc.reg_write(x86.UC_X86_REG_GDTR, (0, GDT, 0x1F, 0))
        uc.reg_write(x86.UC_X86_REG_CS, 8)
        self._set_segments()
        uc.reg_write(x86.UC_X86_REG_CR4, uc.reg_read(x86.UC_X86_REG_CR4) | 0x600)  # SSE

        def hook(kind, call, first=1, last=0):
            uc.hook_add(kind, call, begin=first, end=last)

        hook(UC_HOOK_MEM_READ_UNMAPPED | UC_HOOK_MEM_WRITE_UNMAPPED, self._on_unmapped)
        hook(UC_HOOK_MEM_FETCH_UNMAPPED, self._on_unmapped_fetch)
        hook(UC_HOOK_MEM_WRITE, self._on_write)
        hook(UC_HOOK_MEM_READ, self._on_read_functions, FUNCTIONS.start, FUNCTIONS.stop - 1)
        hook(UC_HOOK_MEM_READ, self._on_read_code, CODE.start, CODE.stop)
        hook(UC_HOOK_CODE, self._on_callee, FUNCTIONS.start, FUNCTIONS.stop - 1)
        for first, last in (
            (0, CODE.start - 1),
            (CODE.stop, FUNCTIONS.start - 1),
            (FUNCTIONS.stop, STOP - 1),
            (STOP + PAGE, ONES),
        ):
            hook(UC_HOOK_CODE, self._on_astray, first, last)
        for at in QUIET:
            hook(UC_HOOK_CODE, self._on_quiet, at, at)

        # How the next runs go. `convention`: which register takes which word, None for the
        # compiler's usual ones. `fill`: the byte that memory of the stack no one set holds.
        # `answers_pointer`: a callee given a place on the stack answers it, as a constructor does.
        # `real_constants`: the program's own constants, not made-up ones. `cdecl`: a made-up callee
        # whose words are all on the stack leaves them there. `called`: the callees the translation
        # calls in some world of the function.
        self.convention = None
        self.fill = 0
        self.answers_pointer = self.real_constants = self.cdecl = False
        self.called = set()

        # What the last run did.
        self.pages = {}  # as they were when the run first touched them
        self.stored = set()
        self.calls = []
        self.why = ""
        self.stray = False  # it used a word in a way that only made-up memory allows
        self._damaged = set()
        self._callee_hooks = []
        self._hooked = None

    def _set_segments(self):
        for register in (x86.UC_X86_REG_DS, x86.UC_X86_REG_ES, x86.UC_X86_REG_SS):
            self.uc.reg_write(register, 16)
        self.uc.reg_write(x86.UC_X86_REG_FS, 24)

    def _stop(self, why):
        self.why = why
        self.uc.emu_stop()

    def _on_astray(self, uc, at, size, _):
        """Code that is not the game's: a wrong return went into data."""
        if at not in self.callees and at not in QUIET:
            self._stop("astray")

    def _on_quiet(self, uc, at, size, _):
        if at in self.callees:
            return
        esp = uc.reg_read(x86.UC_X86_REG_ESP)
        answer = 1
        if at == HEAP_ALLOC:
            answer = self.heap
            asked = struct.unpack("<I", uc.mem_read(esp + 12, 4))[0]
            self.heap += max(asked, 1) + 15 & ~15
            if self.heap > HEAP_END:
                self._stop("heap")
                return
        back = struct.unpack("<I", uc.mem_read(esp, 4))[0]
        uc.reg_write(x86.UC_X86_REG_EAX, answer)
        uc.reg_write(x86.UC_X86_REG_ESP, esp + 4 + 4 * QUIET[at])
        uc.reg_write(x86.UC_X86_REG_EIP, back)

    def _on_unmapped_fetch(self, uc, kind, at, size, value, _):
        """A call to a made-up address that the translation calls too: `_on_callee` answers there."""
        return at in self.callees and self._on_unmapped(uc, kind, at, 1, value, _)

    def _on_unmapped(self, uc, kind, at, size, value, _):
        mapped = False
        for page in {at & ~0xFFF, at + size - 1 & ~0xFFF}:
            if page in self.pages:
                continue
            if len(self.pages) >= MAX_PAGES:
                self.why = "pages"
                return False
            try:
                uc.mem_map(page, PAGE)
            except UcError:
                self.why = f"map {at:x}"
                return False
            self.pages[page] = self.page(page)
            uc.mem_write(page, self.pages[page])
            mapped = True
        return mapped

    def page(self, page):
        """What a page of the world holds before the run."""
        real = PROGRAM.constants_page(page) if self.real_constants else None
        if page in ENGINE_PAGES and not any(at & ~0xFFF == page for at in self.world.words):
            held = bytearray(PAGE)
            for at, value in ENGINE_PAGES[page].items():
                held[at - page : at - page + 4] = struct.pack("<I", value)
        else:
            held = bytearray(real or made_up_page(self.world.seed, page))
        imports = PROGRAM.imports  # each is its own address, as the translation calls it
        for at in range(max(page, imports.start), min(page + PAGE, imports.stop), 4):
            held[at - page : at - page + 4] = struct.pack("<I", at)
        if page == TLS_INDEX & ~0xFFF:
            held[TLS_INDEX - page : TLS_INDEX - page + 4] = bytes(4)
        for at, (size, value) in self.words.items():
            for k in range(size):
                if page <= at + k < page + PAGE:
                    held[at + k - page] = value >> 8 * k & 0xFF
        return bytes(held)

    def _on_write(self, uc, kind, at, size, value, _):
        if at in STACK or at in FS or at in TLS or STOP <= at < STOP + 0x100000:
            return
        self.stored.update(range(at, at + size))
        if CODE.start - PAGE < at < CODE.stop or at in FUNCTIONS:  # undone before the next run
            self._damaged |= {at & ~0xFFF, at + size - 1 & ~0xFFF}
            self.stray = True

    def _on_read_functions(self, uc, kind, at, size, value, _):
        self.stray = True  # the made-up functions hold no words here

    def _on_read_code(self, uc, kind, at, size, value, _):
        """A stray pointer into the code, where the worlds hold made-up words. A jump table is no
        stray one: its instruction names it."""
        found = instruction(uc.reg_read(x86.UC_X86_REG_EIP))
        named = re.findall(r"0x[0-9a-f]+", found[2]) if found else []
        if not any(int(x, 16) in CODE for x in named):
            self.stray = True

    def _on_callee(self, uc, at, size, _):
        """A made-up callee: notes its words, answers, and returns as the real one would."""
        esp = uc.reg_read(x86.UC_X86_REG_ESP)
        registers = {name: uc.reg_read(r) for name, r in REGISTERS.items()}
        ecx = registers["ecx"]
        back, *stack = struct.unpack("<17I", uc.mem_read(esp, 68))
        self.ran[at] += 1
        ran = self.ran[at]
        uc.mem_write(esp - 0x400, bytes([self.fill]) * 0x400)  # nothing to read is left there

        removed = bytes_removed(at) if at in CODE else None
        if removed is None:  # an import or a made-up virtual function: from the translation's calls
            theirs = self.expected.get(at, ())
            words = theirs[min(ran, len(theirs)) - 1] if theirs else []
            if at in PROGRAM.imports:
                removed = 4 * len(words)
            elif words and words[0] != ecx and words[0] == stack[0]:
                removed = 0 if self.cdecl else 4 * len(words)
            else:
                removed = 4 * max(len(words) - 1, 0)
            if PROGRAM.code(back, 2) in (b"\x83\xc4", b"\x81\xc4"):  # add esp: the caller does
                removed = 0
        self.calls.append(Call(at, ecx, registers["edx"], stack, removed, back, registers))
        if ran > CALLS:
            self._stop("calls")
            return

        if ran > LOOPS:  # a loop up to an answer of 0, or of 1, ends in the end
            answer = 0 if ran % (4 * LOOPS) < 2 * LOOPS else 1
        else:
            answer = self.answers.get((at, ran), self._made_up_answer(at, ran))
        if self.answers_pointer:
            places = [x for x in (ecx, stack[0]) if x in STACK and x > esp]
            answer = places[0] if places else answer
        uc.reg_write(x86.UC_X86_REG_EAX, answer)
        uc.reg_write(x86.UC_X86_REG_EDX, answer ^ ONES)
        uc.mem_write(RETURN_TO, struct.pack("<I", back))
        if at == FTOL:
            back = RETURN_TAKING_ST0
        elif caller_takes_float(at, back, self.floaty):
            uc.mem_write(FLOAT_ANSWER, struct.pack("<I", float_bits(answer)))
            back = RETURN_FLOAT
        uc.reg_write(x86.UC_X86_REG_ESP, esp + 4 + removed)
        uc.reg_write(x86.UC_X86_REG_EIP, back)

    def _made_up_answer(self, at, ran):
        return word(self.world.seed ^ 0x5BD1, at + ran * 0x110003 & ONES)

    def _set_words(self, world):
        """The words the world sets: in memory, or in the made-up callees' answers."""
        self.words, self.answers = {}, {}
        for at, (size, value) in world.words.items():
            if at not in ANSWERS:
                self.words[at] = (size, value)
                continue
            callee, ran = divmod((at - ANSWERS.start) // 4, LOOPS)
            if callee < len(world.callees):
                key = (world.callees[callee], ran + 1)
                held = bytearray(
                    struct.pack("<I", self.answers.get(key, self._made_up_answer(*key)))
                )
                held[at & 3 : (at & 3) + size] = value.to_bytes(8, "little")[:size]
                self.answers[key] = struct.unpack("<I", held[:4])[0]

    def _hook_callees(self, world):
        """A callee the translation never calls runs as itself: it was folded into its caller."""
        called = {at for at, _ in world.calls} | self.called
        hooked = [at for at in world.callees if at in called and at not in FUNCTIONS]
        if hooked != self._hooked:
            for hook in self._callee_hooks:
                self.uc.hook_del(hook)
            self._hooked = hooked
            self._callee_hooks = [
                self.uc.hook_add(UC_HOOK_CODE, self._on_callee, begin=at, end=at) for at in hooked
            ]

    def run(self, world):
        """Runs the world's function in it; answers why it did not finish, "" when it did."""
        uc = self.uc
        for page in self.pages:
            uc.mem_unmap(page, PAGE)
        for page in self._damaged - set(self.pages):
            uc.mem_write(page, PROGRAM.code(page, PAGE) if page < CODE.stop else bytes(PAGE))
        self._damaged, self.pages, self.stored, self.calls = set(), {}, set(), []
        self.ran, self.why, self.stray = collections.Counter(), "", False
        self.heap = HEAP
        self.world, self.callees = world, set(world.callees)
        self.floaty = world.returns.startswith(("f32", "f64"))
        self.expected = collections.defaultdict(list)
        for at, words in world.calls:
            self.expected[at].append(words)
        self._set_words(world)
        self._hook_callees(world)

        uc.mem_write(STACK_TOP - 0x10000, bytes([self.fill]) * 0x12000)
        block = struct.pack("<I", ONES) + bytes(40) + struct.pack("<I", TLS.start) + bytes(12)
        uc.mem_write(FS.start, block)
        uc.mem_write(TLS.start, struct.pack("<I", TLS.start + PAGE) + bytes(0x1FFC))

        args = world.args
        registers = dict.fromkeys(REGISTERS, 0)
        if self.convention is not None:
            registers |= {name: args[k] for name, k in self.convention.items()}
            pushed = [a for k, a in enumerate(args) if k not in self.convention.values()]
        else:
            removed = bytes_removed(world.function)
            method = removed and removed == 4 * (len(args) - 1)
            pushed = args
            if args and (takes_ecx(world.function) or method):
                registers["ecx"], pushed = args[0], args[1:]
        for name, value in registers.items():
            uc.reg_write(REGISTERS[name], value)
        uc.mem_write(STACK_TOP, struct.pack(f"<{len(pushed) + 1}I", STOP, *pushed))
        uc.reg_write(x86.UC_X86_REG_ESP, STACK_TOP)
        uc.reg_write(x86.UC_X86_REG_EBP, 0)
        self._set_segments()
        uc.reg_write(x86.UC_X86_REG_EFLAGS, 0x202)
        uc.reg_write(x86.UC_X86_REG_FPCW, 0x27F)
        uc.reg_write(x86.UC_X86_REG_FPSW, 0)
        uc.reg_write(x86.UC_X86_REG_FPTAG, 0xFFFF)
        uc.reg_write(x86.UC_X86_REG_MXCSR, 0x1F80)
        try:
            uc.emu_start(world.function, END, count=MAX_INSTRUCTIONS)
        except UcError as error:
            return f"fault {error} at {uc.reg_read(x86.UC_X86_REG_EIP):x} {self.why}"
        at = uc.reg_read(x86.UC_X86_REG_EIP)
        return "" if at == END else f"no end at {at:x} {self.why}"


# ---- The comparison ------------------------------------------------------------------------------


def near(a, b):
    """Two words that are floats a few steps apart."""
    return not (a ^ b) >> 31 and 0x00800000 < a & 0x7FFFFFFF < 0x7F800000 and abs(a - b) <= 4


def is_nan(a):
    return a & 0x7FFFFFFF > 0x7F7FFFFF


def same(exe, ours, world, weak):
    """Whether the original's word is the translation's. Where only a part of it can be meant, a
    note of that goes to `weak`."""
    if exe == ours or exe in STACK and world.is_local(ours):
        return True
    if near(exe, ours):
        note = "ulp"
    elif is_nan(exe) and is_nan(ours) and ours != ONES:
        note = "nan"
    elif ours == 1 and exe & 0xFF:
        note = "flag"
    elif exe & 0xFF == ours & 0xFF and (ours < 0x100 or ours >= 0xFFFFFF80):
        note = "byte"
    elif exe & 0xFFFF == ours & 0xFFFF and (ours < 0x10000 or ours >= 0xFFFF8000):
        note = "half"
    else:
        return False
    weak.add(note)
    return True


def by_registers(call, words, world, weak):
    """Whether the words are, in any order, registers the callee reads and, in order, the stack's."""
    if call.at not in CODE or not registers_taken(call.at):
        return False
    left, k = list(call.registers.values()), 0
    for ours in words:
        if k < len(call.stack) and same(call.stack[k], ours, world, weak):
            k += 1
            continue
        hit = next((x for x in left if same(x, ours, world, weak)), None)
        if hit is None:
            return False
        left.remove(hit)
    return True


def compare_calls(emulator, world, weak):
    """The first call that differs, as (kind, text), or None."""
    hexes = lambda words: ",".join(f"{x:x}" for x in words)
    for k, call in enumerate(emulator.calls):
        if k >= len(world.calls):
            return "extra-call", f"exe also calls {call.at:x} from {call.back:x}"
        at, words = world.calls[k]
        if at != call.at:
            text = f"call {k}: exe {call.at:x} from {call.back:x}, ours {at:x}"
            return "call-order", text
        if at in IN_ST0 or not words:
            continue
        n = len(words)
        method, plain = [call.ecx, *call.stack[: n - 1]], call.stack[:n]
        shapes = [method, plain]
        if n > 1:
            shapes.append([call.ecx, call.edx, *call.stack[: n - 2]])
        fits = any(all(same(x, y, world, weak) for x, y in zip(s, words)) for s in shapes)
        if not fits and not by_registers(call, words, world, weak):
            taken = method if call.removed == 4 * (n - 1) or at not in CODE else plain
            text = f"call {k} to {at:x} from {call.back:x}: exe {hexes(taken)} ours {hexes(words)}"
            return "call-words", text
    made = len(emulator.calls)
    if made < len(world.calls):
        text = f"exe stops after {made} calls, ours also calls {world.calls[made][0]:x}"
        return "missing-call", text
    return None


def compare_memory(emulator, world, weak):
    """The first word of memory that ends up different, or None."""
    ends = {}

    def start(at):
        page = emulator.pages.get(at & ~0xFFF)
        return page[at & 0xFFF] if page else end(at)

    def end(at):
        page = at & ~0xFFF
        if page not in ends:
            try:
                ends[page] = bytes(emulator.uc.mem_read(page, PAGE))
            except UcError:
                ends[page] = emulator.page(page)
        return ends[page][at & 0xFFF]

    stores = {
        at: value
        for at, value in world.stores.items()
        if not world.is_local(at) and at not in ANSWERS
    }
    touched = {at & ~3 for at in stores} | {at & ~3 for at in emulator.stored if at not in CODE}
    for at in sorted(touched):
        places = range(at, at + 4)
        exe = int.from_bytes(bytes(end(p) for p in places), "little")
        ours = int.from_bytes(bytes(stores.get(p, start(p)) for p in places), "little")
        if exe == ours or exe in STACK and world.is_local(ours):
            continue
        pairs = [(exe >> k & 0xFF, ours >> k & 0xFF) for k in (0, 8, 16, 24)]
        if near(exe, ours):
            weak.add("ulp")
        elif all(x == y or y == 1 and x for x, y in pairs):
            weak.add("flag")
        elif is_nan(exe) and is_nan(ours) and ONES not in (exe, ours):
            weak.add("nan")
        else:
            text = f"[{at:x}]: exe {exe:08x} ours {ours:08x}"
            if not any(p in emulator.stored for p in places):
                text += " (exe does not store)"
            if not any(p in stores for p in places):
                text += " (no store noted on our side: block writes are not)"
            return "memory", text
    return None


def compare_answer(emulator, world, weak):
    kind = world.returns
    if kind in ("", "()"):
        return None
    if kind.startswith(("f32", "f64")):
        exe, ours = struct.unpack("<d", emulator.uc.mem_read(ST0, 8))[0], world.st0
        if exe == ours or exe != exe and ours != ours:
            return None
        if abs(exe - ours) <= 1e-6 * max(abs(exe), abs(ours)):
            weak.add("ulp")
            return None
        return "return", f"exe {exe!r} ours {ours!r}"
    eax = emulator.uc.reg_read(x86.UC_X86_REG_EAX)
    if eax in STACK and world.is_local(world.eax):
        return None
    mask = {"bool": 0xFF, "u8": 0xFF, "i8": 0xFF, "u16": 0xFFFF, "i16": 0xFFFF}.get(kind, ONES)
    exe, ours = eax & mask, world.eax & mask
    alike = bool(exe) == bool(ours) if kind == "bool" else same(exe, ours, world, weak)
    return None if alike else ("return", f"exe {exe:x} ours {ours:x} ({kind})")


def compare(emulator, world):
    """How the run came out against the translation's: a kind, and the first difference."""
    weak = set()
    for part in (compare_calls, compare_memory, compare_answer):
        difference = part(emulator, world, weak)
        if difference:
            return difference
    return ("weak", ",".join(sorted(weak))) if weak else ("equal", "")


def outcome(emulator, world):
    why = emulator.run(world)
    return ("stop", why) if why else compare(emulator, world)


def judge(emulator, world):
    """`outcome`, once the differences that only the made-up inputs make are told apart."""
    emulator.cdecl = False
    kind, text = outcome(emulator, world)
    if kind == "stop":
        emulator.cdecl = True
        kind, text = outcome(emulator, world)
        if kind == "stop":
            return kind, text
    if kind not in ALIKE and not emulator.stray:
        # A made-up answer where the real callee answers the pointer it got, or a made-up constant.
        for pointer, constants in ((True, False), (False, True), (True, True)):
            emulator.answers_pointer, emulator.real_constants = pointer, constants
            again, _ = outcome(emulator, world)
            emulator.answers_pointer = emulator.real_constants = False
            if again in ALIKE:
                return "weak", "pointer or constant"
        emulator.run(world)
    if emulator.stray:
        return "uninit", text
    if kind in ("call-order", "extra-call", "missing-call"):
        if {call.at for call in emulator.calls} == {at for at, _ in world.calls}:
            return "order", text
    if kind not in ALIKE:
        # Another difference with other bytes on the stack: it read a word that no one set.
        emulator.fill = 0x5A
        _, again = outcome(emulator, world)
        emulator.fill = 0
        if again != text:
            return "uninit", text
    return kind, text


# ---- A function ----------------------------------------------------------------------------------

Result = collections.namedtuple("Result", "verdict alike line")


def judge_function(emulator, function, worlds):
    kinds, first = collections.Counter(), {}
    end = time.time() + FUNCTION_SECONDS
    emulator.called = {at for world in worlds for at, _ in world.calls}
    for world in worlds:
        if time.time() > end:
            kinds["late"] += 1
            continue
        kind, text = judge(emulator, world)
        kinds[kind] += 1
        first.setdefault(kind, f"{text} | {world.describe()}")
    alike = sum(kinds[k] for k in ALIKE)
    bad = [k for k in kinds if k not in (*ALIKE, *UNJUDGED, "order")]
    if bad:
        verdict, shown = "differs", max(bad, key=kinds.get)
    elif alike:
        verdict, shown = "equal", "weak"
    else:
        verdict = shown = next((k for k in ("order", "uninit") if kinds[k]), "stop")
    judged = len(worlds) - sum(kinds[k] for k in UNJUDGED)
    counts = " ".join(f"{k}:{n}" for k, n in kinds.most_common())
    line = f"{function:08x}\t{verdict}\t{alike}/{judged}\t{counts}\t{first.get(shown, '')}"
    return Result(verdict, alike, line)


def best_convention(emulator, function, worlds):
    """The registers with which the function agrees with the translation in the most worlds."""
    best, most = None, 0
    busiest = sorted(worlds, key=lambda w: -len(w.stores) - 4 * len(w.calls))[:4]
    end = time.time() + CONVENTION_SECONDS
    emulator.called = {at for world in worlds for at, _ in world.calls}
    for convention in conventions(function, len(worlds[0].args)):
        if time.time() > end or most == len(busiest):
            break
        emulator.convention = convention
        alike = sum(outcome(emulator, world)[0] in ALIKE for world in busiest)
        if alike > most:
            best, most = convention, alike
    return best


KEPT = None


def compare_function(job):
    """The line of a function: as the compiler's usual conventions take its words, and when that
    differs, by the registers it reads (link-time code generation passes words in any)."""
    global KEPT
    function, worlds = job
    kept, KEPT = KEPT or Emulator(), None
    result = judge_function(kept, function, worlds)
    if result.verdict != "equal":  # an earlier function may have left the processor another state
        kept = Emulator()
        result = judge_function(kept, function, worlds)
    if result.verdict == "equal":
        KEPT = kept
        return result.line
    convention = best_convention(Emulator(), function, worlds)
    if convention is not None:
        emulator = Emulator()
        emulator.convention = convention
        other = judge_function(emulator, function, worlds)
        result = max(result, other, key=lambda r: r.alike)
    return result.line


def jobs(paths, only, most, done, room):
    """The functions of the worlds files with their worlds, but those of `done`. Each waits for
    `room`: the pool would otherwise read the files to their end at once."""
    done = set(done)
    for path in paths:
        for function, worlds in itertools.groupby(read_worlds(path), key=lambda w: w.function):
            if function not in done and (not only or function in only):
                done.add(function)
                room.acquire()
                yield function, list(itertools.islice(worlds, most))


def main():
    global PROGRAM, ANSWERS_FLOAT
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("out", metavar="OUT")
    parser.add_argument("worlds", metavar="WORLDS", nargs="+")
    parser.add_argument("--exe", default=os.environ.get("NV_ORACLE_EXE"))
    parser.add_argument("--only", default="", help="these functions: hex addresses, with commas")
    parser.add_argument("--most", type=int, default=32, help="worlds per function (32)")
    parser.add_argument("--jobs", type=int, default=2, help="processes, up to 650 MB each (2)")
    parser.add_argument("--resume", action="store_true", help="keep the lines OUT already has")
    options = parser.parse_args()
    if not options.exe:
        parser.error("name an unpacked FalloutNV.exe 1.4.0.525 with --exe or NV_ORACLE_EXE")
    PROGRAM = Program(options.exe)
    ANSWERS_FLOAT = functions_that_answer_floats()
    only = {int(at, 16) for at in options.only.split(",") if at}
    done = set()
    if options.resume and os.path.exists(options.out):
        with open(options.out, encoding="utf-8") as file:
            done = {int(line[:8], 16) for line in file}
    verdicts = collections.Counter()
    # Each process inherits the program; a new one every 20 functions gives back
    # the memory that Unicorn keeps.
    pool = multiprocessing.get_context("fork").Pool(options.jobs, maxtasksperchild=20)
    with open(options.out, "a" if done else "w", encoding="utf-8") as out, pool:
        room = threading.Semaphore(4 * options.jobs)
        todo = jobs(options.worlds, only, options.most, done, room)
        for line in pool.imap_unordered(compare_function, todo):
            room.release()
            print(line, file=out, flush=True)
            verdicts[line.split("\t")[1]] += 1
    print(", ".join(f"{n} {verdict}" for verdict, n in verdicts.most_common()) or "nothing to run")


if __name__ == "__main__":
    main()
