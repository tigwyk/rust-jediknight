#!/usr/bin/env python3
"""Verb coverage: the COG verbs the engine registers, the ones the port dispatches, and the ones
the shipped scripts call.

Reads three static sources and runs nothing:
  - the engine's verb tables in ``decomp/`` (``sithCog_RegisterFunction`` calls),
  - the port's dispatchers in ``src/`` (a verb is dispatched when its lower-case name is quoted),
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


def engine_verbs():
    verbs = {}
    for path in glob.glob(os.path.join(ROOT, "decomp", "*.c")):
        if not TABLES.search(os.path.basename(path)):
            continue
        for line in open(path, encoding="utf-8", errors="replace"):
            m = re.search(r"sithCog_RegisterFunction\(\w+,\s*(?:&LAB_|FUN_)([0-9a-f]+),\s*s_([a-z0-9]+)_", line)
            if m:
                verbs[m.group(2)] = m.group(1)
    return verbs


def dispatched_names():
    names = set()
    for path in glob.glob(os.path.join(ROOT, "src", "*.rs")):
        text = open(path, encoding="utf-8", errors="replace").read()
        names.update(m.group(1).lower() for m in re.finditer(r'"([A-Za-z_][A-Za-z0-9_]*)"', text))
    return names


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


def uncommented(text):
    out = []
    for line in text.split("\n"):
        if line.lstrip().startswith("#"):
            continue
        quoted, cut = False, len(line)
        for i, ch in enumerate(line):
            if ch == "'":
                quoted = not quoted
            elif ch == "#" and not quoted:
                cut = i
                break
            elif not quoted and line[i:i + 2] == "//":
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
    port = dispatched_names()
    files = shipped_files(args.game)

    # A level places scripts in its `.jkl` cog list; `items.dat`'s `cog=` column attaches the
    # weapon, item and force-power scripts to bins, so every level loads those too.
    placed = set()
    for key, (_, text) in files.items():
        if key.endswith(".jkl"):
            placed.update(stem(m) for m in re.findall(r"([\w\\/.-]+\.cog)", uncommented(text)))
        elif key == "misc/items.dat":
            placed.update(m.lower() for m in re.findall(r"cog=(\w+)\.cog", uncommented(text)))

    calls = collections.Counter()          # every call site
    placed_calls = collections.Counter()   # call sites in scripts a level loads
    story = collections.Counter()          # call sites in the campaign's GOBs
    callers = collections.defaultdict(collections.Counter)
    for key, (gob, text) in files.items():
        if not key.endswith(".cog"):
            continue
        here = stem(key) + ("" if stem(key) in placed else "*")
        for m in re.finditer(r"\b([A-Za-z_][A-Za-z0-9_]*)\s*\(", uncommented(text)):
            name = m.group(1).lower()
            if name not in verbs:
                continue
            calls[name] += 1
            callers[name][here] += 1
            placed_calls[name] += "*" not in here
            story[name] += gob.lower() in STORY

    absent = sorted(set(verbs) - port)
    decomp = {os.path.basename(p)[:8] for p in glob.glob(os.path.join(ROOT, "decomp", "*.c"))}
    print(f"engine verbs {len(verbs)} | port quotes {len(set(verbs) & port)} | absent {len(absent)}")
    print(f"absent and called by a shipped script: {sum(1 for v in absent if calls[v])}"
          f" | by a script a level loads: {sum(1 for v in absent if placed_calls[v])}"
          f" | by a story script a level loads: {sum(1 for v in absent if placed_calls[v] and story[v])}")
    print()
    print("loaded  story  total  verb                        body       decomp  callers (* = no level loads it)")
    order = sorted(absent, key=lambda v: (-(placed_calls[v] and story[v]), -placed_calls[v], -calls[v], v))
    for v in order:
        if not calls[v] and not args.all:
            continue
        body = verbs[v]
        here = ", ".join(f"{os.path.basename(f)}x{n}" for f, n in callers[v].most_common(5))
        print(f"{placed_calls[v]:7} {story[v]:6} {calls[v]:7}  {v:26} 0x{body}  {'yes' if body in decomp else 'NO ':3}     {here}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
