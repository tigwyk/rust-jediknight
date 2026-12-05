#!/usr/bin/env python3
"""Verb coverage: the COG verbs the engine registers, the ones the port dispatches, and the ones
the shipped scripts call.

Reads three static sources and runs nothing:
  - the engine's verb tables in ``decomp/`` (``sithCog_RegisterFunction`` calls),
  - the port's dispatchers in ``src/``: a verb reaches the port when ``Runtime::handles`` lists it,
    when the interpreter's ``Vm::call_verb`` routes it ahead of that list, or when the
    interpreter's own builtins name it,
  - the shipped ``.cog`` and ``.jkl`` scripts and ``misc/items.dat`` inside the game's GOB files
    (calls, with ``#`` lines and ``//`` comments dropped, and which scripts a level loads).

This lists call sites. ``--cog-check`` counts the unhandled calls its cold-start run *reaches*, so
the two disagree by design: a verb called behind a guard that run leaves closed is listed here and
absent there.

Usage: python tools/parity/verb-coverage.py [--game DIR] [--all]
  --game  the game install (default: $BK_GAME, else the usual GOG path)
  --all   also list the verbs no shipped script calls
"""
import argparse
import collections
import glob
import os
import re
import struct
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
STORY = ("jk1.gob", "res2.gob")  # the campaign's levels and the scripts every level loads
TABLES = re.compile(r"(sithCogFunction\w*|jkCog_RegisterVerbs)_Startup\.c$|jkCog_RegisterVerbs\.c$")


def uncomment(text):
    """Drop ``//`` comments outside string literals, keeping the line count."""
    out, i, quoted = [], 0, False
    while i < len(text):
        ch = text[i]
        if ch == '"':
            quoted = not quoted
        elif not quoted and text[i:i + 2] == "//":
            end = text.find("\n", i)
            end = len(text) if end < 0 else end
            out.append("\n" * text[i:end].count("\n"))
            i = end
            continue
        out.append(ch)
        i += 1
    return "".join(out)


def engine_verbs():
    verbs = {}
    for path in glob.glob(os.path.join(ROOT, "decomp", "*.c")):
        if not TABLES.search(os.path.basename(path)):
            continue
        text = open(path, encoding="utf-8", errors="replace").read()
        for m in re.finditer(r"sithCog_RegisterFunction\(\w+,\s*(?:&LAB_|FUN_)([0-9a-f]+),\s*s_([a-z0-9]+)_", text):
            verbs[m.group(2)] = m.group(1)
    return verbs


def function(text, pattern):
    """The first function whose line matches, through its closing brace at four spaces."""
    lines = text.split("\n")
    start = next(i for i, line in enumerate(lines) if re.search(pattern, line))
    end = next(i for i in range(start + 1, len(lines)) if lines[i] == "    }")
    return "\n".join(lines[start:end])


def arm_names(body):
    names = set()
    for m in re.finditer(r'((?:"[a-z0-9_]+"\s*\|\s*)*"[a-z0-9_]+"\s*)=>', uncomment(body)):
        names.update(re.findall(r'"([a-z0-9_]+)"', m.group(1)))
    return names


def dispatch_tables():
    """The names a script's call is routed on, and the names ``Runtime::call`` answers."""
    runtime = open(os.path.join(ROOT, "src", "runtime.rs"), encoding="utf-8").read()
    cog = open(os.path.join(ROOT, "src", "cog.rs"), encoding="utf-8").read()
    handles = set(re.findall(r'"([a-z0-9_]+)"', uncomment(function(runtime, r"pub fn handles\("))))
    called = arm_names(function(runtime, r"pub fn call\(&mut self, verb"))
    entry = uncomment(function(cog, r"fn call_verb\(")).split("call_verb_inner(")[0]
    early = set(re.findall(r'"([a-z0-9_]+)"', entry))
    builtins = arm_names(function(cog, r"fn call_verb_inner\("))
    return handles | early, called, builtins


def read_gob(path):
    data = open(path, "rb").read()
    if data[:4] != b"GOB ":
        return {}
    master = struct.unpack_from("<i", data, 8)[0]
    count = struct.unpack_from("<i", data, master)[0]
    entries, at = {}, master + 4
    for _ in range(count):
        offset, size = struct.unpack_from("<ii", data, at)
        name = data[at + 8:at + 136].split(b"\0")[0].decode("latin1")
        entries[name.lower().replace("\\", "/")] = data[offset:offset + size]
        at += 136
    return entries


def shipped_files(game):
    files = {}
    for folder in ("Resource", "Episode"):
        for name in sorted(os.listdir(os.path.join(game, folder))):
            if name.lower().endswith(".gob"):
                for key, body in read_gob(os.path.join(game, folder, name)).items():
                    if key.endswith((".cog", ".jkl")) or key == "misc/items.dat":
                        files.setdefault(key, (name, body.decode("latin1")))
    return files


def uncommented_script(text):
    out = []
    for line in text.split("\n"):
        if line.lstrip().startswith("#"):
            continue
        quoted, cut = False, len(line)
        for i, ch in enumerate(line):
            if ch == "'":
                quoted = not quoted
            elif not quoted and ch in "#/":
                cut = i
                break
        out.append(line[:cut])
    return "\n".join(out)


def stem(name):
    return os.path.splitext(os.path.basename(name))[0].lower()


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--game", default=os.environ.get("BK_GAME") or "G:/Games/Star Wars Jedi Knight - Dark Forces 2")
    parser.add_argument("--all", action="store_true", help="also list the verbs no shipped script calls")
    args = parser.parse_args()

    verbs = engine_verbs()
    routed, called, builtins = dispatch_tables()
    files = shipped_files(args.game)

    # A level places scripts in its `.jkl` cog list; `items.dat`'s `cog=` column attaches the
    # weapon, item and force-power scripts to bins, so every level loads those too.
    placed = set()
    for key, (_, text) in files.items():
        if key.endswith(".jkl"):
            placed.update(stem(m) for m in re.findall(r"([\w\\/.-]+\.cog)", uncommented_script(text)))
        elif key == "misc/items.dat":
            placed.update(m.lower() for m in re.findall(r"cog=(\w+)\.cog", uncommented_script(text)))

    calls = collections.Counter()          # every call site
    loaded_calls = collections.Counter()   # call sites in scripts a level loads
    story = collections.Counter()          # call sites in the campaign's GOBs
    callers = collections.defaultdict(collections.Counter)
    for key, (gob, text) in files.items():
        if not key.endswith(".cog"):
            continue
        here = stem(key) + ("" if stem(key) in placed else "*")
        for m in re.finditer(r"\b([A-Za-z_][A-Za-z0-9_]*)\s*\(", uncommented_script(text)):
            name = m.group(1).lower()
            if name not in verbs:
                continue
            calls[name] += 1
            callers[name][here] += 1
            loaded_calls[name] += "*" not in here
            story[name] += gob.lower() in STORY

    absent = sorted(set(verbs) - routed - builtins)
    decomp = {os.path.basename(p)[:8] for p in glob.glob(os.path.join(ROOT, "decomp", "*.c"))}
    print(f"engine verbs {len(verbs)} | dispatched by the port {len(set(verbs) & (routed | builtins))} | absent {len(absent)}")
    print(f"absent and called by a shipped script: {sum(1 for v in absent if calls[v])}"
          f" | by a script a level loads: {sum(1 for v in absent if loaded_calls[v])}"
          f" | by a story script a level loads: {sum(1 for v in absent if loaded_calls[v] and story[v])}")
    print()
    print("loaded  story  total  verb                        body       decomp  callers (* = no level loads it)")
    order = sorted(absent, key=lambda v: (-(loaded_calls[v] and story[v]), -loaded_calls[v], -calls[v], v))
    for v in order:
        if not calls[v] and not args.all:
            continue
        body = verbs[v]
        here = ", ".join(f"{os.path.basename(f)}x{n}" for f, n in callers[v].most_common(5))
        print(f"{loaded_calls[v]:7} {story[v]:6} {calls[v]:7}  {v:26} 0x{body}  {'yes' if body in decomp else 'NO ':3}     {here}")

    # An arm no script can reach: `Runtime::call` answers it and no route names it, so a call falls
    # through to the unimplemented counter.
    stranded = sorted((called - routed) & set(verbs))
    if stranded:
        print()
        print("answered by Runtime::call but routed to by nothing (add to Runtime::handles):")
        for v in stranded:
            here = ", ".join(f"{os.path.basename(f)}x{n}" for f, n in callers[v].most_common(4))
            print(f"  {v:26} loaded {loaded_calls[v]:3}  story {story[v]:3}  total {calls[v]:3}  {here}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
