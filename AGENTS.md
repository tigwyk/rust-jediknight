## How to port (read first)

The decompiled engine in `decomp/` (index: `decomp/INDEX.txt`) is the spec. To make a mechanic match
the original game, transliterate the named engine function into Rust: same constants, same branches,
same order, its address in the doc comment.

- **Do not launch retail `JK.EXE` and do not run `tools/parity/retail-capture.ps1`.** Only the user
  starts a retail capture. The committed fixtures under `tools/parity/` are frozen regression data.
- Do not fit a constant to a capture. Read it from `decomp/` or the shipped image.
- If the decomp is ambiguous, write the exact question down for the user instead of measuring retail.

The full rules are in `docs/porting-roadmap.md` (Principles, "How to port one thing", "Rules for the
next agent or contributor").

### What captures are for

A capture is a regression oracle, not a porting source. Port by reading `decomp/` and hold each
function with a unit test whose expected value comes from the engine arithmetic. That loop covers
every mechanic equally and needs no retail run. Use the captures only to catch a silent break end
to end, and only in the three headless gates.

- The committed captures cover two scenes: one route and one door fight. A mechanic outside them
  gets no feedback from a gate, and a clean gate says nothing about it.
- A trace difference says that two runs differ, not why. It never selects a fix, and a constant or
  a branch changed to shrink it is a fit. Find the cause in the code, then let the gate confirm.
- Two kinds of fixture live under `tools/parity/`, and they follow different rules. A retail
  fixture (`*-retail.tsv`) is never regenerated from the port; only the user captures it, and a
  port-refreshed one grades the port against itself (#106 is what that costs). A port oracle
  (`*-port.tsv`, the committed expected replay) is regenerated only in the same change as the
  behaviour that moved it, with the engine function and address that justify each moved field
  named in the progress log.
- Do not widen the capture tooling. A harness defect is fixed when it blocks a gate, and named in
  the progress log; a new harness waits until the unported mechanics list is much shorter.
- The remaining route gap against the full retail trace is a backlog: explain a field by reading
  the code that writes it, and hold the explanation with a unit test.

## How to debug a port defect (code first)

When the port misbehaves, find the cause by reading code. The engine code is available, so reading
it is the most reliable evidence. This order replaces the "build a feedback loop first" phase of the
`diagnosing-bugs` skill for this repo.

1. Read the port's code path for the symptom: the system, the runtime function and the verbs it calls.
2. Read the engine function that owns the behaviour: `decomp/`, then the Ghidra database or the
   disassembly of `target/parity/retailcopy/JK.EXE` for anything `decomp/` lacks (verbs registered
   through `LAB_` addresses, functions Ghidra did not make).
3. Compare the two line by line: constants, units, branches, order. The difference you find is the
   cause. Write it as a unit test whose expected value comes from the engine arithmetic. That test is
   the feedback loop.
4. Use a runtime print or a `BK_*_TRACE` run only after steps 1 to 3, and only to answer one named
   question about the port's own state. Retail captures and traces are confounded regression data.
   They never select a fix.
5. Run the port headless (`BK_HEADLESS=1`, as the route, audio and encounter gates do). The three
   gates are required before a merge on any AI or capture-harness change, in a shell with no
   other `BK_*` variable set: a leaked `BK_EXIT_FRAMES` truncates the route and audio replays.
   The encounter gate takes about 30 seconds and runs with no screen. A windowed run
   (`--live-play`, `--force-live`, or `--shot` without `BK_HEADLESS=1`) takes the user's mouse.
   Ask the user before you start one.

Example: `--live-play` stopped firing after the item Cogs became static. Reading `GetKeyLen`
(`0x506950`) showed that the engine returns `numFrames / fps`, and the port returned the frame count.
That is a 13-second mount wait from a 13-frame key. Two trace runs before that read found the symptom
but not the cause.

## Picking work when no issue names it

Read `docs/backlog.md`. It ranks what the port still lacks, with the engine function, the shipped script
that calls it and a size for each item; take the first item rather than listing candidates from memory.
It was measured with `python tools/parity/verb-coverage.py`, which compares the engine's COG verb tables
in `decomp/` with the names `src/` dispatches and the calls in the shipped GOB scripts.

## Before you start an open issue

Read `docs/agents/pitfalls.md`, then the issue's latest handoff comment
(`gh issue view <n> --comments`). Do not read `docs/progress-log.md`, `docs/gaps.md` or the roadmap in
full. When you stop, post a new handoff comment.

## Agent skills

### Issue tracker

Issues live in this repo's GitHub Issues. See `docs/agents/issue-tracker.md`.

### Triage labels

The five canonical triage labels are used unchanged. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` and `docs/adr/` at the repo root. See `docs/agents/domain.md`.
