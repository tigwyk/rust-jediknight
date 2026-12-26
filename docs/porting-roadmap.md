# Porting roadmap — the north star

`roadmap.md` lists *subsystems*. `gaps.md` lists *missing units*. Neither says **how to decide that
something is ported**, or **what to work on next when the build is not yet fun to play**. This file does.

## Why this exists

As of 0.1.1 the port reports 10 of 10 roadmap stages "done", 61 gates and 141 tests green, a signed-off
release, an installer, CI and a landing page — and level 1 still had fundamental playability problems.
The first retail reference frame (`tools/parity/`, gaps §5.9) looked like it found the cause at once:
the spawn view appeared to sit inside a cantina table that retail does not draw through the eye. The
harness then showed that was two other bugs, not a draw rule: the thing at the eye was one decor
prop drawn frozen (a `PlayKey` keyfile the loader skipped, now loaded) and the port's spawn camera sat
0.055 units below retail's because setup replaced the level's recorded pose with a floor-seated one
(fixed and now gated; the `spawn` pair went 0.23 → 0.63 SSIM). The lesson stands even though the first
suspect did not: the port's own gates had been passing.

The cause is structural, not a missing feature:

1. **Our checks compare the port with the port.** A gate asserts what we *believe* the engine does
   (`--feel`, `--walk`, `--hit`…). If the belief is wrong, the gate passes and the game is wrong. Only
   the engine's own code (`decomp/`) can say "right".
2. **"Done" means "implemented and self-consistent"**, not "matches retail". The table in `roadmap.md`
   cannot distinguish the two, so it reads finished while the first room is not.
3. **Work went breadth-first.** Cutscenes, saves, installer, CI, releases and a site were built before
   one level was faithful from spawn to exit. Polish and packaging made the gap more visible, not smaller.
4. **Approximations live in the core loop.** Marked `ponytail` or listed in gaps §2: sector seed chosen
   by heuristic, sweep not sector-scoped, non-player things with no physics, a stand-in sky dome, no
   model back-face culling, no transparency sorting. Each is defensible alone; together they are what
   the player feels.

## North star

> **Level 1 played from the main menu to the exit, with the same sectors, positions, health, sounds
> and frames as retail for the same inputs — then every other level the same way.**

Everything else (installer, site, extra screens, multiplayer) is downstream of that sentence.

## Principles

1. **The engine's code is the spec.** (Changed 2026-11-09; this used to read "Retail is the oracle".)
   A mechanic is right when the Rust transliterates the named engine function in `decomp/` — same
   constants, same branches, same order — not when our gate prints PASS and not when a retail capture
   lands inside a tolerance. Read `decomp/` first; OpenJKDF2's source is the readable cross-reference
   for struct fields (read it, do not copy it until its licence is checked against GPL-3).
   **Agents do not launch retail `JK.EXE`.** The harness renders a few frames a second, quantises
   time by ±25–40 %, draws a shared `rand()` and takes over the desktop: it cannot settle a
   mechanics question the code already answers. The fixtures under `tools/parity/` are frozen
   regression data. A new retail run is the user's call, for a named question the code cannot answer.
2. **Port the function, not the feature.** Name the engine function (`sithPhysics_FindFloor`,
   `jkPlayer_DrawPov`, …), cite its address, keep its inputs, constants and *order of operations*. A
   re-derived behaviour that looks right is how spawn, camera and sweep bugs got in.
3. **Depth before breadth.** Finish a vertical slice (one level, whole loop) to retail parity before
   widening. A new subsystem does not start while a slice-blocking discrepancy is open.
4. **Every deviation is on a ledger.** An approximation is allowed only with an entry saying what differs,
   how it was measured, and what retires it. No entry, no merge.
5. **Fix at the layer that owns the bug.** Classify a discrepancy first (below); do not patch the
   symptom in `main.rs`.
6. **Releases follow parity, not the calendar.** Tag when the slice's exit criteria hold, and say
   plainly in the note which levels are faithful.

## Definition of done: four tiers

"Done" is a tier, written on the row. A subsystem is never just "done".

| Tier | Meaning | Evidence |
|---|---|---|
| T0 Parsed | The data loads, nothing is dropped | `--audit`, unit tests |
| T1 Implemented | Runs in the live game | the existing 64 gates |
| T2 **State parity** | The mechanic is the engine's own: position, sector, velocity, health, bins, cog variables come out of transliterated functions | the engine functions named with addresses, a test derived from their arithmetic, and no regression against the committed retail fixtures |
| T3 **Visual parity** | Same pose gives the same picture within a stated tolerance | `tools/parity` shot pairs with a per-shot SSIM/diff threshold |
| T4 **Play parity** | A recorded input script reaches the same end state in both builds | replay script plus end-state diff |

Today almost everything is T1. As of the parity round, level 1's spawn pose and spawn frame are the
first T2/T3 rows: the pose comes from retail's own `coords` recording, and the frame is a thresholded
shot pair under `tools/parity/compare.ps1 -Gate`. Everything else is still T1/T0 on the roadmap rows,
and each row should name the tier it actually reached; most will read T1.

## Where the ten stages stand

One table, per stage, with the **tier** the tier definitions above demand and the retail-derived
evidence that earns it. Everything not marked T2 is T1 (implemented and self-consistent, with a gate
that fails on drift) — which is the point of this table: an internal check is not parity.

**Reading the "next rung" column after 2026-11-09:** a cell that asks for a new retail pair, capture or
trace is superseded by Principle 1. The next rung for that stage is to transliterate the engine
functions that own it from `decomp/`; the retail item stays listed only as something the user may
choose to run.

| stage (`roadmap.md`) | tier | what earns it | next rung |
|---|---|---|---|
| 1 sector/portal visibility | **T1** | portal occlusion on, and the **doorway test runs now (round 342)**: `visible_sectors`' `sees` hook was passed `any`, so the walk admitted every room through every visible adjoin; it now projects the doorway's verts and drops a room whose only opening has no vertex in front of the eye (the `w` test) or whose projected corners miss the viewport. The filtered walk runs on the **same seed** the unfiltered one chose and is adopted only when it is usable (a seed and at least one on-screen room), so the drawn set can only shrink — the first cut let a degenerate filtered set trip `use_portals` and draw the whole frustum, which ended level 1 through the renderer's `sighted` link (`--ai-live` timed out; the guard fixed it). Level 1's spawn: **90 of 462 sectors drawn → 84**, and the two captures are **byte-identical** (526,617 bytes), so nothing visible was lost. The earlier A/B (`--no-cull`, 0.000 % over 230,400 samples) still stands | a retail spawn pair that isolates a room drawn through a portal |
| 2 player parity | **T2 (partial)** | the spawn pose: retail `coords` agrees with the port's body on all eight level-1 rows (position and sector); `walk_street45` replays retail's 2.20 units as **2.21** with 0 sector mismatches, `walk_street90` at 83%; **issue #10 lands the cantina and door legs** — the route replay holds retail's sectors on all four legs and its vertical trace (a warped body rests at `GetThingHeight` 0.120114, the spawn falls to the `floor + radius` contact, the walk rate is the measured 1.2 walk / 2.4 run, and a low solid model is a step the body climbs) within the fixture's stated epsilon. **Spec #108** runs `sithUpdate` (`0x4c4c00`) and `sithThing_Update` (`0x4cc1e0`) in the engine's order, with the player's body moved at its own thing index; level 1's spawn now reaches sector 349 by route tick 108 (retail: tick 36), because the scripted Rodian walks through `sithAI_Tick` under `--no-ai` as in retail (#106) | **issue #17 closes the per-sample timing rung**: every trace row carries the engine clock, the replay's samples fall on the retail prefix's own engine instants, and an intra-leg warp or a fitted capture clock now fails the gate; the residual is the ±1-frame quantisation of a 600 ms key-down hold, which the fixture's stated epsilon covers; the spawn wedge's remaining 72 ticks wait on #106's retail positions |
| 3 `.key`/`.pup` animation | **T1** | `--animate`: 1684 of 1697 actors move over the loop (internal) | a retail frame pair at an animated actor |
| 4 COG verbs | the level's own logic runs and changes the world (`--door`, `--goal`, `--sleep`, `--triggers`, `--secret`); `sleep` suspends and resumes, and **round 308 makes `--cog-check` resume every wait**: each label is run again past each `Sleep` (32 resumptions max), so the code after every wait in all 34 scripted levels is exercised - **0 errors, 0 stubbed verbs**. Round 307 also fixed `Vm::run_label` dropping a pending resume when a different label ran, which was silently killing `startup` continuations | the level's own logic runs and changes the world (`--door`, `--goal`, `--sleep`, `--triggers`); `sleep` suspends and resumes | **movement triggers matched (round 308)**: `00_SecretAreas.cog` at cog 28 reads `maxsecrets 6`, `flags 1` on both sides after entering sector 243, and `--secret` gates it. Open: a *use-action* trigger (retail's ACTIVATE does not fire under synthetic input) |
| 5 combat | **T2 (partial)** | `--hit`/`--fire`/`--pull` internal; the player's damage split is now the shipped `item_shields.cog`'s arithmetic and reproduces the door fixture's own per-hit bars to ≤0.3 (13 hits → 22.3 health / 0 shields), and the encounter gate reports the kill order (`kill order: retail [], port []` for the no-input door). **Issue #16** makes the encounter a chronology: every shot writes hit or miss (`shot` with its target and `hit`, or `miss`), every hit row carries its own health/shield split, the two port runs are byte-identical, and the gate grades each paired hit's split plus the settled endpoint at the fixture's own per-hit noise. The projectile hit test now uses the engine's combined radius (`target movesize + the bolt's own movesize`; the bolt's `0.001` replaced the uncited `0.15` pad), which took the per-hit damage from 11.8 to 11.3-11.5 and the split deltas under 0.5 — and exposed the port's landed count (14 inside the 9.9 s window) and `greedo` 236's turn at 8.1 s, both closed by the tie-off below. **The seed/phase lands (issue #16, with #21's capture)**: `cog::pseudo_random` is the engine's own LCG at `0x0054F750` (`set_random_seed`/`random_state`), `Runtime::seed_capture_phase` adopts the origin block's flag word and `fire_next`/`acquire_next`/`next_pass` deadlines relative to the encounter clock, and `EncounterTrace::arm` seeds both from `BK_ENCOUNTER_SEED` (the committed `route_door.tsv`). **The gate is green (issue #16 tie-off)**: the port half runs at the encounter's **1/30 s** frame (`-Step`/`--fixed-dt`), a model the gate validates: the frozen cadence's intervals are whole frames of it (500/600/700/800/900 ms = 15/18/21/24/27; the 667..900 ladder is 20..27), and the gate fails if the fixture is off that quantum; `route_door.tsv`'s ~25 ms samples are a different run. 13 shots, per-hit `dH 0.3 / dS 0.1` and the settled **22.0 vs 22.3** pass with no widened tolerance and two byte-identical runs. `greedo` 236's turn was the scan's **eye**: `sithAI_sub_4EAD60` builds it from the model offset above the thing origin (the balcony rail blocks that ray) and `sithAI_CheckSightThing` measures from it, while the port cast from the origin — so it acquired at 2.97 s. The scan is the engine's geometry now (`the_scan_casts_from_the_models_eye_point`), and a captured `0` deadline stays due-now (`a_captured_zero_deadline_is_due_now_and_a_set_one_is_offset_from_the_origin`). The awareness walk that `Follow`'s scheduler word gated is gone since spec #108: an actor moves only through `sithAI_Tick`. **Spec #99** makes the thing collision chain the engine's: the sphere-thing intersection and admission (`0x5080d0`, `0x4e8430`), `CollideHurt`'s inline charge and the contact handlers with `ApplyForce` (`0x4e9090`, `0x4e8b40`, `0x4e8c50`), the live floor search and attach physics (`0x4f5550`, `0x4cde80`, `0x4ce050`), and the item touch at the swept contact (`0x4fbe10`). The path-mover push/crush leg (`0x4e8c50:99-125`) is ported since: `push_hit_body`, held by `a_path_mover_pushes_a_physics_body_and_crushes_it_when_pinned`. **Spec #108**: a walking actor meets the player through its own physics sweep and the `(2,10)` contact, and an expired weapon goes through `sithWeapon_DestroyWeapon` (`0x4d5160`); the encounter gate still reads 0 drifts | spec #99's named remainders: thing collision shapes posed once per frame, and `walk6_spawn`'s end sector at the 315/290 boundary |
| 6 AI | **T2 (partial)** | `--ai` internal; the door encounter gate is green on shot/hit counts, cadence, per-hit split and the settled endpoint, and `greedo` 236 keeps retail's facing. **Spec #89** ports the scheduler as one unit (`sithAI_Process`/`InstinctUpdate`/`EmitEvent`, every instinct's accept/reject words, the `0x1004` dormant seed), the perception chain (`CheckSightThing`'s sideways cone — the engine has no vertical fov limit), `SetMoveThing`/`Jump`/`SetLookFrame` as the one turning path, and the fire chain. **Spec #99** adds engine actor collision (pair (10,2), `LAB_004ed210`). **Spec #108** moves every actor through `sithAI_Tick` (`0x4ea5e0`) and physics: the move arm (`0x4ea890`) pushes the velocity, `sithAI_CanWalk` (`0x4eb4b0`) refuses ledges, `roam` and `returnhome` order moves, and the position-writing walks are deleted; `sithActor_Update`'s drowning and the lifetime/destroyed arms run per thing (#111). Remaining: the AI named-remainders ledger row (whose named parts — `FireWeapon`'s gates, the per-instinct flag word and the five movers `follow`/`listen`/`circlestrafe`/`withdraw`/`flee` — that row now records as ported), the *world tick remainders* row, and `talk`'s audio ceiling | the five movers' handlers, then the same encounter at another pose |
| 7 audio | **T1** | `--sound`/`--music`/`--fade` internal (375 clips, the script's own fade chain); **issue #13** adds the level-1 route audio fixture and gate: `--audio-trace`/`--audio-compare` and `audio-gate.ps1` compare the music range, its fade through the bar's doorway, the sector ambience and every queued one-shot (with the mixer's gain) against a retail-derived reference, and classify a sound as missing, extra, mistimed or attenuated. **Issue #18** replaces the port-observed one-shot oracle with a decomp-derived schedule: `--audio-schedule` writes every route one-shot as tick/engine time, wav, gain, the listener geometry, the shipped `.snd` class row and the engine call (`sithSoundClass_PlayModeRandom` `0x4e6b70`, `sithWeapon_WeaponFireProjectile` `0x4d45a0` -> `sithSoundMixer_PlaySoundThing` `0x4dba60`, the cog `PlaySound*` verbs through `0x4dba60`/`0x4db880`/`0x4db4f0`); the gate compares it with the committed `level1-audio-schedule.tsv`, re-derives every row's gain and `.snd` attribution from the install with no replay (`--audio-schedule-verify`), checks the trace's windows carry exactly those events, and requires a dropped/added/shifted/quietened event to fail as missing/extra/mistimed/attenuated | a retail capture of the **one-shot timeline** (the schedule's events are the port's engine clock and AI phase; only its data is retail's) — optional for the user, no longer required by the gate |
| 8 `.smk` cutscenes | **T3** | it plays; **round 309** captured retail's opening film (`retail-capture.ps1 -IntroShotMs`) and fixed the film's placement (retail draws it at y 50 in a 640x480 screen; the port had centred it at 90); **round 310** closed the frame and the colour: with `BK_FILM_HOLD=147` the port's crawl frame is **byte-identical to retail's capture** (0 of 307,200 pixels differ, bbox 44,160..595,244), and the palette is independently verified against ffmpeg's Smacker decode of the same frame (0 of 192,000 pixels). The difference was Bevy's default `Tonemapping::TonyMcMapface` on the UI camera — the engine blits its palette untransformed. `tools/parity/film-gate.ps1` gates the pair at **SSIM 1.0000** (floor 0.99), and a second check pins the decode order where content changes every frame: the port's hold-210 frame against **ffmpeg's** own Smacker decode of index 210 is **SSIM 1.0000** too, so the helper's index equals the file's chunk index | retail's half of a *moving* frame (its capture clock does not name a film index), or a second film's palette record |
| 9 campaign flow | **T2 (partial)** | both engine-written autosaves parse to EOF; **issue #19** writes and reads the carry as the engine's 82-bin record table and the scripted route's level-2 autosave matches retail's **bin for bin, including bin 73 = 10.5** (`tools/parity/carry-gate.ps1`) | a real retail save round-trip (the GOG install ships none) |
| 10 UI panels | **T1** | `--map-shot`/`--ui-visible`/`--load-bar`/`--force-screen` internal; the screens' geometry is retail's own element tables | **round 309**: the retail **main** menu and the port's own render of it, graded by `tools/parity/menu-gate.ps1` at **SSIM 0.9521** (floor 0.90) from matched 640x480 captures - menus draw the shipped art, so the pair measures the renderer, not the content |

Phase 1's own rows sit on top of this: the level-1 **spawn pose** is T2 and the **spawn frame** T3
(`route_cantina`/`route_lower`/`route_street` pairs at 0.72–0.74 against floors of 0.65), while step 4
is the remaining in-repo T2/T4 work and step 5's posed door-health endpoint is now T2 (round 409).
The **deviation ledger** above is the per-deviation view of the same state; this is the per-stage view.

## How to port one thing (the repeatable loop)

1. **Find the function.** Locate it in `decomp/` (`decomp/INDEX.txt`); read callers and callees; note
   address and constants in `docs/formats.md`. Work top-down from the tick (`sithMain` → thing update
   → `sithPhysics_*` → `sithCollision_*`), so a callee is ported under the caller that orders it.
2. **Transliterate it with its order.** One Rust function per engine function, named after it, with
   its address in the doc comment. Same call sequence per tick, same constants (read from the code or
   the shipped image, never fitted to a capture), same data flow. Replace the re-derived code it
   supersedes; do not patch around it.
3. **Test it from the code.** A unit test whose expected values are worked out from the decompiled
   arithmetic and the level's own data. Then run the existing gates: the committed retail fixtures
   stay as regression checks, and a fixture the faithful port now disagrees with is examined as a
   possible harness artefact before any code is bent to it.
4. **Record what still differs** on the ledger with a tier. Update the table. If the decomp is
   ambiguous or looks wrong (Ghidra does err), write the exact question down for the user — that is
   the only route to a new retail run.

## Triage: classifying a retail/port discrepancy

Put every discrepancy in one bucket before touching code; the bucket names the layer and the fix.

| Bucket | Typical sign | Owner |
|---|---|---|
| Data | wrong thing/surface/sector parsed or dropped | parsers (`jkl.rs`, `tdo.rs`, `key.rs`…) |
| Constant / formula | right shape, wrong magnitude | the ported function, cite its address |
| Order of operations | right at rest, wrong in motion or after a script | tick sequence in the runtime |
| Draw policy | world is right, picture is not (cull, sort, near plane, which things draw) | renderer |
| Approximation | a ledger entry exists for it | retire the entry |
| Retail quirk | retail itself looks odd | keep it, document it |

## Deviation ledger

Deliberate differences from retail that are allowed for now. Every entry names what differs, how it
is measured, and what retires it. The full sweep of the 38 `ponytail:` markers plus the gaps §2
partials is still to be written; these are the entries this round created or measured.

| where | what differs | measured | retires when |
|---|---|---|---|
| `walk_player` resting height / attachment | **corrected (issue #30's round): the player attaches and holds at `floor + GetThingHeight` — both engines.** `sithThing_UpdateMove` (`0x4cc4c0:50`) calls `MoveThing` with param_4 **0** (and `MoveThing` itself only ORs `5/4/0x200/0x800` into it — nothing sets `0x40`), so the FindFloor tail (`0x4e7950:280-294`) is live for the player; its two-pass radius (`0x4f5550:66-100`, r=0 then r=`size`) attaches on the first move; `AttachThingToSurface` (`0x4cde80`) sets `+0x34 = 1`; `UpdateAttachedThingPhysics` (`0x4f7430:491-535`) holds `error = local_68 − H` at ±`0.5·dt` along the normal (÷cos under physflag `0x800`, which `0x4a4f` carries), `H = +0x208` else `max(model insert z [thing kind 1 = model3d — ky.3do's 0.120114, read from the GOB], size + 0.005)`. FindFloor's search **range** keeps the old note's arms: `size + 0.005` unattached, `H` attached ×1.1 or ×2 under physflags `0xc0` (`0x4f5550:59-64`; the player's `0x4a4f` doubles). Level 1: 339's floor −1.25 → hold −1.1299; 349's floor **−1.30** → hold −1.1799 — retail's fixture "−1.18 after 1 s in 349" is that hold over 349's floor, and this port reproduces it (route samples converge to −9.76, −4.75, −1.18, 349). The earlier reading on this row — "no engine path attaches the player; falls to the sphere contact; −1.18 = floor −1.25 + 0.065" — evaluated the contact over **339's** floor (−1.185) while the fixture's −1.18 was the hold over **349's** (−1.1799); the two differ by 0.005 and 2-dp z cannot separate them. The port's old *idle* attach (a floor probe each frame that zeroed gravity) is still gone; what is live now is the engine's own move-tail attach | port route trace vs the retail fixture, same session: identical resting pose by tick 144; only the first-2 s horizontal progress differs (issue #30's open window) | for the resting rule: closed. What remains is #30's early-walk velocity window and the attached-body offset for *script*-attached things (`AttachThingToSurface` cog verb) |
| attached rest face at a sector boundary (#31) | **the level-1 slice part is closed (issue #30's final round): the two mismatched sector samples (ticks 36/72, port 339 against fixture 349) are inside the fixture's own documented noise floor.** The retail route capture runs the engine at a few fps with the movement key pre-pressed and the game frozen between 600 ms segments (`retail-capture.ps1`'s `Invoke-JkRouteTrace`); the fixture header grants "up to a full sample of travel — 0.9 units" per sample and records two of its own captures disagreeing "by 0.18 units and by a sector". The engine side was byte-verified end-to-end: the player's movement thing-search runs (`0x4e7950+0x3C` bytes `39 5d 28 / 75 0a / 0c 05` — the `|5` only for `collide=0` movers), level 1's `00table` thing 210 (`collide=3` via `_walkstruct`, type cog, at (−10.35,−5.35,−1.21)) is found after ~2 substeps of travel, pair (10,7) has `ThingCollisionHandler` (`0x4e6d90`'s matrix write at `0x84852c` = index 127), and for a physics mover against a `move=path` target the handler calls `CollideHurt` (`0x4e8c50:81-83`) which returns 1 moving into — **the engine blocks the player on the table exactly as the port does**; the port's grind (vel_y stripped, slides the rim, clears at ~tick 100) converges to retail's exact resting pose by tick 144, and the few-fps capture cannot resolve those frames. The `walk6_spawn` 0.008 rest-height question below is a different leg and stays open | the fixture's own header (`level1-route-retail.tsv`, epsilon 1.70) and the byte read of `0x4e7950`; the port's replay samples vs the fixture, same session | for the slice: closed as fixture-resolution noise, no port change. The `walk6_spawn` boundary still retires on a user-run retail capture of that leg with z at 3+ dp; the three pinned descents and hull flips retire with a retail trace of those levels |
| floor search scope (`floor_under`) | **retired (#102)**: live movement attachment no longer uses `floor_under`'s room-scoped scan; `sithPhysics_FindFloor` (`0x4f5550`) is ported with the engine's sector and adjoin reach (see *#102 live floor scope*). History: rounds 282-291 narrowed the old global face scan to `room_contains` rooms and measured level 5's downward-slope landing (surface 342, owner sector 33). | the #102 floor-scope tests; `--walk all` | — (`floor_under` survives only as the spawn and AI placement probe named in the #102 row) |
| #102 live floor scope (`FindFloor`) | Live `FindFloor` starts in the body's sector and uses collision-search adjoin reach (`0x4f5550`, `0x4e8160`, `0x4e86d0`). It has no disconnected-world search. | Ray before radius; refresh the selected surface or mesh face rather than inferring support from a height sample. Tests exercise the same floor claim on either side of an adjoin and reject it when disconnected. | `floor_under` remains a diagnostic and spawn/AI recovery probe. AI `CanWalk` (`0x4eb4b0`) is a distinct sphere query; do not use either placement shortcut for movement attachment. |
| #102 resting height and attachment remainder (#31 stays closed) | `GetThingHeight` (`0x4f6210`) uses inherited, nonzero `height=` first; otherwise `max(insert.z, moveSize + 0.005)`. Attach stores the authored inward surface plane or indexed thing mesh face. `0x4cde80` / `0x4ce050` / `0x4ce380` change support velocity and send COG entry/exit; fresh, unforced attaches calculate `FallHurt` (`0x4e9550`). | Moving platforms carry the attached rider by its local offset; the rider sweeps that displacement with `0x40` (`0x4e7950`). The zero-motion path rider rechecks its floor (`0x4cc4c0`). No template-name or model-top stand-in. | The recursive move is ported (`d3f3888`, `Runtime::move_riders`): `sithCollision_MoveThing`'s child loop (`0x4e7950:49-76`) sweeps each non-rigid rider first, truncates the parent's step to a blocked rider's traveled distance (a rider on a thing face only when the move presses into that face), and crushes a blocked rider by `100 × (full − traveled)` unless the parent is flagged `0x800`; a rider with attach flag `0x8` follows the published parent pose (`place_rigid_riders`). `non_rigid_riders_move_in_attachment_order_before_their_parent` holds the truncation in both child orders. The prior retail trace tolerances and #31 disposition are unchanged. |
| `spawn_point` | **Level 1 closed (round 289); level 17's empty startup recovered (round 291).** Level 17 recorded a shaft in sector 505 with no local standing point; the no-clear-spawn path now searches upward for a different containing room and selects 485 at z −8.135006, whose rendered frame shows the room, floor, and crate. The separate `walk17_spawn` sector trace still drops into 502 and remains a deviation. Level 1: sector 339's floor probe was entering neighbouring sector 340 through a solid wall because it accepted 340's infinite hull. `Solids::room_contains` now requires the point to lie over an actual solid or portal polygon, and both spawn passes use it. The recorded pose no longer nudges 0.286 units to (−10.73,−5.17); live forward travel is 0.21 units and Space lifts 0.11. Other levels' body-width/thing-collision nudges remain governed by this row | `217` binary tests; gates `0 of 66`; level-1 live-play pass; `walk all` no void falls | remaining maps: the movement port models the engine's body width and its thing-vs-body collision |
| `compare.ps1 -Gate` | the port's HUD is inside its frame while the retail world crop has none | round 103: the world-band metric measures the HUD term at 0.07–0.09 of a level-1 pair's score (spawn 0.6246 → 0.7128, route_cantina 0.7279 → 0.7877); the full-frame floors stay as they were and all six pass | **retired round 103**: the HUD-masked metric exists (Phase 0's open bullet) and `thresholds.tsv` accepts a world-band floor as its optional fourth column, so the asymmetry is measured and separated instead of capping the gate |
| `shots.tsv` / `--shot-at` | retail's rendered camera pitch is ~0 while its `coords` reports PYR pitch 1.04, and `warp` cannot set pitch, so a pair cannot reproduce a pitched retail view; rows request pitch 0 | port pitch 0.25° already drops the spawn pair 0.63 → 0.59; `coords` PYR is in every sidecar | a retail-side way to set or read the rendered view pitch (none known); the port side already takes pitch |
| camera pinned vs retail camera on the body | a port capture puts the **player** at the recorded pose (`--warp`) but keeps the camera pinned to the row's eye (`--shot-at`), while retail's camera rides the body; where the body is moved by a script or the floor the two cameras diverge | same framing at the warp instant (sector and yaw match retail: 8/8 rows); no row shows a moved body yet | a capture that lets the port's camera ride the warped body once bodies stay put (attachment state and damage tint below) |
| damage tint | the engine tints the palette red as the player is damaged: `sithActor_DamageActor` adds `damage * 0.04` to the local player's red tint, `sithPlayer_Update` decays 0.4/s, `stdPalEffects_UpdatePalette` applies `byte += round(byte * tint * 0.5)`. Both halves are ported: the state (adds with the engine's clamps, decay, damage flash) and the draw (`src/palette.rs`, a `FullscreenMaterial` pass on the world camera that scales the finished picture's bytes by `1 + tint/2` — measured ×1.52 for a 1.0 red tint, identity byte-identical; the gated cantina pair rose 0.7315 → 0.7497 with it) | `route_catwalk`/`route_door` still score 0.45/0.42 against 0.72–0.74 for the untinted rows, because retail's own series turns red at ~5–6 s and the reference at ~10 s is saturated (r/g 2.0) while the port's 10 s capture lands **0 hits** at the harness invocation (health 100; the 15-hit figure this row used to cite is not reproducible — see the `sithAIAwareness` row) so the frame stays un-tinted where retail's saturation is what the pair sees, and the tint **state** is now proven exact against the EXE's own constants (`0x522e48` = 0 floor, `0x522e4c` = 1.0 red/green ceiling, `0x522e58` = 0.5 blue ceiling, `0x5230b4` = 0.04 per damage point, decay 0.4/s) - so the two rows' remaining difference is **content**, not tint | the AI's engagement timing (Phase 1 step 5); no port-side renderer or tint gap remains. The scripted `NewColorEffect` channels (filter/tint/add) reach the picture through the port's wash quad rather than the engine's palette bytes, so their colour is an approximation of the same rule |
| player shield split | the shipped `item_shields.cog` owns the player's damage split: `sithActor_DamageActor` (`0x4ecc90`) broadcasts `damaged` to the player's inventory item cogs whose `items.dat` flags carry `0x10` (`sithInventory_BroadcastMessage`, `0x4d24a0`) and applies the answer, and bin 60's script spends the bar and returns the health share. The port ports that script's **arithmetic** into `Runtime::shield_script` because the runtime's bar is a field rather than an inventory VM; the script's green flash (`AddDynamicTint(0, damage/50, 0)`) and `KShieldHit01.wav` are not played, and a `damaged` label on any other player item script would not run | the door fixture's thirteen hits reproduce to ≤0.3 per bar from the fixture's own literals (`the_door_fixtures_player_bars_come_out_of_the_shields_script_per_hit`), and the fixed bar's negative-`shieldsLeft` scale is why per-hit health rises as it empties; before the change the port put every point on the bar until it emptied | player damage goes through the engine's inventory broadcast and the bar is bin 60's VM |
| `sithAIAwareness` propagation | **ported (round 110)**: the player's `FireProjectile` verb raises a kind-1 event at the shooter (`sithCog_FireProjectile` `0x4d5f20` → `CreateTransmittingEvent`, `0x4f2a90`, strength 4.0; an AI's `sithWeapon_WeaponFire` call raises none, #168), and a sound played on the player or a path mover through `sithSoundMixer_PlaySoundThing` (`0x4dba60`) raises kind 0 at its maximum radius × 0.6 (#169); `ProcessEvent` (`0x4f2c30`) records it per **sector and side**, recursing through the adjoin graph with `next = strength − link->attn` and stopping under the floor `0x52315c`, which a direct `.rdata` read shows is **0.0** (the port carried an invented `0.00277` until round 346), so only a positive remainder crosses. `Runtime::sector_adjoins` pairs each opening through its adjoin `mirror` rows and takes the mirror row's `dist` as the attenuation; `transmit_awareness` walks it, `awareness_at` is the reader, and an actor whose room and side hold a fresh record walks to the shooter — reinforcements converge on gunfire, as the engine's do | `--adjoins` checks level 1's own graph: sector 0 → 13 costs **1.13**, a shot's 4.0 crosses it, a below-floor event crosses nothing and a side's record stays its own. In the door capture 16.5k actor-reads happen, but awareness only *walks* an actor toward the fight; firing needs sight | — (implemented; the remaining acquisition gap moved to the `LookForTarget` row) |
| AI turning | **retired (spec #89, ticket #92):** `sithAI_SetLookFrame` (`0x4eab80`) + `sub_4EA630`'s vector blend (`0x4ea630`, constants read from the image: 0x523058=0.1, 0x523054=0.01, thing+0x14c=maxrotthrust) is the one turning path; `turn_toward` and all three yaw snaps are deleted, and `sithAI_FireWeapon` aims along `ai+0x79` so a bolt leaves at its target however far the blend has gone. History: a body turns at `maxrotthrust / surfdrag` — 23 deg/s for a Ree-Yees gunner, 60 for a human — rather than the template value read directly (a rate) or a snap. The engine's `ApplyDrag` decays angular velocity the way it decays linear velocity, which is why the division is the reading; the angular integration itself is not recovered. **Round 111 adds the acquisition half**: an idle actor with nothing in sight runs its `LookForTarget` instinct (interval = the shipped first argument, 500 ms) and takes the player as last-seen when it is inside its own `sightdist` with a clear line, so the body turns at the same clamp instead of snapping | door capture at the deterministic 10 s clock: **46 shots, 15 hits with the scan; 31 shots, 2 hits with `BK_NO_SCAN=1`** — the room's engagement is reproduced, and the control shows what a facing-blind idle actor does. The five gated draw pairs improved when the capture clock was fixed (spawn 0.6246 → 0.6602, route_cantina 0.7279 → 0.7381 …) | `sithAICmd_LookForTarget` recovered (round 210: handler 0x50aa80, the acquisition chain is `sithAI_FirstThingInView`'s horizontal+vertical FOV cone → `sithAI_CheckSightThing`'s range−radius/facing/collision test, with an awareness event of strength 3.0 on acquisition), and the port's scan now uses the class's own view cone (round 211: `Ai::sees` in the stand-in instead of `range <= sight && clear`; the new headless test fails on the old condition and passes now). Still approximated: one `fov` number instead of the engine's separate horizontal/vertical limits, the thing origin instead of the model-insert eye point, no target-radius term, and no `sithAI_CanDetectSightThing` re-detect for a lost target; the class layout is recovered (round 214: defaults `maxstep 0.5`, `sightdist 20`, `heardist 10`, `accuracy 0.5`, `fov` stored as `0.5·fov`'s trig, and `wakeupdist` is a key this port keeps but never reads) — and `sithThing_UpdateMove`'s angular branch for the turn itself |
| non-player thing gravity | **ported for every body the engine gives it (round 266)**: a thing starts with its template's `physflags=` and `mass=` (the engine copies both; `spawn_at`/`fire_with_spread`/`explode` set the flags `0` before), and the mover applies the level's gravity when the mass (`+0x204`) is non-zero **and** `physflags & 0x1` is set — with no type test, because the engine has none. That covers the `_debris` family (`0x201`; `0x40000` halves it) and the **actors** (`_actor` ships `physflags=0x4a4f, mass=150`). An actor within `GetThingHeight * 1.1` of the floor it stands over holds its authored height (the attach `sithThing_Initialize` makes with `FindFloor(thing, 1)`), and one that walks off a ledge falls to the sphere contact. The fall stops on the highest floor plane **or solid-thing top** under the body across `sectors_around`, accepting only surfaces at or under where the step started so a lip it fell past is not a floor | `--things` drops a `CreateThing`'d `shrapnel_1` chip over a real sector centre: it falls **0.10** to a resting plane with velocity 0 and a sector still around it; with the gravity arm disabled the chip reports `falls 0.00` and the check fails. Unit check `an_actor_off_its_floor_falls_to_the_contact_and_stops` (falls from 0.5 to the contact, a massless body floats, a body inside the creation reach stands). `--soak-all` 35/35 clean before this round | the stop is still a plane query rather than the engine's swept `SearchForSurfaceCollisions`, `_debris` still rests with its origin on the plane (`shrp_1.3do` insert `[0,0,0]`, so the two agree), and a script-`AttachThingToSurface` body still does not follow its surface |
| player walking | **Resolved by issue #10:** the base stays the **measured 1.2 u/s** — the template derivation `maxthrust * 0.7 / (surfdrag + 0.2)` is 40% under retail's own walk traces (`walk_street90` 1.07-1.23, `walk5_spawn` ~1.2). The route trace's per-wall 0.88-0.92 is that 1.2 with the capture clock advancing ~0.75 s per wall second (console/dialog pauses); the replay used to scale its dt by `ROUTE_TIME_SCALE`, and issue #17 retired that fit in favour of the engine's own clock (see *route replay time scale* below). Historical: the base speed was **measured from retail**, not derived: the engine's `sithControl_PlayerMovement` thrust carries a `thing + 0x144` term no recovered template parser produces, so `maxthrust / surfdrag` = 0.667 was 40% under. `Rules::walk` is 1.2 u/s (the clean `walk_street90` leg measures 1.07-1.23), `Rules::speed` keeps the engine ratios (run 2.0, crouch 0.5, back 0.5, strafe 0.7, water 0.5) and plain forward runs by default (shift walks), as retail does | **`walk_street45` now matches retail**: 2.21 units over 2.4 s of held forward against retail's 2.20 (0.92 vs 0.92 u/s), 0 of 5 sector mismatches, 0.60-unit max delta (sample timing); `walk_street90`/`walk_street` stop at 3.265 = retail's 3.27, sector 155 | the `thing + 0x144` term is recovered and the derivation replaces the measured constant **Round 272 reads the formula:** `sithControl_PlayerMovement` (`0x4d8a00`) sets the acceleration to `(thing+0x144 + thing+0x148) × input axis` and then scales it by run 2.0 / crouch 0.5 / water 0.5 / strafe 0.7; both terms are thing floats (0x144 is serialized in the player's save tail beside health), but no recovered parser names either, so the port's `Rules::walk` stays the measured value. **Blocker found and narrowed (round 286)**: the value is not in a save at all. A retail record's entry is `u16 type` + ASCII template name + position + angles + **one** float (100.0 = the player's health), and nothing else — measured on the install's own `saves/autosave.jks` (`docs/formats.md`, "a GOG-shipped save's 0x1001 record is a BKSV list"). So recovering `thing + 0x144` needs the *live* thing, not a saved one: either a retail runtime read of the player thing, or the template/thrust derivation from `sithControl_PlayerMovement`'s own inputs. |
| route replay time scale | **retired (issue #17)**: the replay's `dt` carried a fitted `ROUTE_TIME_SCALE` (0.85), so the body advanced 0.85 s per wall second while every row claimed 1/60 s per tick — a capture-clock fit, not the engine's own clock. `RouteCursor::advance_engine_clock` now accumulates the same step the simulation systems were handed (`sithTime_Advance`, `0x4dd640`, for the pinned capture frame), the trace's `t_s` is that accumulated clock, and the comparator grades it as an identity, so a scaled body clock can no longer hide behind the position tolerances | the walk runs `sithControl_PlayerMovement` (`0x4d8a00`) / `sithPhysics_UpdatePlayerPhysics` (`0x4f6860`) on the engine's clock with no fit, and `route-gate.ps1` checks it per sample (velocity × engine time, leg boundaries only at the plan's `warp` rows, the retail prefix at the same instants) | — |
| per-thing sight approximation | `cull_sectors` (`src/main.rs`) decides a thing is `sighted` with a per-thing `sphere_in_frustum` test, standing in for `sithRender_RenderThing`'s (`0x4c8070`) per-surface clip: the engine sends `sighted` when the thing is actually drawn, so an off-screen or wall-hidden thing must not trigger a goal script. The route's 8t88 sighting (`01_endlevel.cog`) fires through the substitute | the route reaches `goal_bin100` 3 and `level_end` 1 at the tunnel, which is the scripted outcome; no capture isolates a thing that is inside the frustum but hidden | the engine's own per-triangle clip is ported and the sighting is emitted from the draw pass |
| first-person weapon sway | `jkPlayer_DrawPov`'s sway is drawn with the engine's own composition: `jkSetWaggle`'s three amplitudes (degrees) and its phase rate, the phase advanced by the distance the body moved (`thing + 0x264`, capped at 0.02 a frame), the angles scaled by speed over `maxvel` (`thing + 0x21c`), and the three built into **one** `rdMatrix_BuildRotate34` frame — column 1 is the yaw basis tilted by pitch, and `runtime::rotate_by_angles` already has those elements, so the quaternion comes from that matrix instead of a Bevy Euler order (round 267). What still differs: the `thing + 0x168` eye offset under the rotation is still zero. What writes it is read (Ghidra): the template's `eyeoffset=` (keyword `0x35`) fills the thing's three floats at `+0x168` through `sithActor_ParseArg` (`0x4ed7e0`, case `0x35`), every shipped level's `walkplayer` gives `(0/0/0.037)`, and the readers are `sithCamera_Update`'s first-person case (`rdMatrix_PreTranslate34(cam, thing + 0x168)`), `sithPlayerActions_Activate` and `jkPlayer_DrawPov:79`; the port's weapon frame does not add it | the formula is pinned by unit checks on the bryar's own firing waggle (`10.0 7.0 0.0`, rate 350): 10°/7° at full speed, phase +7° a frame at the 0.02 cap, and a full waggle moves an authored corner at most **0.011** level units. `the_sway_rotation_is_the_engines_build_rotate_matrix` pins all three columns of `rdMatrix_BuildRotate34`'s elements. The bryar's clip and model are measured by `--weapons` (`bryvpst1.key`, 13 frames; `bryv.3do`, 15 materials) | a QA-window frame pairs a swayed weapon at a known phase |
| AI chatter (`talk`, 198 classes) | **kept, named ceiling (spec #89, #95):** the handler is the engine's rule (`0x50be20` through the scheduler's registry; the mood pick rides the shipped `.snd` rows); the permanent deviation is the delivery pipe — the port's one-shot 2D request path with the actor's position stands in for the engine's mixer channels and 3D buffers, the same ceiling every script sound has, until the audio-mixer spec (stage 7). History: AI chatter (`talk`, 198 classes) | the handler's timing, chance and mood table are retail's (round 235), but the mood sound goes out through the port's **one-shot 2D request pipeline** with the actor's position for distance/facing attenuation — not the engine's mixer channels and 3D buffers, the same ceiling every script sound already has — and the handler's upstream one-shot bit is not modelled | `--sound` proves the data (5 of 5 mood events across 102 `.snd` classes; 72 of 73 `soundclass=` classes on level 1 archived, the 73rd a retail gap it prints); unit checks pin the interval/chance and all seven mood branches, and the tick check asserts the queued wav, its position and the interval | the mixer grows channel/3D-buffer management and the AI one-shot state is read from `sithAI.c`'s handler preconditions |
| `dodge` | **retired (spec #89, #95):** the invented `ai_dodge` cooldown is deleted; the gates are the engine's own (`fltArg[1]`, the clear moving bit `0x1`), the step is the full 3D `norm(attacker-self)*-step`, and the move lockout is `ai+0xa3 = now+1000`. History: `dodge` | both mechanical paths are ported (rounds 239–240) through the engine's own event dispatcher (round 241): the **damage** path and the **shot-passing** path (the player's `typeflags & 0x200000` projectile pre-sweep, the actor's own sight test of the shot, the random 45–90° sideways step). Its **event-2 branch is dead content** (round 357): event 2 is produced by the awareness sweep, but the arm at `0x50b5c1` wants the source to be a weapon thing (`[source+0xc] == 3`, `[source+0x10] == 1`), and every shipped record names the thing that made the noise — an actor or the player — never the bolt. The port walks both steps at the actor's own walk speed instead of `SetMoveThing(..., 2.5)`, and the five-unit pre-sweep uses the actor's `movesize` against the shot's line rather than the engine's full collision search | damage path: gate (walking bit `0x1`), step (`arg0`), direction and 1000 ms cooldown unit-checked; shot path: the shot's thingflags, the actor's sight/`sightdist`/AI-bit gates, the class step and the 90–135° sideways direction unit-checked; either call removed -> its checks fail | `SetMoveThing`'s speed parameter is carried by the port's AI walk, and the sweep uses the collision search instead of a line test |
| `sensedanger` | **retired with named remainders (spec #89, #95):** the invented scheduler chance roll is gone (the engine gate is `fltArg[1] != 0`, `_DAT_00523294` = 0.0 from the image) and the event-2 re-broadcast strength is the engine's 4.0; the two substitutions this row used to name are mapped (Ghidra, `0x50b9b0`): the gate's record is the **actor's own sector's** awareness record (`DAT_008553a8 + *(thing + 0x5c) * 100`, the thing's sector pointer at `+0x5c`; `+8` its kind-1 strength and `+0x5c` its kind-1 source), which is what the port reads, and the `ai_withdraw` insert stands for `0050ba5c`'s `ai->targetThing = source`, the slot `withdraw` (`0x50b150`) reads as the thing to back away from. History: `sensedanger` | both paths are ported: the **instinct-update path** (round 236: on sight, awake -> alert, `fear`, the 3.0 awareness burst, the player target) and the **damage path** (round 241, through `sithAI_EmitEvent`: `surprise` `0x57`, the attacker's parent as the target, `flags & !0x4 \| 0x800`, no awareness event). Its event-4 branch comes from the actor/player contact test, event 2 from the awareness sweep (round 356), and `0x400` is not in its `0x7` mask. The **event-2 arm is ported (round 357)** — hurt-but-unalerted, the sector's kind-1 source inside `heardist` through a clear line, the instinct's weight above the record's strength, then target + alert word + an 8.0 re-broadcast — with its `fear` row (mode `0x4f` in the retail sound-mode table at `0x54b408`, played through `sithSoundClass_PlayModeRandom` at `0050ba36`; the helper's two `0x2000000` tests, once read here as cloak rules, are its water rules and are ported in row 207). The one approximation left is the target refresh — `sithAI_sub_4EAD60`'s `CheckSightThing` state is the port's `sighted` test plus the last-seen slot | the awake-bit/alert-bit transition, the `fear` row, the player target and the **3.0** awareness burst are unit-checked; the damage path's `surprise` row, flag swap and attacker-as-target are unit-checked; gates removed -> the checks fail | `CheckSightThing`'s own state is modelled where it differs from the port's sight test |
| AI detection (`CanDetectSightThing`) | **retired (spec #89, #90/#91/#94):** the roll runs on the scheduler's armed passes, the scan consumes `sithAI_CheckSightThing` (`0x4eb090`: the model-insert eye, the twice-subtracted radius, the sideways-component cone), `sithAICmd_LookForTarget` (`0x50aa80`) owns acquisition, and branch B's decay wake re-arms a re-roll. History: AI detection (`CanDetectSightThing`) | the engine's detection **chance** is ported exactly from the `.rdata` constants (round 242: range falloff, awake bit, still/crouched physics targets, hidden flags), but the port rolls it only when an actor **first registers** the player and then keeps the deterministic line test, so an engaged target is never lost to a bad roll; the engine re-rolls on every target refresh. **The darkness term landed (round 314)**: the target's sector light (`AMBIENT LIGHT`) under 0.5 scales the chance by `light + 0.2`, unless the watcher's thingflags carry `0x2000000` — 67 % of the install's sectors bake below 0.5, so it is live across most rooms. **Round 317 closes its second gate too**: `thing + 0x2a8` bit 1 is the player's saber-on bit (`jkSaber_Draw`, `jkPlayer_DrawPov`), and a lit blade — like a target whose `thingflags` carry `0x4` — skips the falloff, darkness and pose terms, so a body holding a lit saber is noticed at any range | the whole chance curve is unit-checked against the retail constants, and acquisition is checked at a 0.2 roll over 200 ticks; gate removed -> the acquisition check fails | sector light is parsed and the roll moves to the refresh path, or a QA-window pair shows the port's acquisition timing matches retail at the recorded vantage |
| sector thrust arm | the engine gates the acceleration on the body's `mass != 0` as well as the `0x400000` physflag (round 237); the port's global thing loop now honours the flag, and `Runtime::step_player` applies the arm to the player's body (x/y through the walk direction, z through the vertical velocity) without the flag gate — the shipped player templates do not carry `0x400000`, so that half shows only if a script sets it | m5 soak `outside` 4 -> 0 with the flag gate; `a_thrust_sector_lifts_bodies_except_the_ones_flagged_against_it` | the physflags/mass pair is read off the thing (`+0x1d0`/`+0x204`) for every body, which is the same prerequisite as the gravity arm |
| particle clouds (`particle=` things) | the `PAR 1.0` clouds are loaded and **drawn** (round 244: one camera-facing `Sprite3d` quad per element at `element + INSERT OFFSET`, yaw-rotated, `SIZE` across, billboarded; `--par` probes all three shipped files). Closed: the shipped **`type=particle` templates** are generated and drawn (round 253), and both update arms are in (rounds 259–260). **Round 315 turns each element's offset by the thing's whole orientation** (`rdParticle_Draw` builds in the thing's frame; the old code used the yaw with the opposite sign), so pitch and roll now reach the drawn cloud. **Round 315 also ports the spin that turns it**: a template's `angvel=(pitch/yaw/roll)` now seeds `rot_vel` (twelve level-1 templates carry one, `fan1` among them), `ThingState::step` integrates it, and the renderer applies a spinning thing's whole pose each frame. Still open: `sithParticle_New`'s spawn path and the material's own effect state — `00teleport.mat` is **texture-less** (5 cels, 0 bitmaps), so the port draws the quads untextured while retail draws the material's effect | `--par` asserts each shipped cloud against `rdParticle_LoadEntry` (completeness, every element cel inside the material's cel count; `test.par`'s missing `test.mat` reported as a retail gap), `--audit` reports `par 3 3`, and the element-offset/yaw check is unit-tested | a QA-window frame shows the Force shield's cloud at a known pose, and the generated (`type=particle`) systems draw their elements |
| non-level-1 draw pairs | level 5's pair scores 0.2982 full-frame / 0.3648 world-band (round 103: the HUD band is *not* its problem) with a **verified pose**: the reference is a player-camera frame and, at the retail view size, the port's sweeps peak at the row's own pitch 1.12 (0.3054 vs ≤0.28 either side) and yaw 134.99 (0.3057 vs 0.23–0.26 for twelve other yaws), so the camera is not the gap. What is: a sharp 24-bit image against retail's blocky 16-bit one, animated water over half the frame, and renderer colour — layout-normalised SSIM (HUD strip cropped, blur, 234×112) is 0.5925 against 0.8344 for the known-good level-1 spawn pair. Level 2 was **mis-diagnosed** in round 101: its reference was not a cutscene but a player-camera frame the harness had cropped to a 1094×355 strip (the world-box detector's "lit" test could not see a dark plaza), and re-captured it reads 0.3359 / 0.3489 with the masked score above the full-frame one, as a coherent pair should | both pairs stay **ungraded**; level-1 thresholds hold 6/6 and the gated pairs pass the world-band check (0.69–0.80); `retail-capture.ps1 -ProbeBox` re-derives any retained raw frame's box | level 2 and level 5 alike: a metric that survives content/renderer differences on dark and sky-and-water vistas (edge or landmark based) |
| interaction triggers (retail side) | a door/switch fires only on the engine's own **use action**: `00_doorswitch.cog` opens on the `activated` message from **sender id 2** and `00_door.cog` on `activate`, while the `blocked` message is only ever sent by a *moving* thing whose animation is obstructed - so walking into a closed door can never trigger it. The profile binds ACTIVATE to DirectInput **0x102 (middle mouse)** plus VK 57 **Round 302 measured both ends**: the port now uses the engine's `moveSize + 0.1` reach (**0.16**). At `switch_cantina` (-4.75) and `switch_cantina2` (-4.29,-2.95) the port's use reaches nothing, which is retail's recorded `doorstatus 0` at both poses; at the new `switch_use` row (-4.29,-3.76, 0.12 from the plate) it sends `activated` to surface 2409 and cog 11 reads `doorstatus 2`. The retail *positive* is still unmeasured: the harness cannot drive the middle-click (see the progress log, round 302) | no retail trigger captured yet — **and the engine's own sweep explains why (round 271)**: `sithPlayerActions_Activate` (`0x4fc0a0`) sweeps from the eye and passes `moveSize - _DAT_00523200` as the radius, and `0x523200` is **-0.1**, i.e. **0.16 units** of reach for the player (round 302 corrected the earlier 0.265), so the recorded switch poses (~0.8–1.0 away) are out of range and `doorstatus 0` is correct behaviour. The port now uses that reach instead of its old 3.0. The exact switch poses are known (`--links` surface centroids: 2409/2403 at -4.29,-3.88/-3.62,-1.15; things 56/57 at -4.75/-4.45,-3.75), the middle-click and `9` key are injected with the cursor inside the game window, and cog 11 stays `doorstatus 0` (`cogstatus11-middledclick-01narshadda.txt`); the port side is verified instead by the **`--door` gate**, which runs the whole chain on the level's own scripts (`Runtime::use_thing` -> `used` message -> `MoveToFrame`/`SetSectorAdjoins` -> `collide::Gates`): cog 0's piece reaches frame 1 after 3 s and **4 doorways the solver refused become passable** | synthetic mouse input reaches the switch (works with a retail-side trigger) or a keyboard-only trigger is found; retire the deviation then The 250 ms throttle (`DAT_008554bc + 0xfa <= clock`, stamped before the sweep even on a miss) is in the live path (round 273). Residual: the port's scan measures to a linked surface's **centre** where the engine's sweep touches the face anywhere. The AI's `opendoors` (`0x50abc0`: `sithPlayerActions_Activate` on the actor's own body while the moving bit `0x1` is set, re-armed a second on) runs that same action with the same reach, `moveSize + 0.1`. | **Round 304 scoped the sweep to the body's sector**, which the engine does: surface 2409 belongs to another room's surface slice (the port's own table, printed by `--use-live`: sector 249 against the player's 260), so retail's `doorstatus 0` at the plate is faithful and the port now reports `use: nothing linked within reach` at all three measured poses. The key->sweep->message->door chain is proved on the port side by the rewritten `--use-live`: standing 0.06 from the plate in its own room, E gives `activated surface 2409` and the cog reads `doorstatus 2 of numdoors 2`. 
| thing collision (solid models) | **the engine's own split is ported (#100)**: `check_sphere_thing_intersection` (`collide.rs`, `0x5080d0`) runs the `size=` sphere gate (`0x508540`) and then, for a `collide=3` thing, the geoset-0 mesh faces under the thing's matrix — an angled leaf is its faces, not a box; every other collidable thing is the sphere at `+0xb8` with radius `+0x30`, and the contact normal runs centre-to-contact (`0x5080d0:108-119`). `thing_contacts` admits in `0x4e8430`'s order (thingflag gates, `collide != 0`, `0x80002`, `0x2000` type 7, the `0x4e6d90` pair matrix). Round 124's template-radius revert measured the real culprit: sphere-testing the `collide=3` furniture the mesh arm now owns. Remainders: the `bVar14` mover-collide-3 reverse (the walker is `collide=1`, unreachable), and sight/shot segments, which still use the oriented box (`segment_thing`). #101 ports force exchange but searches still read frame-snapshot thing poses. | the re-anchored tests pin the shoulder arithmetic and the mesh leaf; `--walk`/route gates are the regression | `segment_thing` on the mesh, live target poses |
| slanted-floor sliding | **persistent velocity projection ported (#101)**: `sithPhysics_UpdateAttachedThingPhysics` (`0x4f7430:439–489`) removes the velocity component along the attach normal, snaps through the `0x52319c` epsilon, and uses that velocity to assemble the move. The seat hold remains a separate displacement (`0x4f7430:491–535`). The attached drag arm (`0x4f7430:180–208`, `sithPhysics_ApplyDrag` `0x4f5d50`) runs for non-player bodies (`Solids::apply_attached_drag`, spec #99) and for the player (`runtime::AttachedDrag` in `integrate_walk`, #166): attached and without thrust of its own, the body stops dead under `staticdrag × friction` where the floor holds more than 0.8 (`0x5231c8`) of it and the sector has no thrust, and a body `ApplyForce` pushed (physflag `0x8000`) takes one step without drag, integrated per step inside the sweep, and drops the flag; the walker had let a bolt's impulse coast. | the attached hold regression checks a slope with vertical velocity; the drag test checks the one-step `0x8000` skip, `surfdrag * friction` decay and static stop; `step_player_stops_a_standing_body_under_the_static_drag` holds the player's arm (a drift stops, a pushed body moves one step and drops the flag, the walk's thrust keeps it); the port's replay still uses the existing retail fixtures | thrust and orientation in `0x4f7430`; projection alone does not establish trace parity |
| cutscenes (camera + player lock) | **The premise is contradicted by measurement (round 173): the engine's control lock is the *video-cutscene* camera, not a `SetCurrentCamera` focus.** `sithControl_Update` (`decomp/004d6c70`) skips `stdControl_ReadControls` only while `DAT_0055d5d4` is set, which is the camera object `jkCutscene` installs; a `SetCameraFocus(slot, thing)` + `SetCurrentCamera(slot)` focus (level 14's shape) does **not** lock the controls. Measured: level **20**'s opening holds a script camera on thing 44 and retail's body walks **4.20 units**; level **21**'s holds one on thing 23 and retail walks **0.33**. The port suppresses input whenever a script camera is current, which is right for 14/7 by accident: their bodies are motionless for other reasons (14's Kyle is **prone** after the knockdown cutscene, 7's pin is its own mechanism, 10's has no camera verb at all). Removing the suppression was measured and reverted: `walk21` **passes** (0.34 vs retail 0.33, 0 sectors), `walk20` improves to 2.85/4.20 = **68 %** (3 sector mismatches), but `walk14` 5.21 vs 0.00 and `walk7` 2.54 vs 0.11 break their legs. Level 8 walks 0.96 and stops | the four measurements above; `walk14`/`walk7` are gate legs today (forced-pass by suppression) | **retired when the player-immobility state is ported** — the prone/knockdown body (level 14) and level 7's own pin — so the walker can drop the blanket suppression and levels 20/21 join the gate; the ledger row then becomes "player animation/knockdown state", not "script camera" |
| solid things are floors | **the engine's path is ported (#100, #102)**: `find_floor`'s `0x10 | 0x2000` thing search admits a thingflag-`0x40` type-7 thing and attaches to the selected mesh face whose rotated normal clears `z >= 0.6` (`0x4f5550`); a faceless thing record keeps the standing attach (`:79-82`). #102 replaced `elevator_floor` and the `set_template_floors` AABB table with the moving thing-face support (`0x4ce050`), carrying the rider by its parent-local offset. | the runtime slab test lands a body on the model's top face at the engine rest offset (`size + 0.005`, `0x4f6210`); the #102 moving-support tests | the parent's step is not yet truncated at a blocked rider (see the #102 resting-height row) |
| rank and force-point crediting | **retired (round 108)**: `jkMain_EndLevel` grants nothing. The port used to raise the rank (bin 20) by one and credit three stars (bin 16) per level, but retail's own saves prove the engine does not: level 1's load-time autosave and level 2's save (written after level 1 was finished and its tally shown) carry **no** `16`/`20` at all, and the decomp reaches `jkPlayer_SetRank`/`jkPlayer_FixStars` only from multiplayer's new-character screen — Ghidra confirms it: `jkPlayer_SetRank` (`0x4074e0`) has the one caller `0x41ccb0` (`GUI_S_MULTIPLAYER_CHARACTERS`, `RANK %d L`) and `jkPlayer_FixStars` (`0x406d50`) the one caller `0x419230`, the same screen — nothing writes the point bins | the port's level-2 carry now matches retail's `jkauto-02narshadda.jks` bin for bin (`tools/parity/carry-gate.ps1`): `1, 2, 11, 13, 42, 60, 63, 71=8, 73=10.5, 75=20, 99=2000, 100=1, 102=1` | — (`finish_level` still lands the end-of-level state and the tally still reads the rank and bin `0x10`; single-player force powers come from the episode table, not from rank) |
| thing activation | **corrected (issue #19)**: `sithOpenPostProcess` (`0x4c4880`) sends `created` (message 15) to every thing's class cog **at level load**, in thing order, after the `startup` broadcast and before it writes the load-time autosave. Round 107's sector-draw wake was the wrong reading of the same two saves: the level-1 save is written in that function before the 1 s `created:` timers fire (73 = 0), and level 2's is written after level 1 played (73 = 10.5). The gate now builds the class instances, sends `created`, ticks the timers and requires 10.5 | `--activation` prints 10.5; the carry gate's level-1 phase reads the same number from the written save | — |
| AI engagement at a data-derived vantage | **retired (spec #89, #96 — evidence round):** at the row's own vantage the port now fires zero bolts over 1800 frames, matching retail's static capture exactly; round 284's two `+ebow` bolts were a pre-#90 code state, and `sithAI_Create`'s `0x1004` dormancy (the engine's own seed, confirmed against the retail capture) holds the engagement idle. History: AI engagement at a data-derived vantage | **closed (round 284): the damage divergence no longer reproduces.** At the row's own pose (`--start 03katarn --warp --yaw-z -53`, the vantage it recorded) the port fires **two** `+ebow` bolts and lands **zero** hits — `BK_FIRE_TRACE` lists both (`owner 237` yaw -91.4 pitch 12.3, `owner 245` yaw -0.4 pitch 28.3) and `BK_HIT_TRACE` prints no `hit: the player` line in 300 frames or in 1800 (8 s, 30 s). Both bolts run into the spawn fence geometry, which is the same reason retail's HUD reads 100/50: at this vantage neither engine damages the player. The round-209 reading (shields 100 -> 97 within 2.5 s) required a different code state and is retired | the damage comparison this row existed for, both sides measured at one pose | retail exposes no shot counter (`aistatus` gives instinct masks/modes only), so **shot counts** stay uncomparable — only damage is, and that now agrees |

| `forcepowers` on non-player actors | **ported (round 252)**: the class line's three `(range, chance, cooldown)` triples select ability 1–3 from one `rand/32768` draw, and the actor's own scripts get `user0` with `(victim id, ability)` through the same thing-message path `sithCog_ThingSendMessageEx` uses. What still differs: the message is queued on every instance bound to the thing (the engine's two slots plus mask subscribers), and whether a power actually happens depends on the shipped `darkjedi_*.cog`'s own `okay`/health gates — `yun`'s `user0` returns until `07_Rahnlines.cog` sends `user1` | `forcepowers_queues_user0_on_the_actors_script` and the class-line rule test; a live level-7 run still needs the level's own script hand-off | a level-7 capture at the arena where Yun's `user0` visibly fires, or the AI-side gate when `--level` can be driven through a probe |
| `saberfighting` on non-player actors | **ported (round 252)**: the 500 ms clock, `fltArg[0]` chance, the four `(range, damage, cooldown)` entries walked in order, AI flag `0x400`, puppet mode and `DAMAGE_SABER` damage. Unrecovered: `jkSaber_Enable`'s argument order (the port does not call it), the `PlayModeFirst` sound id (`entry + 0x47`) and track fade, and the target-typeflag `0x202` saber-lock branch; the port also skips the puppet mode's visual clip | `saberfighting_hurts_the_target_and_honours_the_cooldown`; the handler's disassembly pins the ranges/damage/cooldowns against `yun.ai`/`sariss.ai` | the saber engine (`jkSaber.c` swing arcs) lands, or a retail frame at a dark Jedi duel pins the animation/sound |
| head/aim joints | **ported (round 263)**: `sithActor_SetHeadPYR` (`0x4ed280`) stores the head pitch and applies it to `k_neck`/`k_head`; `sithAI_SetLookFrame` clamps by the template's `minheadpitch`/`maxheadpitch`. The port stores `ThingState::head_pitch` (the AI elevation, clamped), and `model_mesh_posed_aim` post-multiplies the node's local pitch at 0.5× (neck) and 0.3× (head), while the body mesh uses yaw only. | `a_head_pitch_turns_the_node_about_its_local_x` and the AI elevation test path | a frame at a target above/below the body, or the `--ai` run with a raised target |
| AI events 2/4/0x200 | **retired with a dead-bit note (spec #89, #90):** events 2, 4, 0x100 and 0x800 are emitted where the engine emits them, through the transliterated `sithAI_EmitEvent` (`0x4e9f80`) with the registry masks and the 0x1000 one-shot latch; `0x200` is **dead mask content** — the engine never produces it either, so it is not emitted. History: AI events 2/4/0x200 | **event 2 and event 4 are produced now; `0x200` is not**: round 356 read the trigger for event 2 out of the disassembly around `0x4f2c05` — the per-frame function at `0x4f2b60` bumps its tick counter (`DAT_008553b4`), every `ProcessEvent` call stamps its sector slot with it, and then the level's thing table is walked: a thing whose sector's slot carries the current stamp gets `sithAI_EmitEvent(thing, 2, 0)`. `transmit_awareness` now raises that event (once per thing per tick, which is what clears the `0x1000` one-shot latch); round 264 raises event 4 from the actor/player contact test, which unblocks `specialattack`. `0x200` (`0x4ed203`) has **no reachable producer**: round 356 traced it into a helper installed at `0x848600` (`0x4e6f05`, next to the per-thing-type callbacks at `0x847f38`), and no code reads `0x848600` by address, so the call is dead in this build — which is why `jump`'s `0x200` arm stays dead content | the sweep is disassembly-evidenced (`0x4f2b60`..`0x4f2c19`, `test dword ptr [eax], 0x202`, `mov eax, [eax+0x5c]`, the `cmp dword ptr [edx + 4*ecx], eax` stamp compare, then `push 0; push 2; push esi; call 0x4e9f80`); the unit check `the_awareness_sweep_re_arms_the_one_shot_dodge_latch` asserts the latch gate, the clear and the once-per-tick guard |ness | the actor-collision sweep emits event 4 (and awareness emits 2) at the engine's sites |
| generated `type=particle` clouds | **ported (round 253)**: `sithParticle_Initalize` (`0x4f1da0`) generates `count` elements from two uniform Euler angles (720° default spans) and a radius in `[minsize, range]`, with a random material cel when `typeflags & 4`; the port feeds them through the same `template_particle` draw path a `.par` cloud uses. **Both update arms are ported** (grow round 259, cel cycling round 260: `scale += maxthrust*dt`, per-element cel probability). What differs: the per-element material effect state beyond a keyed bitmap is not modelled, the cloud's `angvel` spin is the thing's angular velocity, which round 315 now seeds from the template and integrates, and the element RNG is a local LCG rather than the engine's global stream | `par::tests::a_generated_cloud_fills_its_authored_radius`; level 1's loader now reports **24** generated clouds, and `--audit`/`--soak-all` stay clean | the update arms land (`sithParticle_Update`) and a frame at a known explosion age pins the drawn cels/scale |
| first-person viewmodel framing | **re-fitted round 279 on a rendered frame, HUD off**: `jkPlayer_DrawPov` (`0x4051e0`) is `view * pretranslate(-eye) * sway` then `rdThing_Draw`, and `rdThing_SetModel3` zeroes the per-joint offsets, so the engine applies no hidden model offset or scale. What the port got wrong was placing the authored box at the eye: `bryv.3do`'s own geometry spans z -0.062..**+0.010**, so the camera sat *inside* the arm and gun and the near plane sliced a slab out of the model — the weapon covered 11.9 % of the lower view band against retail's 4.0 % (`BK_NO_HUD=1`, level 1 `spawn_pose`, both sides in the 1170x730 box retail's fullscreen crop shows, weapon isolated by armed-vs-`__none__`). `VIEW_BASE` now carries z -0.03, which clears the eye plane (nearest vertex -0.092) and lands the mask at 2.5 %, bottom-anchored. `BK_VIEW`/`BK_VIEW_SCALE` remain for measurement; the mount clip (`BK_POV_CLIP=1`) matches retail's arm silhouette but still throws the gun out of frame, so the rest pose is what ships | the mount clip's rotations are reconciled with the joint-matrix convention so the drawn pose is the animated one, and a T3 pair pins it |
| AI walkability (`sithAI_CanWalk`) | **retired (spec #108, ticket #110):** `Runtime::sith_ai_can_walk` transliterates `0x4eb4b0`: `sithCollision_FindSectorInRadius` (`0x4e71b0`, `Solids::find_sector_in_radius`) to the point, then `sithCollision_SearchForCollisions` down from it for `GetThingHeight + maxstep` (class `+0x10`, 0.5 default) with a `moveSize × 0.25` sphere (`_DAT_0052306c`) and flags `0x2002`, excluding the mover; the first record answers through `0x4eb640` (`Solids::ai_can_walk_in_sector`): a surface with flag `8` is 0, any other is `2 - (flags & 1)`, a thing is 1 when its thing flags carry `0x40`, nothing is 0. The caller is the engine's: `sithAI_idk_msgarrived_target` tests `pos + vel × dt` only for an **attached** body (`attach_flags`, the physics attach state) and on 0 zeroes the velocity and emits `0x400`. The port's earlier "a solid thing's top is ground" and "ground under the body" approximations are gone | `the_ledge_reach_is_the_body_height_plus_maxstep` (a 0.4 drop answers 2, a 1.0 drop 0); `an_actor_at_a_ledge_refuses_the_step` (the push is zeroed and the order kept; the full floor keeps it); `a_blocked_actor_does_not_leap_onto_a_void` | — |
| thing-vs-thing collision | **ported (#100, #101)**: `sithCollision_SearchForThingCollisions` (`0x4e8430`) is the port's `thing_contacts`, admission order and all — search flags 8/`0x10` against thingflags `0x80`/`0x40`, `collide != 0`, `0x80002`, the `0x2000` type-7 gate, the `DAT_00847f38` pair matrix (`AddCollisionHandler` `0x4e6f40` mirrors asymmetric pairs, so (10,5) admits items), the `0x200` mutual exclusion, the weapon owner chain and the attach exclusion; the intersection is `0x5080d0` (see *thing collision (solid models)*). Actors are in the walker's list as `size=` spheres through the (10,2) cell: `LAB_004ed210`, read from the shipped image (#100), is `ThingCollisionHandler` (`0x4e8c50`, with `ApplyForce` push-back, #101) plus an AI bump event (`sithAI_EmitEvent` arg 4) for each side with an AI at `+0x278`, both ported. Since #110 an actor walks through its own physics sweep, so the `(2,10)` contact stops it and raises event 4 the engine's way; `ai_tick`'s overlap test and round 307's cylinder refusal are gone. A searcher that is not a physics body with mass — a path mover — pushes the physics body it hits along its own remaining move (`0x4e8c50:99-125`, `push_hit_body`): the push is the remaining move projected on the contact normal, times `0x52302c` (1.0001), taken along `-normal` through the body's own `MoveThing`; a body that cannot go the whole way takes `100 × (push − traveled)` as damage type 1 unless the mover is flagged `0x800`, and the mover's remaining move is spent either way. The `Gates::passable` shut-sector rule stays checked (round 314, `--adjoins`) | `--walk` legs, the pair-matrix unit tests, the #101 contact-response tests, `a_walker_is_stopped_by_a_standing_player_and_raises_event_4_once`, `a_path_mover_pushes_a_physics_body_and_crushes_it_when_pinned` | `bVar14`; the route and trace legs that meet frozen authored actors (#106) |
| AI projectile spawn (no `fireoffset`) | **retired (spec #89, #93):** the stand-in `body + forward*1.0` is gone — `sithAI_FireWeapon` (`0x4eba10`) fires from the engine's own point (`ai+0x82` = orient x `thing+0x17c`, the `fireoffset` included), the range gate is the radius-subtracted 3D eye distance between the engine's min/max, lead and lob are the engine's arithmetic, and the accuracy gate jitters only when the roll says so. History: AI projectile spawn (no `fireoffset`) | the engine spawns a projectile at the **weapon thing's** position (`sithWeapon_FireProjectile`, `0x4d5f20`: `param_5`, the offset, is compared against a sentinel — unset means "add nothing", else it is rotated by the weapon thing's orientation and added to the thing's own position), and a shipped weapon thing sits in the actor's hand. This build has no separate weapon thing, so the port stands in with `body + forward * 1.0, z + 0.1`. On level 3's spawn the body stands on a stair, so that point is inside the next riser: `BK_AI_TRACE` prints `ai: shot 345 pushed out at [-2.186,-5.214,-0.551] -> [-2.230,-5.175,-0.551] (sector 402)` and the bolt stops with `vel [0,0,0]` on its first frame. Bolt 351 then dies to `segment_blocked` at `[-0.980,-5.029,0.055]`, i.e. the thing step's position/segment tests against a **stale sector** (the `collide.rs` `step` simplification). Nine shots at 1.2-3.8 units over ten seconds produce **no player damage**, so the HUD reads full health exactly like retail's series — by accident, not by the engine's rule | `--hit` calibrates the current stand-in (`the bolt landed ... for 20`) and `--gates` is 0 of 66 with the chain green; the port's tuskens do fire (`ai: 237 fires PrimaryFire ... damage 20`) but nothing lands. Spawning at the shooter's own position (the engine's sentinel branch) was tried and **broke `--hit`**, because a 0.15-radius bolt born at a body's centre overlaps the floor | a separate weapon thing exists (so the sentinel branch has a real position to spawn at), or the thing step puts projectiles on the swept sector path |
| lateral step allowance | **retired (#77)**: the engine has no lateral step and the port now proves it has none — `move_thing_with` (`0x4e7950`, one transliteration) runs one sphere move whose only wall answer is the slide (`0x4e9090`). The `STEP_UP = moveSize + 0.01` four-way raised test this row named died with `move_body` (commit 4b72e61's face-top-edge rule survives only in `resolve_stepped`, the containment push-out, not the move) | `a_riser_blocks_a_body_below_its_top_and_passes_one_above_it`: a riser is a wall to a body whose span meets it and open air above its top edge; no retail leg isolates a single riser | none — the row retires with #77 |
| `sithCollision_CollideHurt` hard-landing charge | **inline branch ported (#101)**: `0x4e9090` charges on a fresh contact from pre-restitution inward speed with `(v - 2.5)^2 * 45 > 1.0` (`0x523034`, `0x523038`, `0x523014`). Surface handler `0x4e8b40` suppresses it when surface bit `0x80` is set; thing handler `0x4e8c50` does not suppress it and exchanges force first with live physics targets (`0x4f59b0`). The frame-end estimate is gone. | runtime surface-bit polarity and live thing force tests, including moving debris against debris in the same tick | attach-site `FallHurt` is separate (#102); the non-physics path mover push/crush branch (`0x4e8c50:99–125`) does not run through the separate path resolver |
| force point spending | the order a force-point spend applies its rules in (pool → rank ladder → side lockout) is inferred; the amounts, the ladder and the lockout are from the executable | `force.rs` unit checks on the shipped ladder and the lockout | the `jkGui` force screen's click handler is read, or a retail purchase pins the order |
| lighting | the port lights a world surface with `light_scale(baked vertex) * (1.0 + surface extra + scripted sector light + thing light)` — **fixed**: the factor's base is now the sector's own `AMBIENT LIGHT + EXTRA LIGHT` (`Runtime::sector_light_baked`, the value `sithRender_RenderSectors` passes to `rdCamera_SetAmbientLight`), still shaded through the colormap ramp. Level 2's 641 sectors average **0.523** ambient; with 1.0 as the base the spawn pair measured **33.0 vs 16.6 (1.99x)**, with the ambient base it measures **17.0 vs 16.6 (1.02x)**. Level 1 moved only 42.0 -> 40.5 (retail 48.9, ratio 0.83), so the remaining difference is not a constant factor now. The engine also adds per-surface light and dynamic thing light with a distance falloff (the port sums thing light per sector) and the sector ambient on the viewmodel camera; the engine adds per-surface light, dynamic thing light with a distance falloff (the port sums thing light per sector) and the sector ambient on the viewmodel camera | **First lit pair (round 297):** `level2_spawn` with a verified retail pose (booted through the `[Debug]` chooser) grades at **SSIM 0.3705, mean abs diff 23.8/255** — the geometry, tower lights and floor line match, retail's frame is much darker, and the port's HUD is in frame while retail's is not, so the number is an upper bound on the lighting error. `level_mat.rs` and `runtime::set_thing_light` name the inputs | a rendered pair at a lit surface (T3) with the shader taking sector/thing light | **Level 1 is not the same factor, and not a global one:** its 462 sectors average 0.543 ambient too, yet the spawn pair moved only 42.0 → 40.5 (retail 48.9, 0.83), so that view sits in a bright sector and the residual is a different term (sky, or the ambient's form in a lit room). The next step is a per-surface predicted-vs-rendered comparison on that view, not another global constant. 
| force-screen row gating | `hoverId` **is** the element `id` at `+0x04` and the executable screens are read; what no screen carries is the force screen's rows — `jkGuiForce_pElements` is a heap array the engine fills in `jkGuiForce_Startup`, so the port's "hide a power until it is found" rule lives in a unit test instead of the screen data | `menus::tests::force_rows_hide_until_they_are_found`; `--ui-visible` prints 0 shipped screens gated (the reason is on its output) | `jkGuiForce_Startup`'s array build is read and the rows gate from data |
| puppet clip timing | a scripted clip's start frame has no own epoch, the locomotion clip's units-to-frames constant is not recovered (the port normalises at the 0.5 u/s walk/run threshold and clamps ×0.5..×2), a thing track is found by a mesh-name test rather than the engine's root-track rule, and `RotatePivot` turns the body but not the arm (every shipped pivot is yaw) | the actor clip/state checks and `animate_actors` | `sithPuppet_UpdatePuppet`'s advance constant and `sithPuppet_UpdateThingMove`'s root-track rule are read, and a retail stride is measured. Since spec #108 the stride state reads the actor's physics velocity (`ThingState::vel`), as `sithPuppet_UpdateThingMove` does; `walk_vel` is gone. **Round 272 reads the advance:** `sithPuppet_UpdatePuppet` (`0x4e3de0`) advances the locomotion track by the dominant velocity's magnitude `× dt × 280` — `0x522fbc` is 280.0 and the sign test at `0x522fb8` is 0.0, so it is the absolute value — and `sithPuppet_UpdateThingMove` (`0x4e4380`) returns that dominant component and picks the mode (walk under 0.5 u/s, run at or over it; 1.0 for a player thing). The remaining unknown is the key struct's `+0x34` unit, which the advance accumulator wraps on: without it 280 cannot be applied to the port's 15 fps frame law. |
| surface culling (world and models) | **World surfaces are fixed.** They were drawn **double-sided** (`StandardMaterial { cull_mode: None }`) because the data's winding was not guaranteed consistent — `--winding` shows 91233 surface normals point into their room and 966 of 87377 wind against their own normal. The engine's own rule (`sithRender_RenderSectors` `0x4c6c40`: a surface draws only when the eye is on its plane's positive side) holds now: the level's materials cull back faces in both renderers, and `Batch::push_polygon` winds each polygon to the **stored** normal, which reverses those 966 and leaves every other face as it was. A water surface's translucent underside is what showed the need: drawn from both sides, the pond's opaque top face covered it from below. Model back faces are culled too (`cull_mode: Back`, with the `.3do` two-sided bit drawn both ways); no T3 pair holds that at a model interior | `--winding` over all 35 levels (the counts above); no retail pair isolates a hidden back face. **Round 279 measured the engine's own rule**: a fragment test on the interpolated world normal was provably live (inverted, it changes 66.5 % of level 2's spawn frame and 76.1 % of level 5's) but inert in the correct direction (0.07 % of level 5's pixels; A/B on the seven verified poses moves SSIM by at most 0.0011), and was reverted because the mesh shipped the **Newell normal from vertex winding**. With the triangles wound to the stored normal, 38 vantages (the 14 recorded rows of `shots.tsv` and every level's spawn) were shot before and after: 32 identical, `level5_spawn` 15.29 %, `route_door` 3.67 %, four spawns under 1 %; the five gated image pairs are among the unchanged (progress log, "A shipped translucent face blends in the level's batches") | a T3 pair at a model interior holds |
| scrolling surfaces | **The stale bound is one frame now (round 341).** The scroll has its own epoch (`Runtime::scroll_epoch`), bumped every frame the level has a live scroll record (a `SlideWall` or sky record), and the renderer's scroll-only path re-lays **only the batches that contain a moving face** (`build_world`'s filtered build, gated on the key's full surface list so a mixed batch is never half-patched). The offset was up to 66 ms stale at 15 Hz; static batches are no longer touched at all. `--scroll` asserts the scroll epoch moved and `surface_epoch` did not | `--scroll` (the epoch split), plus a spawn capture after the change (`--shot`); the engine's per-vertex shader channel would only save the rebuild itself, not the correctness | a per-vertex scroll channel exists in the port's shader |
| thing attachment (record + following) | `update_attachments` is one level deep and resolves in index order, and the record the engine keeps (`attach_flags`, `attachedSurface`, the surface-info snapshot, scroll-velocity transfer, `entered`/`exited` on a COG_LINKED surface) is missing; nothing follows a surface's motion | no check; no shipped script attaches a thing to a thing that is itself attached | the record is ported and `sithPhysics_UpdateAttachedThingPhysics` moves a script-attached body with its surface |
| weapon auto-select | the bin→template mapping is the engine's own rule first (a type-3 template that names the bin in its `inv=`, which every shipped weapon carries); a name-hint list is the fallback for a level whose templates omit it. The **auto-switch** ranks by `damage=` because `sithWeapon_AutoSelect`'s `AUTOSELECT` query cannot be made from the runtime: the cog VMs live in the message-delivery systems, not on `Runtime` (the item cogs themselves are instantiated now, `load_item_cogs`) | the `inv=` mapping is tried first and `--weapons` starts a weapon's script; `auto_select_weapon` is unit-checked on the damage ranking and tie rule | the VMs are reachable from the runtime (or the auto-select moves into the delivery path), or `weaponData` is recovered |
| cog link filtering | the port carries the link **id** (what `GetSenderId` returns) and, since #44, the engine's message *mask*: `Runtime::link_hears` lets a link hear a message only when its `mask=` has the sender's type bit, or bit 0 when there is no sender, at both dispatch sites. **Sector links carry the engine's own gate (round 296):** `sithThing_EnterSector` (`0x4cd2c0`) messages only a `SITH_SECTOR_COGLINKED` sector (`flags & 0x04`) and only a thing whose flags carry none of `0x80100`, and `Runtime::sector_messages` applies both — without it, `06_endpart1.cog`'s goal sequence ran from a walk spawn that merely stood in the room and ended level `06abarons` mid-capture. `runtime::tests::sector_messages_only_reach_a_cog_linked_sector_and_a_watched_body`, which pins the sector gate and the thing-flag exclusion, and `a_sector_link_hears_only_the_types_in_its_mask` | the level's triggers still fire | |
| cog nested `sleep` | `sleep`/`waitformessage` **do** suspend and resume a label across frames (`cog::Vm::call_verb` handles them before the runtime, `Vm::resume`/`resume_sleeping_labels`, gated by `--sleep`), and `setpulse`/`settimer` are per-cog clocks. **Closed (round 295):** `Vm::resume` now carries the *statement path* (`Vm::path`: statement index plus `if`/`else` arm per level) and `Vm::run_path` re-enters at the exact statement, so a `sleep` inside an `if` continues with the statement after the wait instead of re-running the branch prefix. A `sleep` inside a loop still resumes at the loop statement — deliberately: the loop's condition and step belong to the statement, and a mid-body re-entry would have to replay them; `run_path` truncates the descent there. | `--sleep` pins top-level suspension and resumption (and fails when the suspension is removed); `cog::tests::a_sleep_inside_a_branch_resumes_after_the_wait` pins the nested case — it fails under the old top-level-index record ("the branch prefix ran twice") and passes with the path | the VM keeps a statement stack per suspended label and a script with a `sleep` inside an `if` resumes at the statement after the wait |
| map panel camera | **shipped (round 334)** through the engine's own camera: `jkGuiMap_Show`'s **90-degree horizontal fov / near 0.2 / far 10**, the eye 2 units behind and 0.3 above the body (the inverse of the shot's `translate(0,-2,0.3)`), the view axes **(right, forward, up)** fixed by `rdClip_Line3Project`'s division on the point's second float, per-edge near-plane clipping and a rect clip; `sithMap_Draw`'s facing cull and `sithMap_IsSurfaceDrawable`'s seam rule are unchanged | `--map-shot`: **11 765** in-panel ink pixels, 489 edges drawn, 2 109 surfaces culled facing away, 2 447 seams hidden, the marker at the projected body (`300, 239`), and a body moved 3 units draws 18 549 pixels instead | the arrows' 5-degree orbit (pitch clamped to +/-90) and the 0.1 D-pad pan, which need the screen's click routing The arrow **element ids are recovered too**: the two callbacks switch on `id - 0x9a` (4 cases: yaw +5 / -5, pitch -5 at the -90 clamp, pitch +5 at the +90 clamp) and `id - 0x66` (4 cases: `PostTranslate` `(+0.1,0,0)`, `(-0.1,0,0)`, `(0,0,-0.1)`, `(0,0,+0.1)`), so wiring is a table. `--map-orbit <pitch>,<yaw>` drives the same camera headlessly today (level 1 at `-40,30`: 16 968 ink px, 1 776 edges, 2 104 facing-culled, 999 seams; the PNG shows the room from above-behind). The map screen's controls are **half-wired, and the mismatch is now stated rather than implied**: `--ui-tables` gives its six hidden `type 1` elements the ids **100..105** (`{click 0x415b60}`, a handler absent from the 2,400-function set), while `MapCamera::arrow` carries `0x9a..0x9d` for the euler steps and `0x66..0x69` for the 0.1 pans — the recovered pan table (`rdMatrix_PostTranslate34` keyed `id - 0x66`) lands on ids 102..105, so those four are live and 100/101 have no assigned action. `Overlay.map` holds the camera, `activate` routes the ids, and `jkGuiMap_Show`'s reset on open is mirrored; `MapCamera::arrow` is unit-tested (5-degree steps, pitch held inside +/-90, 0.1 pans, ids outside the table ignored). **Retires when `0x415b60` is decompiled** (it is not in the recovered set) or a retail click read pins which two ids rotate. |
| frame-time clamp | `sithTime_Advance` (`0x4dd640`) clamps each frame's delta to **[10, 500] ms** (then scales it by `_DAT_00522f94` when the `0x400` slowmo bit is set) and accumulates game ms at `0x00836c14`. **Round 312:** the round-296 note below was wrong - `sim_dt` still capped at 0.1 s with no floor - and the clamp is now `engine_frame_dt` (`clamp(10, 500) ms`, unit-tested), so above 100 fps the port's clock runs faster than wall time exactly as retail's does; captures and gates stay pinned to 1/60 through `CaptureDt`/`BK_FIXED_DT`, so the change only reaches live play. The slowmo scaling (`0x400` bit) is still not applied, and it is unreachable from content: the bit's only writers are the `setdebugmodeflags` cog verbs, which no shipped script calls (the `--cog-check` sweep names every verb content uses). `_DAT_00522f94` is **0.2** (read from the image), recorded for whenever a debug path needs it | `--gates` 0 of 66, `--walk all` 0 in the void and the soak pass unchanged after the clamp; the clamp is inert under a capture (the step is pinned), so no parity number moves | the `0x400` slowmo scaling is applied on top of the clamp, or its absence is documented as a kept quirk | |
| item touch gates | **Closed (#100, #103):** the mirrored (10,5) pair dispatches `0x4fbe10` from `sithCollision_MoveThing` (`0x4e7950`) at the swept contact. Reach is `mover movesize + item size` (`0x5080d0`, `0x508540`), not a model height or overlap check. The handler checks player thingflag `0x100`, `HasLOS(item, player)` (`0x4e7500`), then `item+0x148 < game_ms` (`0x836c14`); it sends `touched` before setting `item+0x148 = game_ms + 500` and does not block travel. | Contact pose, shelf and low-ledge reach, LOS, and the strict re-touch deadline are covered by tests. The level 2 disc replay exercises its shipped `touched`/`taken` COG path. | Closed. |
| movement-path inventions (`resting_floor`, `prepare_body`, `finish_body`) | **retired (rounds 313-314, #77/#78)**: the mover is one `0x4e7950` transliteration and the floor finder one `0x4f5550` (two-pass search, the `0x4f7430` ±0.5·dt attach hold, `0x4f5900` routing). `prepare_body` is gone, `finish_body` is only the FindFloor tail callback, `resting_floor` survives as a probe, and the gravity-stop plane shortcut in the thing loop is gone (gravity bodies take the load-time creation attach, `sithThing_Initialize`'s `FindFloor(thing,1)`) | the walk sweep stays green with re-recorded rows carrying engine reasons (07yun 0.07, 10cargo 0.13, the sarris pair 2.74 — the `0x523198` 0.5·dt hold clamp); `walk6_spawn` is green (trace gate 9/9) and the retail prefix passes epsilon on every position — 2 sector-sample columns remain (tick 36 into 349 one sample late, tick 684 a doorway), recorded not tuned | none — the row retires with #78's merge; the 2 columns are a crossing-timing residue, decomposed in #78's handoff |
| placement inventions (`spawn_point`, `sector_for_body`, `standable`) | **retired (round 315, #80)**: the ring resolver and the `BK_SPAWN_RESOLVE` switch are deleted; the spawn path is the engine's own (`sithPlayer_NewPlayer` `0x4c8ec0` places the thing verbatim, warps go by recorded sector). `sector_for_body` and `standable` survive as probe code (`--floor-at`, the shaft-recovery walk output), named here so nobody mistakes them for the spawn path | the authored pose has been the default since #69; #66's wedge (03katarn's walkplayer stood on its own light-sliver's cap) cannot recur | none — the row retires with #80's merge |
| containment (`inside_sector_with_gates`) | **completed (round 311, #75)**: the test is the engine's own per-surface walk over the sector's `SURFACES` range — a `ContainPlane` per surface (outward normal, point, surfflags, adjoin row), counted at call time under `HAS_COLLISION` or an adjoin that allows movement, with the collidebox short-circuit and the 1e-5 snap; the mirrored-portal clause is gone | the unit tests over synthetic hulls; the walk sweep and all four chain routes exit 0 | none — the row retires with #75's merge |
| AI named remainders (spec #89, #108, #114) | the review round's named, measured deviations: `sithAI_Jump` (`0x4eacf0`) is ported (#160): the velocity is added only when `sithPuppet_PlayMode` (`0x4e47d0`) would answer a negative value, which is when the puppet has no `jump` row for its current block, the armed mode plus 3 in water (`thing+300+8`, `sithPuppet_SetArmedMode` `0x4e47a0`; the rows are read from the parsed `.pup` through `basedon=`, `Level::puppet_tables`); `sithPlayerActions_JumpWithVel` (`0x4fc270`) is ported (#165): a thing of type 2 or 10 whose typeflag word (`thing+0x130`) lacks `0x40000` gets `(0, 0, vel × jumpspeed)`, × 0.7 (`_DAT_00523204`) when crouched (`physflags & 0x10000`); a dry thing (`physflags & 0x100000` clear) must be attached (`thing+0x34`), hops, plays the jump row its floor's flags pick (`0x24` `jump`, `0x25` `jumpmetal` for `0x10000`, `0x26` `jumpwater` for `0x20000`/`0x40000`, `0x27` `jumpearth` for `0x80000`; the mode table `004e63e0:15-21` numbers from 1) and detaches; a jump from a thing or a thing face (`attach & 6`, `:55-63`) reads the stood-on thing's own flag word (`**(thing+0x58)`, the `thingflags=` arg `004cecb0:142`): `0x400000` plays `jumpmetal`, `0x800000` `jumpearth`, any other thing `jump`, as the landing row already did (`004ce050:86-96`), and the shipped walkable structures carry it (`crate6_1`, `crate6_2`, `xtank1a`: `thingflags=0x400448`); an underwater one hops and the flag clears; with a `jump` row `sithPuppet_PlayMode` answers a track and no velocity is added (it empties the idle track's slot, `puppet+0x1c`, and stamps the fidget clock; the row's own track is an ordinary one) — a key moves only a path mover (`sithPuppet_UpdatePuppet`, `004e3de0:95-125`), so the body dashes at 2.0 under the track — and the port plays it: the runtime publishes the track (`Runtime::mode_tracks`) and `animate_actors` plays the row once for its key's length in the actor's mode slot (13 of the 49 shipped puppets carry a row, `ry`, `ryfist`, `rystr` and `tk` among them; the row was watched in a window); every template's `puppet=` is parsed as the template is, placed or not (`sithThing_ParseThingArg` `0x4cecb0` through `sithAnimClass_LoadEntry` `0x4e50a0`), so a Cog-created actor finds its puppet as a placed one does; a row counts only when its key loaded, since `sithAnimClass_LoadPupEntry` (`0x4e5180:118`) writes a slot for a key the keyframe table already holds and a template's puppet is parsed once, after the keyfile section and the Cogs' keys: the level's setup drops the rows whose key is not loaded (`Runtime::drop_unloaded_puppet_rows`), so `PlayMode` (`0x4e47d0:19-20`, its -1 at `:40`) answers -1 for such a row for good and `sithAI_Jump` adds the velocity hop; `sithPuppet_PlayKey`'s own refusal (`rdPuppet_AddTrack` `0x43e780`: no free track among four, none finished and unlocked) is not modelled, the port having no track count; `sithAI_FireWeapon`'s lead is the engine's: a target that physics moves (`thing+0x10` is `moveType`, 1 — the player and a physics actor) with a nonzero `thing+0x1d4` velocity is led by all three components, and the player's velocity is the walker's, published onto its thing every step; the AI's target point is the engine's: `sithAI_sub_4EAD60` (`0x4ead60`) copies the target's `thing + 0xb8` and `sithAI_CheckSightThing` (`0x4eb090`) builds its line from that copy, so every AI read of a thing's position goes through `Runtime::ai_thing_pos`, which answers the local player's body, `PLAYER_EYE` below the pose the walker publishes (the door encounter lands 12 shots where it landed 9; #166); `sithAI_FireWeapon`'s first gates are ported (thing flags `0x202` and an actor with typeflag `0x80000` in an underwater sector, sector flag 2, refuse); `BlindFire` reaches `WeaponFire` directly (`00509b30:49`), so a blind shot runs past both and raises no awareness event (`004d44f0:13-16`, `param_5 == 0`; #161); `DAT_008ee66c & 0x80` is the `noaishots` console bit (`sithCommand_DebugMode` case 4), never set in play, and the port has no console for it. The per-instinct word exists now (`Runtime::ai_inst_word`, the `instinct + 8` slot `follow`/`listen`/`flee` keep state in). Since #114 four of the five movers are ported and order moves through `sithAI_SetMoveThing` only: `follow` (`0x5093f0`, all arms), `listen` (`0x50a6f0`; the near/cone gates read `_DAT_005232c8` = 1.0 and `_DAT_005232a0` = 0.5), `withdraw` (`0x50b150`) and `flee` (`0x50aeb0`), over the ported helpers `sithAI_sub_4EAF40` (`0x4eaf40`, the view refresh) and `sithAI_sub_4EB300` (`0x4eb300`, the reach test; its cone arm runs for `BlindFire`, the one caller that passes a limit). `circlestrafe` (`0x509890`) is ported (spec #116): the `ai+0x228..0x238` reads are the view block `sithAI_sub_4EAF40` itself writes (byte 0x228 = word 0x8a — the #114 search that found "no writer" compared byte offsets against the writer's word indices); the handler orbits the `AISetMoveThing` target by `fltArg[1]` degrees at `fltArg[2]` range, reach-gated, flipping its ±1 side when blocked. 24 shipped classes carry the line. `AISetMoveThing`'s target write (`ai+0x214`) is modelled (`Runtime::ai_move_thing`), and so are the engine's two other writers of that slot: `lookfortarget`'s find (`param_1[0x85] = param_1[0x74]`, `0x50aa80`) and `listen`'s (`0050a6f0`), so a sight-acquired actor refreshes its view and its `follow` runs. `follow`'s scheduler arm measures its rings on the reach distance `ai+0x234` (`005094d2-0050951e`): outside `fltArg[1]` the body walks in to that ring (its position plus the view direction scaled by `dist - fltArg[1]`), between `fltArg[1]` and `fltArg[0]` it stands, inside `fltArg[0]` it backs out to that ring by `fltArg[2]` or, when that is zero, by `fltArg[0]`; the port had read the body's own coordinates with the sign turned, and the arm had never run for a sight-acquired target. The door encounter reads 13 shots and 13 hits against retail's 13, every cadence interval within 250 ms and the settled health 22.0 against 22.3 (#166; one actor's yaw and the two other Ree-Yees' waking remain). The move arm's arrival runs `sithSoundClass_StopMode(thing, 5)` (`0x4e6ca0`): mode 5 is `moving`, the sixth name of the engine's sound-mode table, and the mixer drops the one-shots that mode started on the thing. The path movers carry the same modes (the retail table at `0x54b408`: 3 `startmove`, 4 `stopmove`, 5 `moving`): `sithTrackThing_MoveToFrame` (`0x4fa840`) plays `startmove` then `moving` first, `Arrivedidk` (`0x4faac0`) and `Stop` (`0x4fb5f0`) stop `moving` and play `stopmove`, and `PathMovePause`/`Resume` (`0x4fb650`, `0x4fb690`) stop and replay `moving` (`a_path_mover_plays_and_stops_its_moving_modes`). `sithAI_Create`'s `0x1004` seed is written before any Cog's `loading`/`startup`, so `01_initialry.cog`'s `AIClearMode(joery, 0x606)` lands on the seeded word and leaves the latch `0x1000`: the intro Ree-Yees no longer acquires at its first pass and blind-fires at 1.5 s. The scan and the fire arm read the mode word as `sithAI_InstinctUpdate` (`0x4e9e90`) does: `lookfortarget` runs under its accept word `0x204` (awake or engaged), only a class that carries `LookForTarget` acquires, and `PrimaryFire`/`BlindFire`/`TurretFire` fire only under their own accept and reject words (`2`; `2`/`0xc00`; `2`/`0x800`), so the script's `AISetMode(joery, 0x4)` switches the Ry back on exactly where the engine's `lookfortarget` runs again, and a bare `AISetMode(enemy, 0x200)` engages without searching (`00_aipatrol`'s `0x202` is the word that fires). `BlindFire` (`0x509b30`) is ported as a scheduled instinct on its own clock (`sith_ai_cmd_blind_fire`, run from the instinct pass under its own words, independently of `PrimaryFire`'s clock and first-shot delay): the chance is `fltArg[1]` (a miss, or the lob's lockout still running, re-arms 1 000 ms), the reach test receives `fltArg[3]` as its cone limit and the weapon's move size as its sweep radius for the remembered point within 10 units, the shot needs `fltArg[4] <= dist`, and the direction scatters by `fltArg[5] / dist` straight into `WeaponFire` (`sithAI_FireWeapon`'s bit 8 skips its readiness, range, facing and deferral gates, as the engine's direct call does; its port bit `0x100` skips the first two refusals too), with no accuracy or facing gate; the next call is armed at `now + fltArg[0]` before the reach test, so a refused reach test waits for it, and the third number selects the weapon (1 the second). `sithAI_sub_4EAD60` (`0x4ead60`) is one function, run where the engine runs it: in the scan, in `sensedanger`, in `turretfire` and first in every fire attempt. A clear line copies the target's position to `ai+0x1f8` and the time to `ai+0x81`, the point the blind shot aims at; a clear line whose stored code was not visible rolls `sithAI_CanDetectSightThing` (`0x4ec140`), on the sight test's own distance, on every refresh and answers 3 when it fails, so the first clear refresh needs no roll and a target that comes back is rolled until it passes (the player is type 10, in the roll's own list). `PrimaryFire`'s first arm is ported: a target flagged `0x202` ends the fight before any roll, with the `flee` sound and the victory track (`0x25`, recorded) when a shot was owed, the burst counter back at `fltArg[8]` and the word `(flags & !0x622) | 4`. Its event-`0x100` arm is ported (`sithPuppet_SetArmedMode` with the engaged bit, and an engaged actor's burst restarted at `fltArg[8]` with its next call `intArg[5]` ms out), and the scan's find raises that event as `lookfortarget` returning 1 does; `sithPuppet_New` zeroes the armed mode, so `animate_actors` starts a thing unarmed until the arm or a script's `SetArmedMode` says otherwise. A shot with the counter non-zero spends it and calls again in `intArg[9]`; a shot that finds it zero is the burst's last and waits out the delay, so a burst is `fltArg[8] + 1` shots. The failed attempt is ported: the burst restarts, the body turns toward the target when it is out of the cone (`sithAI_CheckSightThing` code 2) or toward a physics target's place half a second on in sight, `0x400` goes with no line (code 3), and the handler calls again in 250 ms. A fired shot sets no look frame: the handler's setter call is the failure path's only (`0x509e40:88`), so the body keeps the frame it had (#181). `sithAI_CheckSightThing` carries the engine's water rules (`004eb101-004eb13c`, ahead of the range and the cone): thing flag `0x2000000` is "in water" (`sithThing_EnterWater`, `0x4cd370`), a dry looker cannot see a target in water unless the target moves by physics (`thing + 0x10`, the `move=` word) and stands on an underwater floor (physflag `0x100000`, which `sithPhysics_FindFloor` `0x4f5550` sets), and a looker in water cannot see a dry target; the ledger's `sensedanger` row called them cloak rules. Held by `check_sight_thing_refuses_across_the_water_line`. Its line test is the engine's collision sweep (`004eb264-004eb2d8`): `sithCollision_FindSectorInRadius` from the looker's body to the eye, then `SearchForCollisions(sector, looker, eye, dir, dist, 0, 0x102)` and its pop loop, where the target's own volume answers visible, a surface and a thing of type 2 or 7 answer no line and every other thing is looked past. That retires the `segment_blocked` + `segment_thing` stand-ins, which read only the collider's near-vertical walls from the far room's face and stopped at any registered thing's bounds box or size cylinder; `segment_thing` is deleted. The eye is the engine's too: `sithAI_sub_4EAD60` (`0x4ead60`) casts from `ai + 0x208`, the fire point `pos + orient · (thing + 0x17c)` — the template's `fireoffset=`, which the shipped actor templates carry — and the port's `sith_ai_fire_point` is that point; its own eye, one radius and 0.01 above the body, had no engine source and `ai_eye` is deleted. Every other sight call in the engine starts at the bare position: `sithAI_sub_4EAF40`, `withdraw` (`0x50b1ca`, the class's sight distance, no cone) and `flee` (`0x50af7e`, whose range is the line's own first number). Held by `the_scan_casts_from_the_fire_point`. `sensedanger`'s event-2 arm (`0x50b9b0`) and `dodge`'s event-`0x1000` arm (`0x50b360`) run their line through `check_sight_thing` as the engine does (#184: `sensedanger_does_not_alert_to_a_source_behind_a_thing`, `a_shot_dodge_needs_a_clear_line_to_the_projectile`). The player's pre-sweep of `sithWeapon_WeaponFireProjectile` (`0x4d45a0`) is ported: `SearchForCollisions` from the projectile's sector for the lesser of 5.0 and speed x 3.0, flags 2, one pop, an event `0x1000` only on a type-2 thing (`sith_weapon_presweep_actor`; the shot-dodge tests hold speed x 3.0, not the 5.0 clamp). The arm's gate on two globals is settled: `DAT_008ee670` is the difficulty and `sith_weapon_presweep_runs` gates on it; `DAT_00832628` is `sithMulti`'s in-session word (set by `sithMulti_Startup` `0x4c9ae0` from `sithOpenMulti` `0x4c4a70`, by `sithMulti_CreatePlayer` `0x4c9fc0` and by `sithMulti_InitTick` `0x4ca140`, cleared by `sithMulti_Shutdown` `0x4c9cb0`), so it is 0 for a whole single-player game and the half needs no port. The `HasLOS` verb is the engine's `sithCollision_HasLOS` (`0x4e7500`; `haslos_answers_by_the_nearest_record`). `Runtime::ai_cleared` is gone: the AI save state is `AI07` without its set, and the harnesses steer an actor with the engine's words (the attach check with the `0x2000` sleep word, the `--ai` look probe with the awake bit clear) | `follow_holds_the_standoff_and_walks_the_last_known_position` (the find names the move target; a visible target is walked in to the 0.75 ring, one between the rings is held, one inside 0.5 is backed out), `listen_walks_to_a_heard_sound_on_a_passed_roll`, `withdraw_walks_away_and_ends_on_a_lost_target`, `flee_walks_on_its_events_and_expires_on_its_duration` (the target within the line's own sight range), `the_reach_test_answers_one_past_range_and_three_behind_a_wall` (its cone arm too: ahead passes, abreast and behind are code 2), `check_sight_thing_refuses_across_the_water_line`, `check_sight_thing_returns_the_engine_codes` (item, weapon and debris are looked past; an actor and a cog thing block; the looker's own body is skipped, the target's own volume is visible and a claimed wall blocks), `the_scan_casts_from_the_fire_point` (no `fireoffset=` scans from the body's origin; a raised muzzle's line crosses the rail), `a_searching_actor_acquires_the_player_on_its_first_clear_scan`, `the_first_clear_refresh_of_a_target_needs_no_roll`, `a_target_that_comes_back_into_view_is_rolled_on_every_refresh`, `an_engaged_actor_with_a_stale_record_still_reaches_its_shot`, `a_scanned_actor_still_turns_on_its_random_turn`, `an_actor_that_has_not_found_its_target_does_not_face_it`, `an_actor_whose_target_dies_stops_fighting`, `primaryfires_event_arm_draws_the_weapon_and_delays_the_first_shot`, `an_actor_that_acquires_draws_its_weapon_and_waits_out_its_first_shot`, `a_fired_shot_keeps_the_look_frame_the_body_had`, `an_engaged_actor_whose_target_left_its_cone_turns_to_face_it` (sight codes 1, 2 and 3), `a_burst_is_the_lines_count_plus_one_shots_at_its_interval`, `an_actor_that_cannot_shoot_underwater_holds_fire`, `an_arriving_actor_releases_its_moving_sound`, `a_leading_actor_aims_ahead_of_its_target` (a physics actor and the player are led, a path-moved target is not), `a_jump_adds_velocity_only_when_the_puppet_has_no_jump_row` (the row's track is published with a row and not without one; the gun block's row serves an armed actor and neither an unarmed one on land nor one in water), `jump_with_vel_runs_the_engines_type_typeflag_and_physics_gates` (a thing face's `jumpmetal` and `jumpearth` too), `a_blind_shot_fires_where_primary_fire_is_refused_underwater`, `static_template_class_cog_is_shared_across_level_things` (its `probe.cog` startup clears `0x4` and `AIGetMode` reads `0x1000` back; its fixture's unplaced template's puppet is parsed; a published `0x1b` puts `jump` in its actor's mode slot), `a_row_whose_key_did_not_load_is_no_row`, `a_script_that_clears_the_ai_modes_stops_acquiring_and_the_wake_mode_restores_it` (the clear lands on the seed, event 2 lifts the latch, `0x4` acquires and fires, `AIClearMode(0x2)` silences), `a_script_engaging_an_actor_waits_for_its_scan` (a bare `0x200` does not fire, `0x2` does); the encounter gate holds 0 failures with all of them live; `blindfire_runs_on_its_own_clock_under_its_own_words` (the shot under a waiting `PrimaryFire`, the shot's and a refused reach's clock at `fltArg[0]`, the `0x400` reject), `an_in_sight_fire_attempt_refreshes_the_remembered_position`, `the_ai_reads_the_players_body_not_its_eye`, `an_actor_that_lost_sight_fires_at_the_remembered_position` (through the handler), for which the windowed encounter gate was not re-run | the blind shot's own `0x2`/`0x200` refusals cannot be reached by a test, since `sithAI_Process` (`0x4e9e20`) skips such a thing at the tick seam first and the port's instinct pass has the same gate |
| world tick remainders (spec #108) | `sithUpdate` (`0x4c4c00`) and `sithThing_Update` (`0x4cc1e0`) run in the engine's order with each slot transliterated where the port has the state. `sithExplosion_Update` and `sithExplosion_MakeBlast` are ported (#156); the thing life clock (`lifeLeft`, `thing + 0x18`) is in engine milliseconds for explosions, particles, corpses, items and `SetLifeLeft`, counted down by the frame's whole milliseconds as `sithThing_Update` (`0x4cc1e0:24-29`) does (progress log, the thing life clock). `sithParticle_Initalize`, `sithParticle_Update` and `sithParticle_DestroyParticle` are ported for generated (`type=particle`) clouds: each particle thing owns its elements (`Runtime::particles`), drawn from the engine's `rand()` stream at creation and per update; `sithThing_Initialize` (`0x4cd100`) runs for the placed things in thing order (`Runtime::initialize_placed_things`: an explosion's roll, a cloud's generation, the thing's `create` row), as it does for a made one (`initialize_created_thing`): a thing with a sound class plays its `create` row (`sithSoundClass_PlayModeRandom(thing, 1)`, `004cd100:27-29`), which is an impact's or an explosion's sound (`+laserhit` carries `exp_laserhit.snd`, whose `create` is `ShotHit02.wav`), one row without a draw and several with a single draw (`004e6b70:25-33`); no shipped level places a particle or explosion thing. `sithWeapon_Update`'s impact and beam arms are ported. `sithPlayer_Update`'s pit arm runs in its own slot (`Runtime::sith_player_update`, from the walker's recorded fall `Runtime::player_fall`) and `sithPlayer_KillPlayer` is ported: the arm flags the fall (`0x400000`, `0x200`) and the next update kills, since the palette fade it counts down (`effect + 0x24`) is 0 with no caller of `stdPalEffects_SetFade` (progress log, the pit-fall arm), and the view's cameras are the engine's table: the pit arm points camera 1, the external one, at the player and makes it current (`sithCamera_SetCameraFocus`/`sithCamera_SetCurrentCamera`, `004c89d0:84-86`), `sithActor_KillActor` leaves camera 4, the death camera (`0x40`), current for the local player (`004ecfe0:44-45`), and `sithPlayer_NewPlayer` on a restore points cameras 0 and 1 at the player again and makes the cycle camera current (`004c8ec0:22-25`). The death camera is `sithCamera_Update`'s `0x40` case: its eye `_DAT_00522df0` (0.2) along the normalized `DAT_005490a0` = (0, 1, 1) from the body, looking back down that line (yaw 180, pitched 45 degrees down), pulled back toward the body by `sithCamera_SearchSectorInRadius` (`death_camera_pose`); The external camera draws the player's thing as the toggle does. `jkPlayer_DrawPov` (`004051e0:28-29`) and the reticle of `jkHud_Draw` (`00407c10:222`) read `Runtime::pov_camera`, so the weapon, the blade and the reticle draw from camera 0 alone; the force target's marker is drawn (`jkHud_Draw` `00407c10:246-273`: `rdPrimit3_GetScreenCoord`'s (`0x446f60`) place of `jkSetTarget`'s thing, three circles of 18 chords (`rdPrimit2_DrawClippedCircle`, `0x446d10`) whose radii are `sin(t * 200deg) * 20`, the clock and the clock a tenth and a fifth behind, in `jkSetTargetColors`' entries; `force_target_follows_camera` runs before `refresh_overlay`, and `rdClip_Point3`'s far gate is not modelled); `sithCamera_CycleCamera` (`0x4c54d0`) is the V toggle, replayed for a rig that boots or changes level in third person. The player's body draws there: `rdModel3_DrawMesh` (`0x446110`) keeps a face by its authored normal, never by its winding, and `ky.3do's` faces wind against their normals, so `model_mesh_posed_with` winds each face to agree with its authored normal (`a_face_wound_against_its_authored_normal_is_drawn_by_the_normal`). The player's death and restore are ported for single player: `sithPlayer_PlayerKilledAction` (`0x4c9150`) writes the physflags `(physflags & !0x900) | 0x11`, marks the player dead (`0x200`), clears typeflag `0x2000`, zeroes the velocity and the angular velocity, tells the current weapon's Cog `deactivated` (`sithWeapon_SyncPuppet`, `0x4d6320`: a weapon bin with a Cog, while a mode is selected, with that mode as the sender reference), sends `killed` to its activated bins' Cogs and arms the 3 000 ms prompt; the control handler's dead arm (`0x4d8882`) then prints `PRESS_ACTIVATE_TO_RESTART`/`_RESTORE` and restores on the activate or fire key, and `KillPlayer` (`0x4c91e0`) writes the same words and sync, then restores at once (`sithPhysics_ResetThingMovement`'s thrust and walk offsets stay in the walker's body, which a restore re-places with the level). A restore reads the last save (`DAT_008bbc80`), else the level's `_JKAUTO_` save, which level open (`sithOpenPostProcess`) and `AutoSaveGame` write. The shield bar is inventory bin 60, so saves and level changes carry it. The player's hit is `sithActor_DamageActor`'s (`0x4ecc90`) own path: `sithInventory_BroadcastMessage` (`0x4d24a0`) sends `damaged` (message 10) under mask `0x10` to the registered, available bins in ascending order (`f_absorb` 28, `f_protection` 29, `shields` 60) through `CogDispatch::broadcast`, each handler's `ReturnEx` being the next one's damage, an answer of zero ending the hit and the rest landing through the actor path (the subtraction, the tint, the kill under `_DAT_005230b8` = 1.0, the flinch, the hurt sound); the port's Rust copy of `item_shields.cog`'s arithmetic is gone and the shipped script runs, which `--die` holds to the door fixture's thirteen player bars. A hit the thing update lands on the player without a host — a weapon's, a fall's, a drowning's — waits for the tick's Cog host (`Runtime::pending_damage`, flushed once that thing's update, its motion or the player's step is done) and its encounter row is written when it lands. `sithThing_DamageThing` (`0x4cc7d0`) is one path, `Runtime::damage_thing`, for the verb, the weapon and explosion handlers and the port's own hits: a thing that is cog-linked (`0x400` without `0x100`) first hears `damaged` on each of its own Cogs (`sithCog_ThingSendMessageEx`, `0x4dfaf0`: the thing as `GetSenderRef()`, the sender as `GetSourceRef()` and -1 for none, the amount and the class as the two parameters, an answer that is not `COG_NO_ANSWER` replacing the amount, `Runtime::thing_damaged_round`), then takes its type's route, types 2 and 10 the actor path and 3 the weapon's fuse, any other type nothing; a script's `DamageThing(thing, damage, class, sender)` (`0x502430`: `sithThing_DamageThing(thing, sender or the thing itself, damage, class)` on a damage above zero) runs it through the host the VM has, a weapon's or an explosion's hit on a cog-linked thing inside a thing update waits with the player's for the tick's flush, an AI's saber or special attack (`sithAICmd_SpecialAttack`'s event-4 branch and `saberfighting`, `0040fd41-0040fd56`: `sithThing_DamageThing(player, actor, damage, DAMAGE_SABER)`) waits for the AI tick's, which flushes what an actor's pass dealt before the next one's (`ai_tick_with_dispatch`), and where no host is coming — outside a thing update or an AI tick, or in one whose caller gave no flush — it lands whole at once with `damaged` on the bus and the answer unheard; the port's after-the-fact refund of a handler's answer (`amend_damage`) is gone, as it gave health back after the scripts had seen the whole hit. `sithActor_DamageActor`'s event 1, its tenth and the kill's killer take the sender's index as it is, 0 the player's in a level (`004ecc90:27-35`, the killer `:50`), and `-1` is the null sender; the port had read 0 as the world's, so a hit of the player's raised no event 1 on the actor it struck and the player's saber named no attacker. The event's source is the hit's sender (`damage_tail` takes it from `damage_thing`), the bolt for a projectile: `dodge` steps away from where it lies (`0x50b360:26-45`) and `sensedanger` takes its parent (`0x50b9b0:39-46`), where the port passed the shooter to both. `IsInvActivated` answers the bin's bit. `sithPlayer_Update`'s tint and add-light decay are ported, with `AddDynamicAdd`. `sithRender_RenderThing` (`0x4c8070`) is ported: the first-draw `sighted` and AI-latch clear, the drawn frame (`thing + 0x120`) and the explosion flash into the add bytes; `sithActor_DestroyCorpse` and `sithItem_DestroyItem` give a thing drawn last frame 3 000 ms more. What counts as drawn is `sithRender_RenderThings`' clip for a thing: a visible sector and its render type's sphere in the frustum (`rdClip_SphereInFrustrum`, `004c7be0`; `thing_clip_radius`), a model's `RADIUS` (`model3 + 0x5c`), a sprite's the half-diagonal of its sheet's size (`rdSprite_NewEntry`, `0046ca20`), a particle cloud's its own (`rdParticle + 0x3c`: the `range=` times the grow scale); any other render type (a thing with no model, sprite or cloud) keeps the port's 1 unit, where the engine's loop goes on reading the previous thing's: that order is the drawn list's sectors, each thing list newest-entered first (`sithThing_EnterSector`, `0x4cd2c0`, pushes at the head), which the port neither keeps nor walks (`cull_sectors` filters by thing index), so the stale radius is not modelled; only the first-draw `sighted` and the drawn frame of such a thing read it. The software renderer's eight sprites a frame (`DAT_0082f4b4 < 8` while `DAT_00889ef8 == 0`, the 8-bit path of `rdOpen(0)`) is not ported either: the captures run the 16-bit path (`rdOpen(1)`), which lifts it. The item lifecycle is ported for single player: `TakeItem` (`0x505020`) calls `sithItem_SetItemTaken`, which destroys the item or, with typeflag 2, disables it (`0x80000`) for `respawn=` seconds; `sithItem_DestroyItem` then returns it to its `sithItem_Initialize` position and sector and sends `respawn`. The trigger and weapon selection are ported: `sithWeapon_ProcessWeaponControls` (`0x4d5830`) with its selection and fire keys, `SelectWeapon`, `AutoSelect`, `GetPriority`, `ActivateWeapon`, `DeactivateWeapon` and all three arms of `sithWeapon_UpdateActorWeaponState`; `autoselect` runs synchronously through `CogDispatch::send` and answers the handler's `ReturnEx`. `ActivateBin`, `DeactivateBin` and `sithInventory_SendFire` (`0x4d3020`, from `sithPlayer_Update`) are ported over the player's per-bin activation block (`Runtime::bin_fire`). The surface animations are `sithSurface`'s own records: `sithSurface_Alloc` (`0x4f0af0`), `sithSurface_StopAnim` (`0x4efa10`) and `sithSurface_Tick` (`0x4f0630`, `sithUpdate`'s slot) over 256 records (`Runtime::surface_anims`), a cel animation stepping `elapsed / step + 1` cels on the whole-millisecond clock and holding its last cel or wrapping under flag `1`, a light ramp walking `rate * dt` a tick and turning back under flag `1`; `SurfaceAnim`, `MaterialAnim`, `GetSurfaceAnim`, `StopSurfaceAnim`, `StopAnim(handle)`, `SurfaceLightAnim`, `ThingLight`/`SetThingLight`, `ThingLightAnim`, `SetSectorLight` and `GetThingLight` answer the record's handle (`index | 1 << 16`, where the engine has a load-time counter) by the engine's rules: a value of 0 changes nothing, a negative time sets a light at once and any other is a record, so a time of 0 lands the light the next tick; `SurfaceLightAnim` pushes nothing when it refuses, and a ramp towards a lower light is a ramp. A scrolling wall or sky is a record too: `sithSurface_SlideWall` (`0x4efb20`, `0x120000`) turns the verb's world vector (already scaled by `scale * 0.1`) by the surface's first edge and that edge's texture vertices into texels a second on the surface's own texture axes, at the width its flags say (`0x20` 160, `0x10` 640, `0x40` 40, else 320), keeps the vector, which `sithSurface_DetachThing` (`0x4f0a30`) answers as the carry of a body standing on the surface, and sets the surface's `0x800` flag; `sithSurface_SlideHorizonSky` (`0x4efff0`) makes the horizon sky's record (`0x900000`) or the ceiling sky's (`0x1100000`). The tick's scroll arm walks a surface's offset (`+0x3c`) or, through `sithSurface_ScrollSky` (`0x4f0bc0`), the one offset of a sky kind (`world + 0xe8`, `+0xf0`), and every sixteenth update frame takes `fmod` 1024 of it; `sithSurface_StopAnim` (`0x4efa10`) ends a wall's record by clearing the `0x800` flag. The renderer reads the runtime's offsets (`SurfaceLook::of(rt)`), so the port's `rate * time` scroll is gone. Held by `an_animated_surface_steps_on_the_clock_and_ends_on_its_last_cel`, `a_sector_light_fades_and_a_surface_light_ramps`, `slide_wall_turns_its_vector_into_texels_and_carries_a_body_along_it`, `slide_wall_turns_by_the_first_edge_and_scales_by_the_width_flags`, `slide_wall_without_a_vector_or_corners_answers_minus_one`, `the_sky_scrolls_by_its_records_and_the_offset_verbs_read_it` and `step_player_carries_a_body_on_a_scrolling_surface`. The weapon's contacts are the engine's handlers: a type-3 mover's sweep (`sithCollision_MoveThing`, `0x4e7950`) runs the thing handler (`0x4d48c0`) or the surface handler (`0x4d4e40`) - the `0x1000` fuse arm, the deflect and bounce arms through `sithCollision_CollideHurt` (`0x4e9090`) and its 1.9, an actor's or the player's block through `sithActor_thing_anim_blocked` (`0x4ed3f0`) with `error`, `fov` and `chance` from the template chain (`Runtime::template_block`), `sithThing_DamageThing` (`0x4cc7d0`) routing by type (a weapon is `sithWeapon_DamageWeapon`'s fuse, `0x4d4880`), the `fleshhit=`/`explode=` thing left at the contact (`Runtime::template_fleshhit`, `sith_weapon_create_effect`) under typeflag 8 or 4, the `0x800` and `0x80` sticks - and the handlers' answer is the engine's word (1 ends the record loop and carries the remainder on). A shot's muzzle is `FireProjectile`'s fourth argument (`sithWeapon_FireProjectile`, `004d5f20:40-52`): the zero vector leaves the shot at the shooter's position (`004d45a0:49-53`), any other is added to it through the shooter's orient, and the shot is born in the sector the muzzle lies in (`0x4e7950:156-185`); the port ignored the argument, so every scripted shot, each shipped weapon Cog's included (`cog_weap_bryar.cog:85` passes `'0.02 0.15 0.0'`), left from the unscripted fallback a unit ahead and 0.1 up. The port's impact scan (`Runtime::impacts`, the `projectile_hits` system, the cylinder test) and its rule that every non-debris projectile dies on its first surface are gone, so a weapon without typeflag `0x4` (`+grenade2`) waits for its `timer=` as the engine's does; `Runtime::hits` records the handlers' damage calls for `--hit`. The handlers' writes to a thing's two sizes are kept: typeflag `0x1000` zeroes the sphere another mover's search hits (`0x4d48c0:28`, `thing + 0x30`: the registry entry's radius) and typeflag `0x80` zeroes the weapon's own sweep radius (`thing + 0x2c`, `Runtime::move_size`: `0x4d48c0:133` on a thing, `0x4d4e40:89` on a face); the `0x800` attach to an actor or the player is the movement reset, the attach and the flags alone (`0x4d48c0:93-95`), where the port had run the `0x80` arm's `hithard` and re-aim for both arms, and the `0x80` thing arm no longer runs `sithCollision_HandleThingHitSurface` before its tail, which the engine's does not (`:125-139`); the local player's sphere joins a weapon's search from `sith_weapon_search_player`, since the port's registry has no entry for it. The search's owner chain is the engine's (`sithCollision_SearchForThingCollisions` `0x4e8430:79-88`): a type-3 side whose typeflags carry `0x1` and that has an owner skips a counterpart that shares its owner or is its own — the hit's half too, so the search records no contact between the walker and the weapon it fired, where `solid_contact` passed it through one step later; Both clauses compare serials, as `0x4e8430:84-89` does: the recorded owner serial (`+0x84`) against the counterpart's own (`+0x74`, `ThingSolid::signature` and `MoveState::signature`), so a reused slot is a stranger in the "is its own" clause too; the player's ad-hoc entry (`sith_weapon_search_player`), the live registry (`SolidShapes::place`) and the saber sparks carry theirs, which is what the audio gate checked (progress log, the serial clause); the registry lists a weapon's owner as its chain only under that flag (`SolidShapes::place`, `Runtime::register_collision_thing`), 27 of the 85 weapon template variants the shipped levels declare being without it (the debris, the sequencer charges and mine). Ported: the owner chains of `0x4e8430:79-88` run per side under the mover's own typeflag `0x1` (`MoveState::type_flags`), and "the same owner" needs the recorded serial (`+0x84`, `owner_signature`) to agree, so a reused owner slot is a stranger and debris meets its owner (`owner_chain_skips`; `the_owner_chain_excludes_a_weapons_own_side`, `a_fired_weapon_carries_its_owner_and_the_owners_signature`). Ported: the "is the counterpart itself" clause compares the mover's own serial against the hit's recorded owner (`0x4e8430:89`), and every runtime mover now carries its thing's serial and its recorded owner serial; a block (`sithActor_thing_anim_blocked`, `004ed3f0:108`) records the blocker's serial on the weapon it turns (`the_hits_chain_skips_the_mover_that_owns_the_weapon`). `solid_contact` passes the walker through every weapon contact, where the engine's handler goes on from a positive relative speed (`sithCollision_ThingCollisionHandler` `0x4e8c50:56-60`, then the damage at `0x4d48c0:82-87`). `sithSoundMixer_FreeThing` stops a freed thing's `PlaySoundThing` loops. `sithActor_DestroyActor` runs its closing `FindFloor` immediately when collision geometry is available. The actors' puppet input is the runtime's: `sithPuppet_UpdateThingMove` (`0x4e4380`) is ported as `sith_puppet_update_thing_move`, run per active thing from `sithThing_Update` after its track; it writes the stride (`Runtime::puppet_stride`: the engine's animation index and the speed it returns), the move mode (0 on land, 1 in water) and its `falling` sound arm (`sithSoundClass_PlayModeFirst`/`StopMode`, mode `0x36`, with typeflag `0x10000`). The app's `animate_actors` plays that stride, with `fire` and `hit` over it, and advances a row flagged `1` by `280 * |speed|` frames per second (`sithPuppet_UpdatePuppet`, `0x4e3de0`). `sithPuppet_UpdatePuppet`'s idle arm (`0x4e3de0:39-92`) is ported as `sith_puppet_idle_roll`: a thing physics moves on a `stand` stride with an empty mode slot rolls `rand()` once the clock is 30 000 ms past the fidget stamp (`_DAT_00522fc0`), which every change of stride entry writes; under 0.3 the block's `fidget` row (`0x21`) takes the slot for its key's length plus the 0.25 s fade of its `0x20` flag and stamps, from 0.3 under 0.6 `fidget2` (`0x22`) takes it without stamping, from 0.6 nothing. The rows come from the runtime's copy of the puppets' tables (`Level::puppet_tables`: `(template, block)` to the rows by animation index, through `basedon=`). `rdPuppet_AdvanceTrack` (`0x43eaa0`) is ported as `sith_puppet_update_tracks`: a track's clock starts at frame 0 (`rdPuppet_AddTrack` `0x43e780`), moves by the key's `fps`, holds, pauses or fades at the end by the row's `0x20`/`0x40`/`0x80` flags (the fade is a level from 1.0 dropping by the rate 4.0, so 0.25 s) or wraps by the `ROUND` of its laps, and hands the key's `SECTION: MARKERS` pairs (`rdKeyframe_LoadEntry` `0x44aca0`) to `LAB_004e4b10` as the clock passes their frame; messages 4 and 5 set and clear `jk_flags & 2`, 14 sets `0x40`. Held by `reads_the_markers_section`, `a_mode_row_hands_its_markers_over_as_the_track_passes_them`, `a_wrapping_track_hands_over_the_markers_the_step_passed`, `a_play_key_track_ends_on_its_last_frame_with_message_zero` and `an_end_pause_row_fades_out_in_a_quarter_second`. `jkSaber_UpdateCollision` (`0x40b860`) is ported as `jk_saber_update_collision`, run each tick by `jk_saber_update_length` (`0x40b6d0`) for the hilt node the puppet's `joints` block gives joint 3 (`Level::saber_nodes`, `sithAnimClass_LoadPupEntry` `0x4e5180`): a zero-radius ray from the posed hilt along the node's second orientation vector for `jkSaber_Enable`'s (`0x40bfc0`) reach, gated by the collision bit the markers raise and the record's active word; a surface takes the impact, a thing takes its sparks and `DamageThing(..., 0x10)`, and a `0x2000` actor blocks by its `error`/`fov` roll, playing `block`/`block2` and hearing `blocked`. The hilt follows the `PlayKey` track while one plays. The `saber_swing` stand-in is deleted. `PlayKey(thing, key, lo, flags)` reads its words as the verb `FUN_0040a620` does (the low hierarchy level, then the flags whose end status `sithPuppet_PlayKey` `0x4e48b0` derives), and marker 14's `0x40` empties the sweep's lists before its gates. The chain is held end to end by the `--saber` check. Held by `the_blade_sweeps_from_the_hilt_along_the_look_row_for_its_reach`, `a_wall_beyond_the_reach_a_cleared_bit_and_a_disabled_saber_sweep_nothing`, `an_actor_with_the_block_flag_blocks_or_takes_the_blow_by_its_roll`, `a_playing_body_key_poses_the_hilt_over_the_mode_row` and `the_saber_record_and_hilt_nodes_come_from_the_verbs_and_the_puppet`. which also answers `sithPuppet_PlayMode`'s slot for the jump row in the thing's block, the armed mode plus 3 in water, where the port read the move mode alone; `animate_actors` plays a fidget row through `mode_tracks`. 10 of the 49 shipped puppets carry a `fidget` row (`ky`, `ja`, `atst`, `m2`, `mn`, `s2`, `s3`, `st`, `w2`, `wm`), all flagged `0x20`; a puppet without one draws and stamps without a track. `sithPuppet_PlayMode` (`0x4e47d0`) is one helper, `sith_puppet_play_mode`, over the port's callers: the verb (`0x503680`, answering a handle or -1), `sithAI_Jump`, the deferred shot, the landing row, the victory row, the saber's pick, the use key's `activate` row and the kill's `death` row. Each stamps the clock and empties the slot, cutting a fidget; the row's own track is an ordinary one, and `animate_actors` still plays only the jump row through `mode_tracks`. `sithActor_DamageActor`'s flinch roll (`004ecc90:53-57`) is ported: a body with a puppet that survived the blow and is not its own attacker draws `rand()` and plays its `hit` row under `damage × 0.05` (`_DAT_005230c0`); the port flinched on every blow and drew nothing. `sithPuppet_UpdateThingMove` skips `sithPuppet_sub_4E4A20` (`0x4e4a20`) while the stride's table entry — block = armed mode + 3 × water, index — is the one it played, and that replays only when the entry's key id differs, one id per key file (`sithAnimClass_LoadPupEntry`, `0x4e5180`); the port's `changed` is that entry compare (`Runtime::puppet_idle`, which holds the entry and the fidget clock), gating the `falling` sound arm, where a block change with the index unchanged replays nothing, and `animate_actors` restarts a stride clip only on a key change (`clip_restarts`; it restarted on every state change before, so `ky.pup`'s water `walk` to `run`, both `kysbswim.key`, restarted the swim clip) and a state that starts its own track — a script's `PlayKey`, a draw or holster row, death — on entering it, whatever key it shares with the stride (`sithPuppet_PlayMode`, `PlayKey`). An actor's state table resolves each move mode's rows through `basedon=` (`Pup::rows_in_mode`, as `sithAnimClass_LoadPupEntry` copies a base mode's slots), so the gun- and saber-swim blocks (4 and 5) play the swim block's rows under their own `fire`; the table held a mode's declared rows alone, and the app's block-0 fallback gave those strides the land keys. The `WORLD THINGS` count is the fixed slot capacity: `sithThing_LoadPostProcess` (`0x4cce60`) seeds the free stack in descending order, `sithThing_CreateThingAtPos` (`0x4cd9e0`) pops it, and `sithThing_Update` skips a type-0 slot; the loader, the dynamic constructors, every per-index side table, rendering and the saves handle a reused slot. The next/previous weapon walk takes the engine's shape (#162): the outer loop (`004d5930`–`004d5a0e`) sends one extra `autoselect` query to the taken bin after a success, nothing is selected after a lap of `-1.0` answers, and the finders stop on `flags & 4`, `flags & 1` and the available bit (`sithInventory_FindNextTypeID` `0x4d1180`, `sithInventory_FindPreviousTypeID` `0x4d1220`; the flag word is the registered one, `sithInventory_RegisterType`'s `| 1`). Named, with a shortcut comment at its site: the inner loop (`004d5997`–`004d59f3`) stops after one lap of the stops, where the engine's loop has no counter, sentinel or wrap test and spins when every Cog answers -1.0 (a deliberate deviation: the shipped `none` bin 0 has no Cog, so a walk always ends there) | the #109/#111 unit tests (`a_timed_thing_is_destroyed_by_its_types_function`, the drowning and `removed` tests); `an_explosion_blasts_once_at_its_blasttime`, `a_rangeless_blast_only_throws_debris`, `a_particle_cloud_draws_the_engine_stream`, `a_made_thing_plays_its_create_row`, `placed_effects_draw_in_thing_order`, `the_pit_death_kills_without_damage`, `freeing_a_thing_stops_its_bound_loops`, `the_dynamic_add_caps_and_decays_by_rounded_bytes`, `the_trigger_activates_fires_on_its_rate_and_deactivates`, `the_target_marker_draws_each_circle_in_its_own_entry`, `the_marker_sits_where_the_thing_is_and_pulses_three_ways`, `a_held_force_target_reaches_the_hud_canvas`, `select_weapon_asks_the_cog_and_waits_for_the_mount`, `next_weapon_skips_bins_answering_minus_one`, `a_lap_of_minus_one_answers_selects_nothing`, `the_weapon_walk_skips_a_bin_without_the_engine_stop_flags`, `a_flash_explosion_adds_to_the_palette_once_by_distance`, `a_corpse_drawn_last_frame_waits_three_seconds`, `an_expiring_actor_rechecks_its_floor_before_movement`, `a_respawning_item_is_disabled_then_returns_home`, `an_activated_bin_fires_its_cog_on_its_delay_until_deactivated`, `a_player_hit_runs_the_item_cogs_damaged_handlers_in_bin_order`, `damage_thing_is_the_engines_damage_path`, `a_cog_linked_thing_waits_for_the_host_only_inside_a_flushed_update`, `an_ai_sabers_hit_waits_for_the_ticks_flush_and_lands_through_the_item_cogs`, `specialattack_event_four_damages_the_collided_player`, `a_bolts_hit_dodges_from_the_bolt_and_turns_on_its_shooter`, `the_hits_chain_skips_the_mover_that_owns_the_weapon`, `a_placed_weapons_owner_chain_follows_its_typeflag`, `a_stuck_weapon_sweeps_no_radius_and_a_fuse_cannot_be_hit`, `a_fast_bolt_is_swept_between_frames` and `a_falling_bolt_crossing_the_body_band_mid_step_hits` (through the handlers), `a_bolt_that_reaches_an_actor_damages_it_and_leaves_its_fleshhit_thing`, `a_bolt_that_reaches_a_wall_leaves_its_explode_thing`, `a_bolt_bounces_off_a_face_flagged_0x4000`, `a_grenade_waits_for_its_timer_instead_of_dying_on_a_surface`, `a_scripted_shot_leaves_from_its_offset_and_a_zero_offset_stays`, `a_dead_player_restores_the_level_autosave_on_the_activate_key` (the death camera before the restore, the cycle camera after), `a_killed_player_deactivates_its_weapon_cog`, `a_killed_player_leaves_the_death_camera_current_until_the_restore` (the pit arm's external camera, a trooper's death moving none), `the_pit_arm_flags_the_fall_then_kills_on_the_next_update`, `the_death_camera_sits_a_fifth_along_the_body_and_looks_back_down`, `a_thing_is_clipped_by_its_render_types_radius`, `a_puppet_thing_walks_runs_strafes_and_falls_by_its_own_frame`, `a_standing_puppet_fidgets_after_thirty_seconds`, `a_survivor_flinches_on_a_roll_of_the_damage`, `two_states_that_share_one_key_run_on`, `a_block_takes_the_rows_it_does_not_define_from_its_base`, `slot_pool_reuses_excluded_and_placed_slots_and_respects_capacity`, `slot_pool_reclamation_cleans_slot_state_and_keeps_world_links`, `slot_pool_snapshot_restores_order_types_and_fresh_serials`, `slot_pool_fire_and_explosion_reuse_freed_slots`; the battery and gates read the same as before each change (progress log, #109-#111) | each arm is ported when a test or level needs it |
| disabled thing tick gate (#118) | `sithThing_Update` (`0x4cc1e0`) processes lifetime first, then skips the remaining thing update when thing flag `0x80000` is set, including the player's motion callback | `disabled_things_keep_lifetime_but_skip_tick_and_player_motion` | none |
| weapon awareness cadence (#120) | `sithWeapon_Update` (`0x4d3530`) emits kind 2 from the flagged weapon at strength 2 every eighth world frame, staggered by thing index; special impact and beam arms return before this event. Both arms are ported (`sithWeapon_HandleImpact` `0x4d35e0`, `sithWeapon_sub_4D3920` `0x4d3920`). The awareness event queue is ported (#159): `sithAIAwareness_CreateTransmittingEvent` (`0x4f2a90`) appends to a 32-slot queue, `sithAIAwareness_ProcessEvent` (`0x4f2c30`) writes the per-sector block (reset on its first touch in a tick, a strict `<` replacement, the stored strength one opening behind the recursion guard), and the task (`0x4f2b60`, `sithEvent_Process`'s slot 3, run when strictly more than 1000 integer milliseconds passed) drains the queue, sweeps the actor table raising event 2 once per tick and clears the queue after the sweep; the immediate-delivery table and its eight-second fade are gone. The queue's producers are the engine's too (#164): the player's `FireProjectile` verb (`sithCog_FireProjectile` `0x4d5f20`) raises kind 1 at 4.0 at the shooter's position and sector, before the shot's own sound, and an AI's `sithWeapon_WeaponFire` call raises none (#168); a sound played on the player or a path mover (`thing+0x10 == 2`) through `sithSoundMixer_PlaySoundThing` (`0x4dba60`) raises kind 0 at its maximum radius × 0.6 — from the Cog verb only when its flags carry `0x80` (`004ff2b9`), from a class row unless its play flags carry `0x40`, `sithAI_FireWeapon`'s own class row included (#169; `BlindFire`'s `00509b30` and `turretfire`'s `0050a0f0` reach `WeaponFire` directly and play no row) — past the listener's cull, where a call without the loop flag (`0x1`) plays nothing, sound or event, while the listener is farther than the call's maximum radius (`004dba60:36-47`; the port's listener is the local player's thing, and with none nothing plays), and past the replay gate (`004dba60:49-55`, `thing+0x1bc`, `ThingState::sound_replay_until`): on a type 2 or 10 thing a `0x10000` call without `0x100` or `0x200` plays nothing while the engine clock is under the mark, and an accepted one sets the mark to the clock plus the sound's length (`sound+0x38`, `sithSound_Load` `004ef1d0:73-83` over `stdSound_ParseWav` `0x437770`; `runtime::wav_length_ms` reads each shipped wav at level setup), a mark `sithSoundClass_StopSound` clears (`004dd080:51-54`) from the kills (`sithActor_KillActor` `004ecfe0:20`, `sithPlayer_KillPlayer` `004c91e0:21`) and from any `sithSoundClass_StopMode` (`0x4e6ca0`) call on the player, and a restore clears too (a savegame carries no mark and the clock goes back to the save's time); `listen`'s instinct word is `max(word, strength)` (`0x50a6f0`, #170); `sithSoundClass_PlayModeEntry`'s `0x400`/`0x800` early return (`004e6cd0:21-31`) is ported over the channels the runtime times (`Runtime::sound_channels`, `sithSoundMixer_GetThingSoundIdx` `0x4dc750`): a row with `0x400` returns while its sound plays on any thing, one with `0x800` while it plays on the thing; a channel is kept when the mixer accepts the call, bound to the thing through `PlaySoundThing` and to none through `PlaySoundPos`, ends with the wav's length, and `StopSound(thing, 0)`, `StopMode` for its own mode and `FreeThing` (unbinding) release it; two shipped rows carry `0x800`, the probe droids' `activate` rows in `pb.snd` and `rs.snd`; and a thing made after load whose template declares a loaded `aiclass` gets `sithAI_Create`'s seeds (the control type `thing+0x14`, the mode word `0x1004`, the anchor and the look direction) through the one `sith_ai_create` a placed thing takes (#171) | `weapon_awareness_uses_staggered_projectile_ticks`, `an_impact_weapon_hits_the_first_thing_along_its_look_row`, `a_beam_lays_its_chain_up_to_the_hit`, `an_awareness_event_is_queued_not_delivered`, `the_awareness_queue_holds_32_events`, `a_sector_block_resets_on_its_first_touch_each_tick`, `an_event_crosses_an_adjoin_one_attenuation_behind`, `a_weaker_event_does_not_replace_a_stronger_one_in_the_same_tick`, `the_sweep_raises_event_2_once_per_tick`, `an_event_raised_during_the_sweep_is_discarded`, `the_awareness_task_runs_on_whole_milliseconds`, `fire_projectile_queues_a_kind_1_event_only_with_a_sound`, `an_actors_primary_fire_queues_no_awareness_event`, `a_thing_sound_raises_awareness_only_for_the_player_or_a_path_mover`, `a_thing_sound_without_flag_0x80_raises_no_event`, `a_sound_beyond_the_listeners_reach_raises_no_event`, `a_class_sound_is_an_event_at_its_max_radius_for_the_player_or_a_path_mover`, `a_class_sound_row_with_flag_0x40_raises_no_event`, `an_ai_fire_row_raises_the_class_seams_event_for_a_path_mover`, `a_shot_queues_its_named_sound_and_the_ai_fire_its_class_row`, `a_turret_fires_and_does_not_walk`, `listen_keeps_the_greater_strength_in_its_word`, `created_actor_starts_at_0x1004_and_aisetclass_keeps_the_mode_word`, `a_cog_created_actor_is_anchored_where_it_was_created`, `a_0x10000_sound_does_not_replay_inside_its_length`, `wav_length_reads_the_riff_header_as_sith_sound_load_does`, `a_restore_clears_the_replay_gate`, `a_0x800_row_does_not_restart_while_its_sound_plays_on_the_thing` | none; an unnamed shot that is not `sithAI_FireWeapon`'s own plays nothing, as in the engine (`queue_shot_sound`) |
| scripted input strength | **completed (round 312, #79)**: the control read and the movement assembly are transliterated (`stdControl_ReadControls` `0x42e560`, `sithControl_PlayerMovement` `0x4d8a00`, the key/axis helpers, `src/control.rs`); the replay, the keyboard and `BK_WALK_FORWARD` all drive that one path, magnitudes riding the engine's per-binding sensitivity | `walk6_spawn` went green through #78's seat (the ramp's stand-then-walk was the fixture's own samples); the retail prefix's positions pass epsilon, 2 sector-sample columns remain (see the movement-path row) | none — the row retires with #79's merge |

## `ponytail` sweep (Phase 0)

The 41 `ponytail:` markers the sweep started from, each with where its deviation lives (38 remain in
`src/` after the three stale notes were corrected). A marker is **covered** by a
ledger row above, **new** (a row this sweep added), **not a deviation** — a cost, a guard, or the
one-level-at-a-time architecture, none of which retail could observe — or **stale**, where the code

| marker | disposition |
|---|---|
| `collide.rs` solid thing = cylinder (template radius, eight radii tall) | covered — *thing collision (solid models)* |
| `collide.rs` `Gates::passable`: no thing-on-thing collision | **new** — *thing-vs-thing collision* |
| `collide.rs` `polygon_normal`: O(n²) per polygon at load | not a deviation — load-time cost |
| `collide.rs` adjoin sweep depth limit | not a deviation — sweep guard |
| `collide.rs` `move_body` four-way step test | **new** — *lateral step allowance* |
| `collide.rs` `move_body` rise-against-top-edge upgrade | **new** — *lateral step allowance* |
| `collide.rs` wall scan O(walls) per moving body per frame | not a deviation — cost |
| `force.rs` force-point spend order inferred | **new** — *force point spending* |
| `level_mat.rs` baked vertex-colour light level | **new** — *lighting* |
| `main.rs` `hoverId` force rows not in a screen | **new** — *force-screen row gating* |
| `main.rs` soak `outside` asserted at `<= 1`, `<= 2` on 19a | not a deviation — test scope; `--soak-all` now also fails a child that panicked (round 313) |
| `main.rs` `build_world` whole world re-batched per change | not a deviation — cost |
| `main.rs` `actors_follow_runtime` rebuilds the mesh asset | not a deviation — cost |
| `main.rs` `animate_actors` scripted clip has no own epoch | **new** — *puppet clip timing* |
| `main.rs` `animate_actors` units-to-frames constant | **new** — *puppet clip timing* |
| `main.rs` `locomotion_state` picks the stride from an averaged displacement | covered — *puppet clip timing* |
| `main.rs` `drop` sweeps `Sim::entities` every frame | not a deviation — cost |
| `main.rs` `draw_viewmodel` sector ambient on the viewmodel camera | **new** — *lighting* |
| `main.rs` `billboard_sprites` picks the first `Camera3d` | not a deviation — plumbing |
| `main.rs` `Batch::push_polygon` winds to the stored normal; the level's materials cull back faces | closed for the world — *surface culling (world and models)* keeps its model half |
| `palette.rs` tint pass, scripted channels through the wash quad | covered — *damage tint* |
| `runtime.rs` process-global insert table | not a deviation — one level at a time |
| `runtime.rs` `advance_surface_cels` re-batches every surface | not a deviation — cost |
| `runtime.rs` `bump_scroll_epoch` 15 Hz scroll offset | **new** — *scrolling surfaces* |
| `runtime.rs` `set_thing_light` per-surface distance falloff | **new** — *lighting* |
| `runtime.rs` `step` thing track by mesh-name test | **new** — *puppet clip timing* |
| `runtime.rs` `step` vertical stop is a plane query | covered — *non-player thing gravity* |
| `runtime.rs` `step` position/segment tests, not the swept search | covered — *thing collision (solid models)* |
| `runtime.rs` `step` `RotatePivot` yaw only | **new** — *puppet clip timing* |
| `runtime.rs` `update_attachments` one level deep | **new** — *thing attachment (record + following)* |
| `runtime.rs` `transmit_awareness` breadth guard | covered — *`sithAIAwareness` propagation* |
| `runtime.rs` `weapon_for_bin` name-hint fallback | **new** — *weapon auto-select* |
| `runtime.rs` weapon auto-switch by damage ranking | **new** — *weapon auto-select* |
| `runtime.rs` solid-thing floor rule | covered — *thing collision (solid models)*: the collider's `ThingSolid` list feeds `collide::resting_floor`, the one query the player, AI settle, actor grounding and gravity landing share |
| `runtime.rs` `sector_route` greedy note | **stale** — the tick uses `Collide::route` (breadth-first); the note described the one-hop `best_portal` helper |
| `runtime.rs` `use_bin` "nothing calls this from a key" | **stale** — the inventory strip calls it; note corrected in round 268 |
| `runtime.rs` `sleep`/`settimer` arm with a "no timer queue" note | **stale** — the cog VM handles all four names and suspends/resumes; the note is corrected in round 269 |
| `tex.rs` 64-cel / 64-bitmap cap | not a deviation — guard past the shipped maximum (13) |
| `tex.rs` one process-global light ramp | not a deviation — one level at a time |
| `ui.rs` map zoom/orbit instead of `jkGuiMap_viewMat` | **new** — *map panel camera* |

## Phases

> **Ordering (round 310, spec #72): mechanics before breadth.** The movement-parity program — the
> collision chain as one unit and the control read's key ramp, as the sub-issues of #72 spell out —
> precedes any further level-acceptance work. #28 (levels 2-5 spawn-to-exit) is closed into #7 for
> exactly that reason: its remaining legs had no retail fixtures, so their evidence would have been
> port-versus-port, and the movement class behind their blockers (#66 fixed, #70 open, the
> `walk6_spawn` leg, the route gate's retail prefix) is cheaper to kill once as a class. A fresh
> acceptance issue reopens the level legs after movement reaches T2, when they become cheap and
> retail-comparable.

### Phase 0 — Reset the definition (do first, small)

- **Done:** `tools/parity/` is committed, the staged retail build takes `warp` (the dev-command patch
  is applied to the scratch copy), and `pwsh -File tools/parity/compare.ps1 -Gate` scores every pair
  against `tools/parity/thresholds.tsv` and exits non-zero. The live `spawn` pair is **not** a single-frame
  threshold any more: a room of NPCs makes one frame a phase measurement, so it is gated by
  `tools/parity/series-gate.ps1` on retail's own 7.4 s series span, sampled at retail's **recorded**
  1204 ms settle (round 308; the port's animation is frozen, so the comparison is the world: port
  1.0000 vs retail's world-region 1.0000, and both animated curves print 0.9258 for context). The draw
  gate is 5 thresholds, 0 failures, the series gate 1 pair, 0 failures. The gate is verified in both directions:
  the pre-fix spawn frame fails at 0.2284, the fixed one passes at 0.62–0.65. The gate now covers six
  pairs: the three spawn rows and three level-1 route rows (0.72–0.74).
- **Partly done:** `--shot-at` now takes a pitch. Measured: level 1's rendered camera pitch is ~0 even
  though `coords` reports PYR pitch 1.04, and the retail `warp` cannot set pitch — so pairs request 0
  and a retail-side way to set view pitch is still unknown.
- **Done (round 103):** the HUD-masked metric. `compare.ps1` reports a **world-band SSIM** beside the
  full-frame number — the same SSIM over the world above the port's HUD band (bottom 22 % of the crop,
  dropped from both sides because retail's weapon and HUD corners are inside its raw frame too). It
  measures the HUD term at **0.07–0.09** of the level-1 pairs' score (spawn 0.6246 → 0.7128,
  route_cantina 0.7279 → 0.7877), shows `route_catwalk`/`route_door` barely moving (+0.04) so their gap
  is content, and `level2_spawn` *falling* (0.3041 → 0.2734) so its reference, not its HUD, is wrong.
  `thresholds.tsv` accepts an optional fourth column (world-band floor) for pairs whose HUD term
  dominates; no row uses it yet because none was rescued by the number.
- **Open:** the status table (next bullet), and a HUD-free capture is no longer needed.
- **Trimmed:** do not relabel every `roadmap.md`/`gaps.md` row. Keep one status table for the ten
  roadmap stages plus the deviation ledger, and correct the stale rows; the long prose stays appendix.
  The tier relabel below is the remaining piece.
- **Done (round 269):** the ten stages are tiered in *Where the ten stages stand* (below the tier
  definitions): 8 are T1, stage 2 and stage 9 reach **T2 (partial)** on retail-derived evidence. The
  overlapping summaries in `roadmap.md`, `gaps.md` §1–2 and `engineering.md` stay as the appendices that
  carry the evidence behind each cell, and each now points at the table instead of restating status.
- **Done (rounds 268–274):** the **deviation ledger** sweep. The 41 `ponytail:` markers the sweep
  started from are all assigned in the `ponytail sweep` section after the ledger — **38 remain** in
  `src/` after three stale notes were corrected. Of the 41: **7** are covered by an existing row,
  **19** became new rows (13 rows: thing-vs-thing collision, the lateral step allowance, force-point
  spending, lighting, force-screen row gating, puppet clip timing, surface culling, scrolling
  surfaces, thing attachment, weapon auto-select, cog link filtering, the map panel camera, and cog
  nested `sleep`), **12** are not deviations (load-time/per-frame cost, guards, or the
  one-level-at-a-time architecture), and **3 were stale** — `use_bin` (the inventory strip calls it),
  the `sleep`/`settimer` arm (the cog VM suspends and resumes), and `sector_route`'s greedy note (the
  tick routes breadth-first). Each stale note is corrected.
- Freeze: installer, site, new UI screens, version bumps. Releases pause until Phase 1 exits.

### Phase 0.5 — Retail trace v0 (unblocks Phase 1 steps 3–6)

> **Closed, and not to be extended by agents (2026-11-09).** This phase built the retail harness; its
> fixtures are now frozen regression data (Principle 1). Do not add capture modes, hooks or denser
> traces. The text below is the record of what was built.

**Exit criteria met (v0, rounds 100–213).** T3 always worked because a screenshot is a complete observation;
T2/T4 needed a replayable trace and pinned console formats, and both exist now: `port-trace.ps1` replays a
leg at a fixed 1/60 s step, the walk-trace gate replays 15 retail-derived legs, and the `cogstatus`/`aistatus`
formats are pinned (criterion 2) with the shipped capture fixtures behind them. "The same inputs produce the
same position/sector/health" is therefore measurable, and it is what Phase 1 steps 3–6 use. The criteria are
kept below with their evidence; the dense Frida hook (criterion 4) is still not needed.

Exit criteria:

1. **Done (v0).** A scripted walk on retail yields a parseable position + sector trace (poll `coords` on a
   fixed cadence, with `slowmo` if the console cannot keep up), and the format is documented. The format is
   in `tools/parity/README.md` §"Movement traces (Phase 0.5 trace v0)": retail writes
   `held_ms x y z sector yaw` per hold segment (held-key game time, because the console pauses the game),
   the port writes `tick t_s x y z sector vy health shields` per 1/60 s frame, and the fixtures are the
   committed `tools/parity/walktrace/*.tsv` legs that `trace-gate.ps1` replays (15 legs today).
2. **Done (v0).** The `cogstatus`/`aistatus` handlers are decompiled and their output formats pinned; one
   level's cog variables are captured through them. The `aistatus` side: usage is `aistatus <index>`,
   where the index is a position in the level's **AI actor list in thing-id order** (`0` is the first
   actor; bare `aistatus` dumps level-load timings instead, and a thing id is rejected). The dump is
   `AI Status dump for thing N (template)`, then `Class 'x.ai', Flags=0x…, Moods a/b/c, NextUpdate=n`,
   then one row per instinct in the **class `.ai` file's own line order** — verified by count (eleven
   lines in `ai\tuproddefault.ai` ↔ eleven rows for a `tuskan`) and by the registration defaults: mask and
   mode are the two bit words `sithAI_RegisterInstinct` stored (`sithAICmd_Startup` registers
   `lookfortarget` with 0x204, and row 1 — `LookForTarget` in that file — shows it). For a brown Tusken
   (`tuproddefault.ai`, fov 180, sightdist 5.0) the rows read: Jump `mask 0x604`, LookForTarget
   `mode 0x204`, Listen `mask 0x7`, PrimaryFire `mask 0x100 mode 2`, BlindFire `mode 2`, Follow
   `mask 0xe00 mode 2`, OpenDoors `mode 2`, ReturnHome `mask 0x900`, Retreat `mode 2`, Flee
   `mask 0xf05 mode 0x800`, Talk `mode 0xffff`. `Params` are the four per-instance numbers (the class
   defaults are 0 on an idle actor). The shipped class files themselves are readable without the game:
   `--asset ai\tuproddefault.ai` prints them (round 210).
3. **Done (v0).** `port-trace.ps1` replays a leg with `--warp` + `BK_WALK_FORWARD=1` at a fixed
   1/60 s step (capture-mode `--shot` pins `dt`) and writes one line per frame
   (`tick t_s x y z sector vy health shields`); `trace-compare.ps1` interpolates the port path to the
   retail sample times and reports per-sample `d_xy`/`d_z`, travel distance and the sector sequence,
   with `-Epsilon` turning it into a verdict. First leg (`walk_cantina`): start poses agree exactly;
   **z is 0.055 low** at every moving sample (the walking-settle gap, now measured against retail);
   xy diverges with distance - retail 2.17 units in 2.4 s (0.9 u/s) vs the port's 1.06 (0.44 u/s) -
   which names the next movement fix: the port's `maxthrust / surfdrag` walking speed is under
   retail's, and `walkplayer maxvel` 1.0 is the likely law.
4. If console polling cannot carry health/velocity, hook `sithThing_SetPositionAndOrient` and the
   damage function with Frida and capture a per-tick CSV; the hook script lives under `tools/parity/`.
5. **Port-side pose warp — done.** `--warp "x,y,z,yaw"` puts the *player* (not just the capture
   camera) at a recorded pose: the pose is the camera eye, the body goes one template eye offset
   below it, and the sector is re-derived from the position, so the room's `entered` links, AI sight
   and hazards react to a body the way they do in the retail reference. `port-capture.ps1` passes it
   for every numeric row; the port-derived sector matched retail's `coords` sector on all eight
   level-1 rows (339 ×3, 254, 137, 156, 175, 60). It did **not** unblock the two upper route rows:
   retail's red there is the engine's damage tint, not a scripted effect (see Phase 1 step 2). It did
   expose a combat bug on the way: live projectiles were *collected as weapon pickups*
   (`collect_items` took any weapon-type thing within a unit), so bolts heading for the player vanished
   and the player was immune to close-range fire. `is_pickup` now excludes any thing carrying damage,
   and the port's body takes hits at the door.

Do not start Phase 1 step 3 without this.

### Phase 1 — Level 1 vertical slice (the real work)

Ordered so each step is observable and unblocks the next. Each item ends with the engine functions it
was transliterated from (name and address) and a tier, not a checkbox.

> **Superseded where it asks for retail (2026-11-09).** The steps below were written under "retail is
> the oracle". Wherever one says a retail capture, pair, trace or run is "remaining", "next" or
> "needed", the work is instead: find the owning function in `decomp/`, transliterate it, test it from
> its arithmetic. The retail evidence already committed stays as a regression check.

1. **First frame — level 1 done.** The spawn pose is the level's recorded `walkplayer` pose
   (`sithPlayer_NewPlayer`, no floor re-seed), the eye offset is the template's 0.037 in level units,
   and an idle body stays attached to its floor instead of settling the 0.055 authored gap. Evidence:
   the `spawn` pair went 0.2284 → 0.62–0.65 SSIM (MAD 31.3 → 23.2), the equal of the warp-verified pairs,
   and `compare.ps1 -Gate` fails on the pre-fix frame. Remaining: the same spawn audit for the other
   levels, and the idle-only ceiling in the deviation ledger.
2. **The room as retail draws it — route set in place, draw fixes not started.** A first route set is
   captured: five level-1 `walkplayer` positions (cantina, three along the way up, the upper door) plus
   the three spawn rows. The player is warped to each pose, matching how retail's reference was taken.
   Three route pairs are gated at 0.72–0.74 SSIM; `route_catwalk`/`route_door` stay triage-only: their
   retail frames are red from **damage tint** (the body is being hurt where it stands — door health
   100 → 44 over the series). The tint's state is ported and tested; its world draw is not, because the
   palette multiply has to run after the camera's tone map (see the deviation ledger), and the catwalk
   pose also needs standing on a solid model. The renderer differences this step exists for — model
   back-face behaviour, transparency order, sky, distance light ramp, sprites — are still T1 and
   unfixed. Exit: the fixed pose set within threshold, including the two upper rows once the
   AI's engagement timing and the attachment state land.
3. **Movement.** Replace the unscoped sweep with the engine's sector-scoped collision; non-player
   thing physics (props, corpses, dropped items); step, slope and ledge behaviour. Exit: a recorded
   input script yields the same position/sector trace as retail, within a stated epsilon, across the
   level-1 route. *Partly done:* a **solid thing's model is a floor** now (the loader registers every
   solid template's model top and footprint from the model it draws, and a falling body lands on it at
   `top + radius` — level 1's catwalk no longer drops the body out of the level;
   `BK_WARP_TRACE`/`BK_WALK_TRACE` are the probes, and the box approximation is on the ledger).
   `sithPhysics_GetThingHeight` is a
   floor-search **reach** (`max(insert, moveSize + 0.005)`, then `× 1.1` for an attached body), not a
   resting height: the level's `walkplayer` placements sit 0.120114 above their floor, the player is
   created without a floor search (`sithPlayer_NewPlayer`, `0x4c8ec0`), and the body falls to the
   sphere contact `floor + radius` — retail's own `coords` at level 1's spawn goes −1.13 → −1.18 over
   the first second. The port applies that rule and has no idle attach at all (see the deviation
   ledger); **non-player thing physics now has gravity** (round 246): a created thing starts with its template's
   `physflags=` (`spawn_at`/`fire_with_spread`/`explode` all set `0` before), the mover applies the
   level's gravity to the `_debris` family's `0x201` bodies (`0x40000` halves it) and stops the fall on
   the highest floor plane under the body, which is the round-120 note's missing ground test — the
   `--things` gate drops a created chip and measures the fall, and `--soak-all` stays clean. **Actor
   gravity is in (round 266)**: the gravity arm is the engine's — mass (`+0x204`) plus
   `physflags & 0x1`, with no type test — and `_actor` ships `physflags=0x4a4f, mass=150`; an actor
   within `GetThingHeight * 1.1` of the floor it stands over is the attach `sithThing_Initialize`
   makes (`FindFloor(thing, 1)`) and holds its authored height, and one that walks off a ledge falls
   to the sphere contact. The AI now probes the step's **destination** (`sithAI_CanWalk`, round 276) and
   stops at a ledge instead of walking off one. Still owed: the engine's exact
   `SearchForSurfaceCollisions` sweep; **actor-vs-world collision** (the engine moves an actor's body
   through the same `MoveThing` the player uses, while the port's AI writes positions — routing a step
   through `move_body` risks freezing an actor the port's approximate thing cylinders consider
   overlapped, so it needs the QA window to measure); the attached-body offset
   (`sithPhysics_UpdateAttachedThingPhysics`) for script-attached bodies; the *walking* settle over a
   solid thing (`top + radius`); and the recorded trace itself.
4. **Interaction.** Doors, lifts, switches, pickups through cogs; thing parenting; timing (`Sleep`,
   pulses) at engine granularity. Exit: cog variable/state trace matches at each trigger. *Port side
   measured (round 257):* the cantina switch row at yaw -153.8, `BK_USE=1 --cogstatus-after 11` prints
   `use: activated surface 2403` and `doorstatus 2` — but that was the port's 3.0-unit reach. The engine's
   own activate sweep reaches `moveSize + 0.1` (**0.16** units; `0x4fc0a0`, constant `0x523200` = -0.1, round 302), so at
   that pose retail's `doorstatus 0` is **correct**, not a harness failure, and the port now uses the same
   reach — corrected to `moveSize + 0.1` = **0.16** in round 302 (`0x523200` is -0.1; the earlier reading
   added a second 0.1 sphere the call does not contain). Measured: retail `doorstatus 0` at `switch_cantina`
   (-4.75) and `switch_cantina2` (-4.29,-2.95), the port likewise at both; at the new `switch_use` row
   (-4.29,-3.76, 0.12 from the plate) the port activates surface 2409 and cog 11 reads **`doorstatus 2`**.
   The retail positive needs a middle-click the harness cannot deliver yet: `-Keys` now restores foreground
   and holds the button, and two clicks at 0.12 still left the door closed, so retail's use input is still
   open (a keyboard-rebound profile is the next route).
   **A movement trigger closes the step's exit instead (round 308).** `00_SecretAreas.cog` (placed cog 28)
   fires on `entered`, not on the use action, so no input has to be synthesised: `--sector-locate 28`
   gives its six sectors, and the harness row `tools/parity/interaction-shots.tsv`'s `secret_enter`
   warps retail into sector 243's centre (-6.40,-4.22,-0.72). Retail's console `cogstatus 28` then reads
   **`maxsecrets 6`, `flags 1`** - the link id `sithThing_EnterSector` passes as the sender id. The
   port's live run (`--warp` into that sector, `--cogstatus-after 28`) reads the same **6 and 1**, and
   the new `--secret` gate asserts both (`--- secret: maxsecrets 6, flags 1 ---`). The use action stays
   open; the step's "cog variable/state trace matches at each trigger" criterion is met for this trigger.
5. **Combat.** Weapon fire, hit detection, damage, AI sight and routing, puppet states. Exit: the same
   encounter plays out with matching health and kill order from the same script. *Partly done:* shots
   leave the shooter's own `fireoffset=` in level units (the port scaled it by ten, which put a
   Ree-Yees' muzzle 0.8 units ahead of a 0.07-radius body) and the `.ai` aim error jitters the aim
   vector the way `sithAI_RandomFireVector` does (the port used a yaw cone ±`error` right angles wide),
   both pinned by the `--muzzle` check and a unit test; projectiles are no longer collectable as
   pickups. Measured at level 1's door with the shot's owner traced: 6 hits on the body (72 damage in
   8 s, ~9 damage/s against retail's ~22) — all from one actor, while the rest of the room's fire lands
   on a Greedo standing in the lines. **Round 308** added the engine's projectile sweep
   (`shot_hits_swept`: the frame's own segment, unit-tested) and re-measured the same door capture:
   **19 shots, 1 hit**. The trace now names the blocker (`segment_blocked_at`), and ten of those shots
   die 0.07 units from the muzzle on `surfflags 0x4` walls. Reading `sithWeapon_WeaponFireProjectile`
   (`0x4d45a0`) settled it: the engine creates the projectile at the shooter's **body** and sweeps it
   to the muzzle, and the port now does that too - the guard fired zero times in the re-measure, so
   those walls sit just *beyond* the muzzle and the engine would stop the bolt on the same frame. The
   remaining gap is the AI's aim and positioning, measured, not the hit test or the spawn. `BK_AI_TRACE` shows only a handful of actors ever see the body
   there. So the damage rate is now the same order as retail's and the gap is AI acquisition and
   positioning, not a missing firing rule — the engine's `FirstThingInView` is the cog-verb snapshot
   behind force pull/grip (`firstthinginview` here), and a segment-clearance firing gate modelled on it
   was tried, cut the room to one shot in 6 s, and was reverted. `BK_AI_ROSTER` measures the room: 56
   armed actors within 8 units of the body at the door, all with an AI class and a clear line, most
   facing >100° away. Two engine-backed corrections followed: an actor with a target keeps its **aim**
   on it while walking (`sithActor_UpdateAimJoints`) instead of facing its walk heading, and the chase
   standoff is the class's `Follow` second argument (`rydefault` 0.75, `grdefault` 2.0) instead of a
   fixed 0.25 that crowded friends onto the body. The same 10 s door capture now fires **26 shots and
   lands 6 hits** (72 damage, ~7 damage/s against retail's ~15.6) where it had 8 shots and none, and
   the damage tint appears in the captured frame; the pair still scores 0.412 because retail's
   reference is far more saturated (r/g 2.0 at 10 s) and the doorway geometry dominates. The gated rows
   moved with it: `spawn_pose` 0.6296 → 0.6543, `route_cantina` 0.7315 → 0.7697, `route_street`
   0.7369 → 0.7574, `route_lower` 0.7229 → 0.7174, `spawn_yaw30` 0.6231 → 0.6117. Two body-size bugs at
   the projectile layer then fell out of chasing the same red: a bolt was resolved as a 0.4-radius body
   and stopped on doorway jambs (now its template `movesize`), and a hit used a 0.6-radius body so the
   crowd absorbed every shot (now `movesize`, the engine's own radius, with the model height). The door
   capture landed **6 real hits** and the catwalk took its first hit; the pair scores still waited on
   retail's saturated tint because the port's fire was bursty — the engagement rate was the remaining
   gap. Two AI mechanisms then closed most of it: `sithAIAwareness` (a side-mate's shot tells the others
   where the target is; flat radius and lifetime stand in for the un-recovered sector propagation, see
   the ledger) and `maxrotthrust / surfdrag` turning (23°/s for a Ree-Yees gunner, 60 for a human,
   instead of a snap — the instant turn is what made the port's fights faster than retail's). The door
   capture now fires 41–47 shots and lands **15 hits** in 10 s (≈165 damage, the body left at 29 health
   where retail's own HUD at ~10 s reads 56), and the gate run exposed a real bug: `AIFlee` was ignored
   by the "nothing to do" early return, so a fleeing actor that had lost the player stood still.
   **Door endpoint done (round 409).** The earlier retail HUD readings of 56 and then 44 were wrong: the
   settled `route_door-raw.png` reads **81 health / 0 shields**, not 44 health after 100 shields. Two
   uninstrumented 600-frame port captures both read **83 / 0** (10 hits, 119 raw damage before the
   engine's shield/health rounding). That closes this step's health endpoint for the posed, stationary
   door encounter. Per-hit timing and a route with player kills remain unmeasured; they are not claimed
   by this result.
*Progress (rounds 209–239).* Combat's AI side is now measured off the shipped `.ai` files rather than guessed. The
instinct registry is complete (25 registrations across `sithAICmd_Startup` and the JK-side startup; the four unnamed
entries resolved from the EXE's string data), and `--audit` tallies which names shipped content actually uses: **24**.
Of those, **22 of the 22 instincts shipped content can actually load** are implemented — `follow`, `lookfortarget`,
`primaryfire`, `opendoors`, `blindfire`, `returnhome`, `retreat`, `withdraw`, `circlestrafe`, `hitandrun`,
`randomturn`, `roam`, `turretfire`, `flee`, `listen`, `talk`, `sensedanger`, `dodge`, `lobfire`, `jump`, `forcepowers`
and `saberfighting` (22 handlers, but `randomturn`'s nine class files are named by no shipped content — round 243) —
with `sabermove` unused by any class and `crouch` likewise dead content. The last name is `specialattack` (24 classes),
whose damage branch is event-`4`-driven: event 4 **is** emitted by the engine's thing-collision callback
(`0x4ed24d`), but this build's actor walk emits no thing-vs-thing event, so the branch is filed with the
actor-collision work rather than as a missing handler. `forcepowers` and `saberfighting` closed in round 252 (the
force-cast is the engine's `user0` dispatch; the shipped `darkjedi_*.cog` owns the power itself). Each instinct landed
with a headless test and a measured before/after (suite 149 → **193**). Reading the handlers also corrected behaviour underneath
them: the view cone of `LookForTarget`, the engine's class defaults for omitted `.ai` keys, the script-set AI bits from
`AISetMode` (`0x2000` switches an actor off and `0x4` is the awake bit `listen`/`sensedanger` gate on), turrets firing
from `TurretFire` (a turret class has no `PrimaryFire`), `listen`'s `heardist` gate, its 3-slot sound ring, its
line-of-sight/1.0-unit/60° hearing gates and its per-sound reaction chance, `talk`'s 95-name sound-mode table with its
flag/health mood selection, `sensedanger`'s alert bit `0x800` (which `talk` reads for `fear`/`gloat`) and its
strength-3.0 awareness burst, `dodge`'s damage event and 1000 ms cooldown plus its player-side shot pre-sweep (which also
put the `typeflags=` word on the runtime and showed it is not the `thingflags=` word the sweep tests), the engine's **AI
event dispatcher** with its emit-site inventory (round 241; round 252 corrected it — `2`, `4` and `0x200` are emitted
by the executable, but this build produces none of them), the
**detection chance** that sits under every sight test (`sithAI_CanDetectSightThing`, round 242, constants from the
`.rdata`), and the **loadable-class accounting** that retired `crouch`/`randomturn` from the work list (round 243), plus
most of the movement constants from the EXE's `.rdata`. The per-instinct class counts and the port's status are the table
in `gaps.md`.

6. **Exit.** End-of-level tally, transition, carried state (health, shields, bins). Exit: level 2 starts
   in retail's state. *Partly done:* the savegame **container** now matches the real files — the port
   reads both engine-written autosaves end to end (`version 6, episode JK1, level 02narshadda.jkl, game
   time 500, 7704 record(s), 330 thing record(s)`, and level 1's 5856), with each save's first thing
   record decoding to the **player at that level's spawn** (level 2: 10.798, −11.983, 3.020 against the
   `level2_spawn` row's 10.80/−11.98/3.02), pinned by a test on the committed fixtures. The container had
   been modelled from the in-memory message header; on disk a record is `u32 type, u32 length, payload`
   and the prefix carries a 0x24-byte game-side block before the level name (see `formats.md`). The
   engine's own bin table rides in the save as records of type 0x10 (`sithDSS_Inventory`), and the two
   autosaves differ in exactly **five** bins — 71 6→8, 73 0→10.5, 75 0→20, 99 1000→2000, 102 0→1 — so
   retail's level-1→2 inventory delta is measured and pinned by a test; 100 is `SITHBIN_GOAL00`, 71 is
   the level's secret-area count (`00_secretareas.cog`), and 73/75 are the alignment pair
   (`jkPlayer_CalcAlignment` reads 72/73 and writes 75). The port's own **level-start inventory now
   matches level 1's autosave bin for bin** (`1=1, 2=1, 11=50, 13=100, 42=1, 60=100, 63=1, 71=6,
   99=1000, 100=1`), asserted by the `--save-live` gate: it needed the player's **template** cog
   (`walkplayer` carries `cog=kyle.cog` and the placement table has no row for the player) plus fixes to
   `GetInvMax` (a flat 100 stub), the scripted pickup's `taken` label, pickup reach (contact, not a
   unit) and `array[index]` resolution (`linkid` is a message bit, not an ordinal) — see `gaps.md`. The
   level change's carry now also applies **before** the incoming level's scripts (the engine's order:
   `jkPlayer_*` outlives the level and the new level's cogs adjust it), so the port's level-2 state
   carries `71=8, 99=2000, 100=1, 102=1` like retail's own level-2 autosave instead of keeping level 1's
   secret count. The start state's other half is now retail-asserted too: the player's **health** is
   decoded from the thing record's type-specific tail (`thing + 0x134`, payload `0x6F`, derived from
   `GetThingHealth` at `0x502570` and the serializer at `0x4f4210`; both autosaves hold 100), `--save`
   prints it, and the `--save-live` gate asserts the port restores the same 100. Shields needed no new
   field — they are bin 60, already in the bin comparison. The carry's **alignment** bin is now written
   the way the engine writes it: `jkPlayer_CalcAlignment` stores its answer in bin 75
   (`sithPlayer_SetInvItemAmount(0x4b, …)`) and the tally is its single-player caller, so the level-end
   path calls `Runtime::calc_alignment` and the `--tally` gate asserts the store; the port's level-2
   carry is therefore retail's autosave **bin for bin except bin 73**: `71=8, 75=20, 99=2000, 100=1,
   102=1` all match. Bin 73 is `CalcAlignment`'s ratio denominator (the actor scripts' `created:`
   timer credits it per woken civilian; 72 is the kills numerator). That timer path is now live: every
   thing whose template names a `cog=` gets its own VM (level 1: 249), `SetTimerEx` keeps the id its
   handler branches on, the timer bus delivers it, and — the **dormancy** half — a thing wakes with its
   sector instead of at load. Retail's own two autosaves are the fixture: the level-1 load-time save
   carries no population bin (73 = 0) while the level-2 save carries 10.5 after the level was played,
   so `Runtime::awaken_sector` wakes a sector's things once when `cull_sectors` first draws it and the
   `--activation` gate holds the load state to 0 and the first wake to a credited bin. The port's load
   state therefore matches retail's, and the after-play number is route-dependent on both sides; the
   ledger's thing-activation row is retired. `72/73 = 0/x` on both sides, so `CalcAlignment` answers
   20 and bin 75 still matches. The **rank/star stand-in is gone** (round 108): `jkMain_EndLevel` grants
   nothing, because retail's own saves carry no `16`/`20` at level start and the decomp reaches
   `jkPlayer_SetRank`/`jkPlayer_FixStars` only from multiplayer's new-character screen — single-player
   force powers come from the episode table. With that and the mana pool (a rank-0 Jedi has none:
   `kyle.cog` tops it to `rank * 50`) the port's level-2 carry is retail's autosave **bin for bin except
   the route-dependent population bin 73**: `1, 2, 11, 13, 42, 60, 63, 71=8, 75=20, 99=2000, 100=1,
   102=1`. Step 6's carry comparison is therefore closed; the alignment chain is complete and gated.

### Phase 2 — Generalise

Mechanics ported function-for-function are level-independent, so generalising is mostly data: run the
port's deterministic replay on levels 2–5, then all 34, and fix by bucket, not by level. A level that
misbehaves points at an engine function not yet transliterated (or a parser gap), found by reading
`decomp/`, not by capturing that level in retail. (Until 2026-11-09 this phase asked for a retail
trace per level; the notes below that say so are the record, not the plan.)

*Progress (rounds 153–231).* The walk-trace gate stands at **15 legs, 1 tracked failure**: `walk5_spawn` at 3.43 of
retail's 3.73 units (92 %, 5 sector mismatches), the "floor-search scope" deviation the ledger names with its retire
condition; the other 14 legs pass. At the last windowed run `--gates` was **65/65, 0 skipped** and the parity draw gate
**6 thresholds / 0 failures**. `walk-preflight.ps1` (round 251) then walked every leg through the port's own collision:
**0 of 30 legs fail** — 22 walk and 8 are script holds (retail's own trace travels under 0.5 units:
`walk_door0`, `walk7_spawn`, `walk10_spawn`, `walk14_spawn`, `walk19_spawn`, `walk21_spawn`,
`walk26_spawn`, `walk28_spawn`). `walk15_spawn`/`walk22_spawn` walk once the ramp slide keeps its vertical
component (2.68 units against retail's 1.56 from the corrected trace-start pose — not a speed difference: 16a's
template walk is 1.20 u/s and retail's own trace slows mid-path and takes a different sector route; the
row-pose check now stops a leg whose pose is not the retail trace start); the
dead `walk_street` duplicate and the yaw-0 probe row were pruned, and `walk16_spawn`'s placeholder pose
now uses 17asarris's own start — their captures were noise, and they are now excluded before a capture runs. Everything still
unmeasurable is listed in "The QA window" below — it is the single list
of what a real-game session would settle, in the order a release candidate needs it.

*Progress (round 308, Phase 2's first new leg).* `walk2_spawn` was captured - the first leg for a
level outside 1/4/5/6/9/12/13/17. Two facts came out of it, both measured:
1. **The level's spawn yaw faces a drop.** Walking forward at retail's own -99.98 walks off the
   platform: the port falls to z -8.66, and retail falls, dies and **restarts**, which is why the first
   trace's game clock ran backwards (`-19328 ms`). The leg now turns a quarter to -189.98, the longest
   of four probed headings that keeps z steady (port 1.8 units, retail 2.9 then a 1.2-unit drop).
2. **The port blocks at the sector 22/23 portal where retail walks through.** `BK_WALK_TRACE` shows
   `move_body ... moved 0.000, blocked true` at (10.447,-13.727,3.065); `BK_STEP=0.2` leaves the
   endpoint identical, so the block is a **face**, not the step allowance. Retail keeps walking to
   (10.24,-14.69) and steps down into sector 39 (floor 1.8). A free-look portrait of the spot:
   sector 22 clearance +0.06, sector 23 clearance -0.06 at the same point. This is the collision
   layer's, not movement's; `walk2_spawn` is therefore **not** in the trace gate's default set yet, the
   same treatment `walk3_spawn` gets, and the leg stays runnable with `-Only walk2_spawn`.
   The **adjoin sets** (printed by `--faces-at`) show the second half: neither 22 nor 23 adjoins 39,
   so the 1.8 floor is two hops down (22/23 -> 33 -> 39); the port's scoped `floor_under` stops at
   the first hop inside the 0.024-deep sliver and the body falls to -8.135. The next fix is that
   downward chain, not the step predicate. **Round 309** tested the other half (a sliver's hull plane supporting the body) by requiring the plane's own surface to cover the point: with the step forced through, the path was byte-identical, so a real platform **face** extends past retail's edge. The seam is a level-data/polygon question; that change was reverted. **Round 311** found the plane that held the body, one layer below the face question: `walker_step`'s fallback to the sector's own plane fires when the swept faces find nothing, and at level 2's drop that plane is 3.0 under a 3.065 body (`--floor-at`: `floor_under -> None`, `standable -> None  (0 candidate face(s))`, plane 3.0) - so the body was held on the plane while the floor polygons had ended, and the wall beyond then stopped the walk. The fallback now requires `room_contains` (the body is over a solid or portal polygon of the room), which is true for 18Ascend's shaft opening and false at level 2's edge. The headless walker now covers 2.75 of retail's 2.82 units on `walk2_spawn`, and `walk-preflight` (22 walkers), `trace-gate` (10 legs, 0 failures), `--walk all` and `--move` all pass. The **live** replay still ends at (10.447,-13.727) in sector 23 against surface 214: the body's sector has already become 23 there (`BK_CONTAIN_TRACE`: `sector 23 rejected origin ...; resolver Some(23)`), and that sector's copy of the 0.2-high riser blocks the move. The next transcription there is `MoveThing`'s containment rule itself - restore the saved position and sector - instead of re-resolving to the sector that was just rejected.

*Progress (round 245).* Both all-content checks were re-run **headless**: `--soak-all` is **35 of 35 levels clean**
(`0 with a non-finite position, 0 with bodies outside every sector`), and `--gates` is **0 of 65 failed, 1 skipped**
(`--live-check`, the one row that needs the camera entity; 55 rows print `headless pass` and 9 window-labelled rows run
their deterministic frame mode). The gate sweep is therefore **not window-bound** any more: the checks that still
genuinely need the QA window are the walk-trace replay (its port half records frames), the parity draw captures, and
the per-behaviour fixtures listed below.

*Progress (round 112).* The trace fixtures are in the repo and wired: `trace-gate.ps1` seeds a missing
`target/parity/trace/<leg>-walk.tsv` from `tools/parity/walktrace/<leg>-walk.tsv`, so the four level-1
legs gate from a clean checkout with no retail install (proved by deleting the live traces and passing
4/4). The first non-level-1 leg (`walk2_spawn`, level 2's spawn pose) was captured and **is not yet
gateable**: round 308 showed the earlier reading ("the opening scripts move the body") was the body
**walking off the ledge and dying**, which resets the level and runs its clock backwards; the leg is
now turned along the ledge, and what it measures is the 22/23/39 collision seam above.

Level 5 (`06abarons`) has a calm spawn, so `walk5_spawn` is the working non-level-1 leg: retail's trace is
a clean 3.73-unit walk over six samples (sectors 35 → 33 → 34 → 33 → 33 → 24, committed as
`tools/parity/walktrace/walk5_spawn-walk.tsv`), and the port wedges after **0.90 units** at
(9.78,14.49) with the body 0.34 units below retail's — it is standing in a gutter beside a raised
surface retail's walker treats as ground. That is Phase 2's first measured bucket: **walker floor
support for solid things** (`--warp` attachment already reads them; the walking support probe does not).
The leg joins the gate as soon as it passes.

*Progress (round 119).* Phase 2's first non-level-1 leg is **in the gate**: `walk3_spawn` (level 3,
`03katarn`) passes at travel 1.13 of retail's 1.71 units (66 %) with 2 sector mismatches, and its retail
trace is committed. The retail harness's unused `-SettleMs` knob now feeds a `coords` read after the
`-StartLevel` boot (`spawn| Pos: …`), which gives any level's real spawn pose without a warp — the input
every later level's leg needs. Level 3's trace also records two known differences: the port has no
opening-script hold (retail freezes for 600 ms), and the port stops at (−0.77, −3.60) after 1.2 s.

*Progress (round 120).* Levels 4 and 6 measured with the same recipe. Both fail and stay outside the
gate: level 4 travels 0.56 of retail's 1.11 units (50 %) and stops at (−4.41, 1.885) where retail walks
on; level 6 travels 2.11 of 1.08 (195 %) and ends in sector 78 against retail's 315 — the port does not
stop where retail halts. Their retail traces are committed, and the debug list's numbering was
corrected: entry 4 is `04escapehouse`, entry 6 is `06bbarons` (not the file numbers they looked like).

*Progress (rounds 121–129).* Five levels measured end to end with the same recipe, and **two of them are**
**in the gate**: level 4 `walk4_spawn` (100 % of retail's 1.11 units, 1 sector) and level 5 `walk5_spawn`
(81 % of 3.73, 2 sectors), alongside level 1's three legs — `trace-gate.ps1` is **6 legs, 0 failures**, with
retail traces committed for levels 3, 4, 5, 6 and 7. The measured remainders are each named against a
deviation instead of "walks too far": level 3 drifts **1.41** in x on slanted ground against retail's 0.38
and passes the crate retail stops at (ledger: slanted-floor sliding); level 6 stops against face 788
(`top 1.150`, twice the step allowance) where retail walks the treads; levels 2, 6 and 7 open under script
control (level 7 moves 0.11 units in the whole window, so it is not a walk at all until scripted player
control lands). The preflight separates `HOLD` (both sides stand still) from `DIVERGE` (retail's capture measured no
walk but the port walks: `07yun` 2.53 vs 0.11 and `15maw` 3.67 vs 0.00). The trace alone cannot say
whether retail was script-held or blocked, and neither level's scripts call a control/camera verb (25 and
29 scripts, checked with `--cogs`), so the retail side needs a probe before either is called a missing
hold. Three buckets were fixed on the way and are on the ledger: the **thing-collision push**
(never against the motion, wall-aware, and blocking on cylinders sized by the model's plan bounds — this
took level 4 from 50 % to 100 % and level 5 from 1.41 to 3.02 units), the **step-up test** (judged by the
face's top edge, so stairs climb), and the **walk-leg start pose** (retail's own trace start, not the
spawn `coords`). The next item in Phase 2's own order is the rest of levels 2–5, then all 34: the recipe is

*Progress (rounds 130–132).* The sweep reached levels 7, 8 and 9, and the **leg-quality check** the
harness now runs (`camera is scripted`, `the body travelled … not a plain walk`) separates the two shapes
it found: **script-owned openings** on levels 2, 6, 7 and 8 (level 7: body pinned to 0.11 units while the
yaw spans 240.1°; level 8: 0.02 units with a steady yaw), and **real walks** on level 9, where retail moves
1.68 units on a steady yaw and the port matches the distance (104 %) but climbs 0.34 and ends airborne on an
edge against a 0.55-high ledge — one more instance of "the port climbs where retail walks flat", now with
the pose and surface ids recorded. Retail traces for levels 7, 8 and 9 are committed; the cutscene bucket

*Progress (round 133).* The "walker climbs where retail walks flat" bucket was root-caused and fixed: a
landing could raise a body by `rest − radius` (0.055) per frame, so a body blocked at a ledge compounded
that into a climb. With the landing unable to leave a body higher than it was, **level 9 `walk9_spawn`
passes at 100 % with 0 sector mismatches** and joins the gate — now **7 legs, 0 failures** — and the two
held-out walkable levels improved sharply (level 3: 208 % → 125 %, sectors 3 of 6; level 6: 190 % → 155 %).

*Progress (rounds 134–152).* **Twelve gated walk legs**: level 1's four, level 4 (100 %), level 5 (70 %), level 6
(98 %), level 9 (100 %), level 12 (127 %), level 13 (98 %), and levels 7/14 as **stop-pose** legs after the
script-camera hand-over (0.00 units against retail's 0.11/0.00). Remaining levels each carry a measured reason:
level 3 (slanted-floor drift, 2.75 vs 1.71), level 8 (walks 0.96 then stops; port 2.14), level 10 (0.12-unit
pin with no camera verb), level 11 (genuine 1200 ms scripted start), and levels 2/6-sill closed. Walker fixes in
this stretch: landing may not raise a body (level 9), the steep-face push is trimmed of its backwards component
(level 6), a near-head-on hit stops instead of creeping (level 13), actors are no longer walker obstacles
(level 11), a doorway landing may stand a step higher, a script camera suppresses movement (levels 7/14), plus
the harness settle fix on both sides (rounds 148–149). The script camera's **view** (posing the camera at the
focus thing) is the next slice.

### The QA window — the gated checks that need the real game

Every "needs a windowed fixture" note in this document lands here. Both the retail harness and the port's own window
take over the mouse and keyboard, so this is **one session, run deliberately** — at a release candidate, or when the
accumulated behaviour changes are worth a regression — not a per-question tool. Everything that can be checked from
files (tests, `--audit`, `--asset`, `--grep-assets`, `--model`, the data-derived probes) has already been checked that way; this
list is only what is left.

**Retail runs are user-invoked only.** The retail harness is the most invasive part (software renderer,
a few frames per second, combat can kill the player while it waits). Do **not** run
`retail-capture.ps1` for basic analysis or as a routine gate; use it only when a claim cannot be
checked from the shipped files, decomp and headless probes, and the user has asked for that live run.
The walk-trace and parity-draw checks are still windowed and should also be run deliberately.

Run, in order, from the repo root with `pwsh`:

| check | command | last measured | expected |
| --- | --- | --- | --- |
| port gates | `cargo build --release` then `target/release/bevi-knight.exe --gates` | **0 of 66 failed, 0 skipped** (round 291) | all pass |
| walk trace | `pwsh -NoProfile -File tools/parity/walk-preflight.ps1` first, then `pwsh -NoProfile -File tools/parity/trace-gate.ps1` | **10 legs, 0 failures** (round 293) — `walk17_spawn` 0.82 / retail 0.70 (117 %, sectors off 0, z 0.055); `walk5_spawn` 3.09 / retail 3.73 (83 %, sectors off 2, z 0.422); `walk6_spawn` 1.01 / 1.08 (94 %, sectors off 2); preflight **0 of 29 failing** (21 walk, 8 script holds; `walk16_spawn` dropped — retail itself is stuck there) | the gate records port traces through the live game; `--gates` is **0 of 66** |
| parity draw | `tools/parity/retail-capture.ps1`, `port-capture.ps1`, then `compare.ps1 -Gate` | **6 thresholds, 0 failures** in round 252; the `spawn` reference had been re-captured after a `-StartLevel 3` run left level 3's pose in the row (score 0.18 → 0.66) | 0 failures |

What the session settles, all of it already on the deviation ledger with its retire condition:

- **`walk17_spawn`** — **closed in round 292** (0.82 / retail 0.70, sectors off 0). Four deviations, all
  against decompiled constants: props were collided globally and at their level-file pose rather than in the
  moving body's own sector at their current position (`SearchForThingCollisions` walks the sector list); the
  first-frame seat was `floor + radius + 0.01` instead of the engine's `floor + moveSize`; the floor sweep had
  no sector-plane fallback where the face list does not tile over the shaft opening; and `IsSphereInSector`
  snaps plane distances within `1e-5` of zero, which the port did not. **Round 293** then narrowed the floor
  sweep's plane fallback to the data-gap case (no surface under the body within `height * 1.1`) and the whole
  gate went to **10 legs, 0 failures**: `walk5_spawn` descends again at 83 % / 2 sector samples.
  **Round 251 correction: three of the gate's default legs (`walk_door0`, `walk19_spawn`, `walk26_spawn`) do not
  move in the port at all — their poses walk into geometry — so their captures were never measuring a walk. The
  gate now preflights every leg with `walk-preflight.ps1` (headless `--walk --warp`) and excludes the blocked ones;
  a stuck leg aborts with a clear error instead of being held against the wall.**
- **`opendoors`** — **the reach is the engine's now (round 339)**: `Activate` passes
  `*(float *)(thing + 0x2c) - _DAT_00523200` (`movesize + 0.1`), and the handler ran the player's action on the
  actor's body, so an actor reaches exactly as far as the player's use key does — the invented 1.5-unit reach is
  gone, and the unit test now proves a door at the cantina's measured 0.12 pose is opened while one at 0.93 is
  refused. What remains is the **cone**: the engine sphere-casts from the eye (`sithIntersect_CheckSphereIntersection`
  with the thing's radius expanded by `0.4`), and the port's two scans stand in for that sweep. Walk an actor at a
  closed door and compare which door it opens — that is the window half.
- **`blindfire`** — **the roll is the handler's now (round 339)**: `FUN_00509b30` rolls the chance once per
  call and, on a **miss, sets its next call to `now + 1000`** (a hit schedules its own 750 ms, `class+0x4c`).
  The port re-rolled at the shot cadence and skipped the roll entirely when the chance was 0; both are the
  engine's now, and the unit test proves a zero-chance class never fires and leaves a 1 s wait behind.
- **`returnhome`** — **closed (round 339)**: `FUN_0050bd70` gates on the AI's **awake** bit (`ai flags & 4`).
  `LookForTarget` runs the two halves of that flag: branch A (the scan) runs only while `0x4` is set, and on a
  find writes `(flags & 0xffff_fffb) | 0x232` — it **clears** the bit and marks the actor engaged; branch B, once
  the class interval passes on an engaged actor, writes `(flags & 0xffff_f9dd) | 4` and the scan runs again. The
  port walked home off the instinct alone (and had read the find's write backwards). Both branches are modelled
  now, and the unit test proves a wake bit that was never set stands still while `AISetMode(actor, 0x4)` walks.
- **`retreat`/`withdraw`** — **decoupled (round 343)**: `retreat` (`0x50bc60`) only writes the mode and the
  target into `ai[0x70]`; the **`withdraw` handler** (`0x50b150`) is what walks the body, and it gates on
  `flags & 0x800` alone. The port demanded both instincts for either, so the **six classes that ship `Withdraw`
  without `Retreat`** never backed off, even though `sensedanger` (`0x50b9b0`) writes the player into `ai[0x70]`
  on a surprise. `SenseDanger` now stores that target, `Retreat` needs only itself, and the flee walk still
  requires the `Withdraw` instinct (a `Retreat`-only class arms a mode nobody acts on, as in the engine). Unit
  tests cover both: the surprise-only path (flags `0x800`, target stored, the body backs off) and the hurt-actor
  `Retreat` path.
- **`retreat`/`withdraw`** — **the lifetime is the engine's now (round 339)**: `FUN_0050b150` clears the mode on
  `ai[0x70] == 0` (the remembered target gone), while the instinct's 5000 ms is only how often the handler runs.
  The port stopped withdrawing when the interval expired; the mode now lasts until the target is destroyed or
  removed, and a retreat with no live target no longer arms at all. The unit test holds the mode through a run
  of frames past the interval and clears it when the target is destroyed. Still open: the **lateral jitter** — the
  constants are known and the call is resolved: `FUN_0044a09e` is `rdVector_Rotate3Acc(vec, angle)` — a Z
  rotation of the (negated) direction — and its argument is the **second** roll, `fStack_18 =
  (rand − 0.5) × 90` (±45°), taken **only** when the target's `thing + 0x1d0 & 0x2000` (`jkFlags`) is set;
  otherwise the angle is 0 and the flee is straight away. The `±180 × 0.5` roll (`fStack_14`) is a dead store
  in this branch. What stays open is that jkFlag's identity (`0x2000`), which no port table names.
- **`circlestrafe`** — **replans on the instinct's own clock now (round 339)**: the handler sets its next
  call to `class+0x4c + now`, the same slot `talk` reads its interval from, and the shipped first number is
  **5000 ms**. The port recomputed the rotation every frame (a smoother orbit than retail's); the ring point
  is now chosen once and held for the interval, and the unit test proves it is untouched after a second and
  replaced after five.
- **`hitandrun`** — **closed (round 339)**: `sithAICmd_HitAndRun` (`0x50bb90`) does `state[8] -= _DAT_005232f4`
  only on the ticks where the just-fired bit (`0x400`) is set, and that constant is **-1000.0** (`.rdata`), so each
  firing tick adds a second of *firing* time; a tick without the bit resets the accumulator, and the break-off
  happens when it passes the instinct's first number. The port ran a wall clock from the first shot, which armed
  the run-away after a single shot. The test proves both halves: continuous fire arms it, one shot does not.
- **`turretfire`** — **closed (round 340)**: the ±160° sweep belongs to the **damaged** arm of `FUN_0050a0f0`
  (below `arg5` = `0.20` of full health). That arm re-rolls a yaw offset inside ±`arg2` and a pitch offset
  inside ±`arg3` on every handler call, fires on its own `arg6` (500 ms) cadence instead of the healthy
  `arg0` (750 ms), and arms `now + arg7` (10 s), after which the handler calls
  `sithActor_KillActor(thing, thing, 2)` on its own body. The port modelled a healthy turret only, so a
  damaged one stayed accurate and never broke down; the sweep is applied to the shot's direction (there is no
  articulated head), and the unit test covers the damaged cadence, the survival before the deadline, the
  self-destruct and a healthy turret that never arms it.
- **`listen`** — **the awareness model was rebuilt on the engine's own shape (round 339)**: the third argument of
  `sithAIAwareness_CreateTransmittingEvent` is an event **kind** (0..2), not an alignment, and `ProcessEvent`
  (`0x4f2c30`) keeps one `(strength, position, source thing)` record per sector and kind, replacing it only when
  the new event is stronger. The port had keyed the record by the shooter's **alignment**, which meant a shot could
  never reach an actor of the other side — and, because it also demanded a `.ai` class on the shooter, the
  **player's gunfire raised no event at all**, so enemies never heard it. The records are kind-keyed now, the
  listener scans kind 2 then 1 then 0 (`heard_event`), a failed roll turns at the event's **source thing** when it
  still exists, and the engine's own sources are wired with their measured strengths: a shot (`WeaponFire`,
  `FireProjectile`) kind 1 at **2.0**, an explosion (`MakeBlast`) kind 1 at **3.0**, a death (`KillActor`) kind 0 at
  **5.0**, and a sound played on a thing (`PlaySoundThing`) kind 0 at **volume × 0.6** (`_DAT_00522f80`, read out
  of the EXE's `.rdata`). The row is closed: nothing on the awareness path is unmodelled.
- **`AISetMode`** — `sithCogFunctionAI_AISetMode`/`AIClearMode` OR and AND-NOT the whole argument into the AI's flag
  word and emit event `0x100` on a change; the port's two verbs already do the OR/AND-NOT and keep the `0x2000`
  switch-off, and the awake bit `0x4` now drives `returnhome`. The event `0x100` is not emitted (no port handler
  reads it).
- **instinct scheduler** — the engine's loop is now read line by line (`sithAI_InstinctUpdate`, `0x4e9e90`, 55
  lines): it walks the class's instinct slots in file order, runs one only when its registered **accept**
  word matches the AI flag word (`accept & flags != 0`; `aistatus` prints that word as `mode`) and its
  undisplayed **reject** word is clear (`reject & flags == 0`), its 1 s slot clock is due, then arms
  that slot to `now + 1000`; a handler that returns non-zero **and changed the flags** makes it emit event `0x100`
  with the old word and restart the scan; finally it stores `ai+400 = min(slot.next)`. The port keeps the 1 s arms
  per instinct (`ai_detect_at`, `ai_scan`, `ai_talk`, …) and now gates the awareness walk on `Follow`'s
  accept/reject words (`sithAI_InstinctUpdate`'s `slot+0` / `slot+4`). Pending: the other instincts' gates and
  the mapping from each handler's registration to the port's own flag bits, which the retail-sourced AI timing
  has no fixture to grade yet — the rest of the scheduler stays the last unmodelled piece, with its rules
  recorded here instead of approximated again.
- **acquisition broadcast** — `FUN_0050aa80`'s find also calls `CreateTransmittingEvent(player->sector, actor->pos,
  0, 3.0, player)`: a spotter **calls its neighbours in** through the awareness graph. The port acquired silently, so a
  room never converged on one pair of eyes. The acquisition path now writes the engine's engaged word once per
  acquisition (the `0x200` bit keeps it to once, not per frame) and raises the kind-0, strength-3.0 event from the
  actor's position in the player's sector; the unit test checks the flags, the strength, the position, the source and
  that a listener in that sector reads the record.
- **AI engagement timing** — the level-3 same-pose pair: a port run and a retail capture at the recorded vantage, to
  confirm the view-cone fix moved acquisition to where retail acquires. The detection **chance** underneath it is
  retail's now (round 242, unit-checked against the `.rdata` constants) and acquisition is a roll; what a window can
  add is the *timing* of acquisition against retail's at the same pose.
- **viewmodel materials** — the data side is measured headless (`--model bryv.3do`: 14 materials over 76 faces, all
  present). Round 255 isolated retail's weapon with a fist-vs-bryar capture pair and fitted the port's rest-pose model
  to it (offset `(-0.026, 0.009, 0)`; retail block x 480–660/y 337–730, port x 473–714/y 336–730 at 1170x731). The
  POV key clips are skeleton tracks the `.3do` parser cannot map, so the rest pose is drawn; a per-material near-plane
  cull for the wrist (`HND-WRT`) is the remaining polish.
- **POV sway** — the amplitudes, phase rate and speed scaling are retail's now (round 234, unit-checked), but
  `rdMatrix_BuildRotate34`'s composition order and sign are not recovered; a frame at a known phase would settle it.

Safety and recovery: the retail harness never touches the real install — it copies it to `target/parity/retailcopy/`
and records the desktop display modes to `target/parity/display-pre.json` before it starts. Keep hands off the mouse and
keyboard while a capture runs; both harnesses drive synthetic input. The port side opens a window per shot and closes it
itself. **Recovery rules (round 251):** a walk leg that stops moving aborts the harness after two segments with under
0.02 units of travel (so it can never sit against a wall), the walk legs are preflighted headlessly before any capture,
and `retail-capture.ps1` now closes a leftover scratch-copy `JK.EXE` from an interrupted run automatically at startup
instead of refusing to continue; `pwsh -NoProfile -File tools/parity/retail-cleanup.ps1` does the same by hand and
leaves a real, foreground game alone. If the desktop is left in 640×480, `tools/parity/restore-display.ps1` restores
the saved baseline.

### Phase 3 — Breadth, by shipped-content weight

Only now take the remaining units from `gaps.md`, ordered by how many shipped levels and scripts need
them (its §5 already ranks them): particles and effects, saber and force-power fidelity, aim joints,
track things, scope, ending screens. Each follows the porting loop above and enters at a tier.

*Progress (rounds 252–265).* **Saber and force-power fidelity on non-player actors is in**:
`forcepowers`/`saberfighting` (45 loadable classes each) ported from `0x40ff40`/`0x40fa40`; **generated
`type=particle` clouds** (level 1 loads 24, was one `.par`) with **both** `sithParticle_Update` arms
(grow, cel cycling); **all 22 loadable instincts**, including `specialattack`'s event-4 contact damage
(round 264); **aim joints** — body yaw on the drawn actor and head pitch on `k_neck`/`k_head` (rounds
262–263). The remaining breadth list is now: the latent free-path `track` branch (no shipped level starts
one; round 265), the scope overlay, the ending screens, and the event-2/`0x200` producers. None is an exit
criterion for Phase 1/2.

### Phase 4 — Ship

Cut a release when: the exit criteria of every phase so far hold, the release note lists the tier per
level, and a clean-machine install plays level 1 to completion. Multiplayer stays out of scope, as now.

**State at round 356 (re-measured each round; the round-265 block below is history, not the current numbers).**

| check | command | measured round 340 |
| --- | --- | --- |
| unit + integration suite | `cargo test --bins --release` | **262 passed**, 0 failed (round 357; the new ones are the awareness sweep's latch check and `sensedanger`'s event-2 arm) |
| every level's runtime | `BK_SKIP_WINDOW=1 BK_MUTE=1 BK_SOAK_SECONDS=5 bevi-knight --soak-all` | **35 of 35 levels**, 0 non-finite positions, **0** bodies outside every sector (round 331's soak-count fix) |
| every cog verb | `bevi-knight --cog-check` | **34 levels, 0 stubbed verb calls, 0 errors** |
| drop-in asset coverage | `bevi-knight --audit` | **35/35 levels clean**, 0 non-drawable models, 10 unresolved asset references, 54 undecoded files |
| campaign graph | `bevi-knight --tour` | **28 rows on both arms**, 25 distinct files, 23 films, 2 terminals, 0 script errors; the `DECIDE` fork's dark arm (`38a.smk` + `54a.smk` -> `16bEscapeShip.jkl`) asserted since round 332 |
| port gates | `bevi-knight --gates` | **67 rows, 0 failed, 2 skipped (round 356)**; the two skipped rows are the windowed `--live-check` (163 pulse/timer messages for 14 armed cogs, 10 sector and 286 thing links) and `--live-play --start 01narshadda`, both **run windowed and passing at round 356** (the map panel joined in round 338; `--tour-live` left the sweep in round 339 - it pays every level's shader compile, ~2 min a level here, so a 21-level tour cannot fit a sweep budget; `--tour` covers the spine headlessly, and the live tour runs by hand)**; 0 failed, 0 skipped on the round-340 sweep |
| every level's walk | `bevi-knight --walk all` | **32/34 contained**, 17 hull-agreeing, 95 crossings, **no body in the void, none over no floor, every walk resting on the level's floor**, worst drop 58.86 (`m_boss15`, down the boss shaft) — issue #23's collision chain (`MoveThing` 0x4e7950, `CollideHurt` 0x4e9090, vertical moves crossing adjoins). Only `16aescapeship`/`16bescapeship` end outside their start sector (407->408, 0.00). `09fuelstation` no longer walks off (0.37, contained). The nine walk-off lines (`02narshadda` 11.17, `15maw` and `m_boss15` 58.86, `m10` 2.86, `17asarris` and `m_boss17` 2.72, `07yun` 1.50, `11gorc` 0.17, `10cargo` 0.08) sit under the sweep's own bounds (progress log: *Every walk ends on the level's floor*): each stays in its sector and rests on the level's floor in its walk's last second. There is no drop table to re-record; no retail trace exists for these lines. The sweep drives `Runtime::step_player`, so it runs the player's own step, step-up and gravity |
| walk trace | `pwsh -File tools/parity/trace-gate.ps1` | **9 legs, 0 failures (issue #23)**, every leg headless — `walk6_spawn` 98 % / sectors off 2, `walk9_spawn` 100 % / 0, `walk17_spawn` 100 % / 0, `walk12_spawn` 127 % / 0. `walk5_spawn` left the default set (104 % travel, 3 of 6 sectors: the `waterpump` collide question); `walk3_spawn` (209 %, the floor slide) and `walk2_spawn` (63 %, the round-308/311 sliver seam) stay out |
| parity series | `pwsh -File tools/parity/series-gate.ps1` | **1 graded, 0 failures (round 356)** - `spawn` **world** port 1.0000 / retail 1.0000, |diff| 0.0000, over the sidecar's measured 7.4 s from the same 1204 ms settle. Three fixes made it a real measurement: the harness now records `series_settle_ms` (wall time from "level loaded" to the series' first frame), the gate samples the port at that same game time instead of a fixed 60 frames, and the gate freezes the port's animation (`--no-anim`) and grades it against retail's `series_world_region_ssim`, because retail's own note says its changing pixels are animated characters, not camera motion. Both sides' animated full-series curves still print (port 0.9258 / retail 0.9258) but no longer decide it: level 1's intro Ry stands 0.27 units from the eye, so its clip fills the band and its loop returns the frame bit-identical (1.0000 at 4.2 s) - a pose limitation, not world drift |
| parity menu | `pwsh -File tools/parity/menu-gate.ps1` | **SSIM 0.9661, floor 0.90 (round 356)** - `retail-capture.ps1 -MainMenuShot` writes `target/parity/retail/main-menu.png` at 640x480 and the port renders the same screen with `BK_WINDOW=640x480 --menu singleplayer --shot`; both sides are captured on demand, so the gate runs anywhere the game and the port exist. Round 310's UI tonemapping removal moved it up from 0.9521 |
| parity film | `pwsh -File tools/parity/film-gate.ps1` | **SSIM 1.0000, floor 0.99 (round 356)** - the retail opening-film capture against the port's `BK_FILM_HOLD=147` frame; the crawl holds for film frames 91..178, so no wall-clock alignment is needed |
| parity draw | `pwsh -File tools/parity/compare.ps1 -Gate` | **5 thresholds, 0 failures (round 356)**: `spawn_pose` 0.6393, `spawn_yaw30` 0.5914, `route_cantina` 0.7051, `route_lower` 0.6846, `route_street` 0.7143; 12 pairs compared, 1 not captured, 7 shots carry no threshold row yet. The floors were re-derived this round: the merged rounds' ambient-base lighting rule (`rdCamera_SetAmbientLight`'s `ambient + extraLight`) darkened level 1 by ~5 luma, which moved the three route pairs' MAD past the old floors. A/B against `866793d` and against the `1.0` base is recorded in `thresholds.tsv`; level 1's residual is the *lighting* ledger row |
| retail saves | `bevi-knight --save <file>.jks` | retail lists decode: **357 entries** (quicksave) / **73** (autosave) with the player at that level's own spawn and health 100 (round 340, not re-run since) |
| silent install | `bevi-knight-0.1.1-setup.exe /S /GAMEPATH=… /DIR=…` | **exit 0** (round 359, from a copy outside the repo): installs `bevi-knight.exe`, the uninstaller, `smkdec.exe`, `game-path.txt`, `docs/`, `LICENSE`, `NOTICE`, `README.md`, and the installed exe finds the game through `game-path.txt` and loads `01narshadda.jkl`. The same binary launched from `dist\` (or a fresh untracked directory) reports `Access denied` for every write in this agent shell — a csc write probe reproduces that with no setup code in it, so the denial follows the launching directory, not the installer |

**Round 359-360 moved three rows of the table.** The walk-trace row now reads **10 legs, 0 failures** by default
with `walk2_spawn` tracked as a measured failure (63 % travel, sectors off 6/6 — the sector 22/23 sliver's step
containment, which a `--walk all` experiment showed cannot be relaxed without giving up containment on other
levels); a full sweep of **all 20 walkable legs** is 10 pass / 10 fail, and three of those (`walk11`, `walk20`,
`walk23`) are newly explained: the port zeroed the walk inputs under a script camera, while the engine reads
them in the **view's** frame. That is fixed (`Runtime::script_camera_yaw`), so those legs now move in retail's
direction but over-travel until the script's input-lock timing is modelled. The silent-install row is new
(exit 0 from a copy outside the repo; the earlier "Access denied" was the launch directory).

**Round 340 closed four more AI ledger rows** (evidence in `docs/progress-log.md`): a find now **broadcasts**
(`CreateTransmittingEvent(player->sector, actor->pos, 0, 3.0, player)`) and writes the engine's engaged word, with the
scan's awake bit re-set by the handler's own interval arm; a firing weapon raises awareness **kind 2** beside the shot
(the kind `listen` scans first); `turretfire`'s **damaged** arm sweeps its aim inside ±arg2/±arg3 at its own 500 ms
cadence and destroys itself after `arg7` (10 s); and `withdraw`'s jitter call is resolved (`rdVector_Rotate3Acc` with
the ±45° roll, taken only when the target's `thing + 0x1d0 & 0x2000` jkFlag is set).

**Round 339 added six technical closures** (evidence in `docs/progress-log.md`): the inventory verbs clamp to
`items.dat`'s `min`/`max` like `sithInventory_ChangeInventory`/`SetInventory`; `--force-live` witnesses the lift by the
velocity the script sets (2.85 u/s measured) instead of a razor-thin ceiling contact; `opendoors` reaches with the
engine's `movesize + 0.1` rather than an invented 1.5 units; `circlestrafe` replans on its own 5 s clock;
`withdraw` lasts until its target is gone (the interval is only its call rate); `blindfire` rolls per handler call with
the engine's 1 s retry on a miss; and a failed `listen` roll turns the actor toward the sound it ignores.

Closed since round 265, with the evidence in `docs/progress-log.md`: the AI-engagement row (the port lands no hits at the
row's own pose), the cutscene row (retail cannot be booted into a non-first level — three routes proved closed), the
weapon-capture claim (`BK_ARM=11 BK_POV=bryv.3do` draws it: 8 843 changed pixels, bottom-centre box), and in rounds
325–327 the sky planes' header starting offsets (25 levels checked; `03katarn`/`10cargo` start the horizon at `y = -16`
texels), the saber's `drawsaber` row (`weap_saber.cog` is the only script that selects armed mode 2; Kyle's puppet
answers with `kydrawsb.key`), and the `.3do` face flag word's two-sided bit (3,508 faces across 121 models now build
their reversed winding). Corrected:
the floor rule's normal convention, the canopy/thing-solidity lead, and row 141's premise that `thing + 0x144` is in a
save (it is not — a save entry carries type, name, position, angles and one float).

**State at round 265 (measured, so the next session starts from evidence, not narration).** Every check that can be
taken without driving the game is green, the three QA-window checks were run, and the tree is committed and clean:

| check | command | last measured |
| --- | --- | --- |
| unit + integration suite | `cargo test --release` | **202 passed**, 0 failed |
| port gates (headless sweep) | `BK_SKIP_WINDOW=1 BK_MUTE=1 bevi-knight --gates` | **0 of 65 failed, 1 skipped** (`--live-check`); the **windowed** sweep was **65 of 65, 0 skipped** this round |
| every level's runtime | `BK_SKIP_WINDOW=1 BK_MUTE=1 BK_SOAK_SECONDS=5 bevi-knight --soak-all` | **35 of 35 levels**, 0 non-finite positions, 0 bodies outside every sector |
| drop-in asset coverage | `bevi-knight --audit` | **35/35 levels clean**, 0 non-drawable models, 10 unresolved asset references (retail data gaps), 54 undecoded files (cutscenes and sound; intentionally out of scope) |
| every cog verb | `bevi-knight --cog-check` | **34 levels, 0 stubbed verb calls** |
| data probes | `--things`, `--ai`, `--hit`, `--weapons`, `--sound`, `--par`, `--model`, `--asset` | all pass |
| walk trace (window) | `pwsh -File tools/parity/trace-gate.ps1` | **12 legs, 1 tracked failure** (`walk5_spawn`); three default legs are preflight-blocked and excluded |
| parity draw (window) | `retail-capture.ps1`, `port-capture.ps1`, `compare.ps1 -Gate` | **6 thresholds, 0 failures** (spawn 0.66 after the stale level-3 fixture was replaced) |
| docs | `pwsh scripts/check-docs-links.ps1` | 132/132 links resolve |

What the windowless method has closed: Phase 0 and **0.5 (trace v0, done)**, Phase 1's **step 1** (body, attachments,
camera) and **step 6** (level start, tally, transition carry, retail's autosaves as the fixture), the **whole AI event
dispatcher and all 22 loadable instinct names** (`specialattack` closed in round 264), the gravity family for shipped physics goods, the `PAR 1.0` clouds' data **and** draw path and the generated `type=particle` clouds, both
`--soak`/`--soak-all` and `--gates` as headless nets, and the retail-derived constants for detection, `dodge`, `talk`,
`jump`, `lobfire` and the movement code.

What still blocks Phase 4, in the roadmap's own order:

1. **The QA window's remaining measurements** — the port-gate sweep (`65/65, 0 skipped`) and the draw gate (`6/0`) now
   pass, and the walk trace is **12 legs, 1 tracked failure**. That leaves `walk5_spawn` (the floor-search-scope
   deviation) and the live combat/trigger captures as the only unclosed measurements for Phase 1 steps 2, 3 and 5 and
   Phase 2's per-level trace generalisation.
2. **Phase 1 step 4's exit** (a cog state trace at each trigger) — same window: it needs a retail capture to compare
   against; the port-side trigger paths are all headless-tested, but "matches retail" is a retail measurement.
3. **Phase 3 breadth remainder** (shipped-content order, all ledgered): the latent free-path `track` branch (no
   shipped level starts one), the scope overlay (`jkHudScope.c` is not decompiled and no shipped archive names a scope
   bitmap — the only hits are `TTRNSCOP.MAT`, a transition material), and the ending screens/choice menu (round 357 checked the shipped
   tables: `--ui-tables` lists the `light_or_dark` screen at `0x535c28` with three text items whose keys —
   `GUI_LIGHT_OR_DARK`, `GUI_DECIDE_A`, `GUI_DECIDE_B` — exist **nowhere** in the 313-key `GUI_*` string table in
   `Res1hi.gob`, so by the engine's own rule (`jkGui_InitMenu` only copies a string it finds) retail draws no text there
   either; the credits side does resolve — `GUI_CREDITS` reads "Credits" and the `CREDITS_*` table in `Res1hi.gob` holds
   the whole crawl. The missing piece is therefore the engine code that would turn the screen's clicks into bin 18, not
   its text; `jkPlayer_SetChoice`'s writer is not in `decomp/`).
   **The AI event family is closed as far as this build can reach**: event 2 is produced by the awareness sweep and
   `sensedanger`'s event-2 arm is ported (round 357), `dodge`'s arm is dead content (it demands a weapon-thing source),
   and `0x200` has no reachable producer (`0x4ed1d0` is installed at `0x848600` and never read). The particle arms,
   head/aim joints and `specialattack` are in. None of these is an exit criterion for the phases before it.
4. **`walk5_spawn`** — **passes as of round 293** (83 % travel, 2 sector samples) after the floor sweep's plane
   fallback was narrowed to the data-gap case; its remaining deviation is its slower travel over the same 3 s (83 %), so
   the port stops short of retail's sector-24 end point and its `z 0.422` is that end-position delta, not a standing height
   (round 356 corrected the earlier floor-search-scope reading: at retail's own point the port's floor is 0.07 below).

So: **no release candidate is warranted yet.** Phase 1 steps 2–5 and Phase 2's trace comparison need one deliberate QA
window (the session this document already describes); Phase 3's breadth list is the post-window work order. Everything
achievable from the shipped artifacts, the decomp and the file probes has been measured and committed.

## Rules for the next agent or contributor

- Do not mark a row done without a tier and the fixture that earns it.
- Do not add a gate that derives its expected value from the port's own behaviour. Derive it from the
  decompiled function and the shipped data, or use an already-committed retail fixture.
- Do not launch retail `JK.EXE` or run `retail-capture.ps1`. New retail captures are user-invoked only.
- Do not fit a constant to a capture. Read it from `decomp/` or the image and cite the address.
- Do not widen scope (new screens, packaging, docs sites) while a Phase 1 discrepancy is open.
- When a retail fixture and the decompiled code disagree, suspect the fixture's timing first, re-read
  the code second, and escalate to the user third. Do not widen a tolerance to make them agree.
- Rank open work by what a player meets: first what stops a level being finished, then what a player
  can see or hear, then position drift. The walk-trace legs are regression checks: a leg that moves is
  examined against the decomp, never tuned back inside its tolerance (issue #23).
- Retail comparisons do not block a merge (user decision after spec #99). `trace-gate.ps1` prints
  `DRIFT` for a leg outside its tolerance, `route-gate.ps1` prints `DRIFT retail` for the retail
  prefix, and `encounter-gate.ps1` prints `DRIFT` for a shot, hit, bar or actor comparison; none of
  them fails the run. The frozen captures are confounded (clock quantisation, run-to-run variance, the
  shared `rand()`, the capture's AI window, #106), so a change that transliterates the decomp may move
  them. A merge needs the engine function's unit test and an explanation of each new drift in the
  progress log; the port oracle, determinism and the route's own checks still fail on regression.

## What the retail harness already answers

Reviewed `tools/parity/` (retail-capture, retail-lib, port-capture, compare, thresholds, shots.tsv).
It drives the GOG `JK.EXE -devMode` on a scratch copy. It was built as this roadmap's oracle; since
2026-11-09 it is a user-invoked tool and its committed output is regression data (Principle 1). It has
eight level-1 pairs: the spawn row and two warp-verified spawn poses (0.62–0.65), and five route poses
(things 167/169/170/171/174), of which three are gated at 0.72–0.74 and two are triage-only because
retail's reference there is red from the engine's **damage tint**: the port draws that tint and takes
damage now. At the door its settled 10 s state is 83 health / 0 shields against retail's 81 / 0
(round 409); the remaining triage gap is the picture and per-hit timing, not an untouched body.

| Question | Answer from the harness |
|---|---|
| Can we read retail state without a debugger? | **Partly.** The dev console's `coords` prints position, PYR and **sector**, and the console list box is scraped for engine output (e.g. level-parse lines). That is enough for T2 on position/sector. Health, velocity, bins and cog variables are not exposed yet; polling is manual, not a per-tick trace (Phase 0.5). |
| Can we drive retail without a human? | **Yes.** Menus take synthetic mouse clicks at fixed coordinates; in gameplay synthetic keys work (keys held 300 ms or more, or the engine drops them). Walking scripts look feasible but are unproven. |
| Can we put retail at a chosen pose? | **Yes.** The staged `JK.EXE` is patched so the gated dev verbs register (`Set-JkDevCommandsEnabled`), and `warp x y z p y r` reproduces a pose that `coords` verifies (position delta ≤0.02 on all eight rows). Pitch/roll are not settable, and the rendered camera pitch is not the `coords` PYR pitch (level 1 prints 1.04 but renders at ~0). |
| Can we put the **port** at the same pose? | **Yes.** `--warp "x,y,z,yaw"` moves the player (body one eye offset below the recorded eye), and `--shot-at` pins the camera; the sector the port derives from the position matched the sector retail's `coords` reports on all eight rows. Body movement after the warp is still where the two engines differ (attachment state, and the damage the room deals). |
| Is there a retail frame to compare with? | **Yes.** F12 is the engine's own screenshot. The default 16-bit D3D path through dgVoodoo2 writes a 24-bit BMP; `-Software` writes a palettised PCX (palette-index comparison would be possible there). Frames are cropped to the world box (1170x731 today) and scored by SSIM/mean difference — triage, with per-shot floors in `thresholds.tsv`. |
| Can the comparison fail a build? | **Yes.** `pwsh -File tools/parity/compare.ps1 -Gate` exits non-zero on a missing or below-threshold pair. Verified: the pre-fix spawn frame fails at 0.2284, the fixed one passes at 0.62–0.65; a 0.03-unit eye-height shift drops a pair to ~0.24; the three gated route pairs sit at 0.72–0.74. |
| Is the harness safe to run routinely? | **With care.** It takes over the display (fullscreen, mouse captured; currently 1440x900 with `viewSize=6`), needs hands off, and has restore scripts for an interrupted run. Not CI-able: needs a retail install and a desktop session. |

## Getting the rest from Ghidra and REA

The exported decompilation in `decomp/` already settles part of this. Plan for the remainder:

**Found in `decomp/` (read, and used where noted):**

- `sithCommand_Startup` (0x4edc10) registers `players`, `coords`, `trackshots` and a few others always, and
  the rest **only if `(DAT_008ee66c & 0x100) != 0`**. That is why `-devMode` gives `coords` but not
  `warp`. The gated set is the useful one: `warp` (`sithCommand_Warp` 0x4eea40: `warp x y z [p y r]`,
  finds the sector by `sithIntersect_IsSphereInSector`, then detach, exit sector, set position, enter
  sector), plus `cogtrace`, `coglist`, `cogstatus`, `aistatus`, `ailist`, `invul`, `slowmo`, `fly`,
  `jump`, `activate`, `disableai`, `notarget`, `disablepuppet`, `matlist`, `memdump`.
- So retail can already print **cog and AI state** (`cogstatus`, `aistatus`) and run in slow motion
  (`slowmo`, bit `0x400` read in `sithTime_Advance`), which goes a long way toward the per-tick state and
  replay-determinism questions without instrumenting anything.
- `jkDev_TryCommand` (0x41fd60) looks commands up in a hash table after an XOR-`0xc5` decode of the name,
  a second, obfuscated command set. Worth dumping its table with REA.
- The same `0x100` bit also gates the debug key bindings (`sithControl_RegisterControlFunctions`,
  `RegisterKeyboardBindings`) and changes death behaviour in `sithPlayer_KillPlayer`.

**Resolved with REA + Ghidra on a scratch copy of `JK.EXE` (sha256 `12e8c8c3...efe44`, x86, Ghidra 12.1.4):**

1. **What sets `0x100`: nothing at startup, only cog verbs.** `0x8ee66c` has 30 references. The writers
   are two tiny functions Ghidra did not turn into procedures (hence absent from `decomp/`): `0x506a90`
   (OR a mask in) and `0x506ab0` (AND it out). A registration table at `0x5057c0` binds them to the cog
   verbs `setdebugmodeflags` / `cleardebugmodeflags` (string table at `0x54dcfc`, which also holds
   `getdebugmodeflags`, `bitset`, `bittest`). There is no command-line switch, ini or registry path.
2. **Why a cog cannot help.** `sithCommand_Startup` (0x4edc10) has one caller, `0x4d9e14` inside
   `sithConsole_Startup`, so command registration runs once at engine start, long before any level cog.
   Setting the flag later does not register `warp`.
3. **The enabling patch (scratch copy only).** At VA `0x4edc99` the engine does
   `mov eax,[0x8ee66c]; add esp,0xc; test ah,1; jz <skip registration>`. The six bytes of the `jz` are
   `0f 84 b8 01 00 00`. Replace them with six `90` and every gated command registers. The byte pattern
   `a1 6c e6 8e 00 83 c4 0c f6 c4 01 0f 84 b8 01 00 00` occurs **exactly once** in the file, at file
   offset `0xed099` (jz at `0xed0a4`). `Set-JkDevCommandsEnabled` (`retail-lib.ps1`) restages the
   install into `target/parity/retailcopy/`, verifies that unique site and NOPs it; the real install is
   never touched. **Confirmed:** the staged build now takes `warp`, and `coords` verifies the posed
   camera to a 0.005-unit position delta.
4. **Screenshots.** `jkGame_Screenshot` (0x4025e0): on the software path it converts the framebuffer to a
   bitmap, swaps in `stdDisplay_GetPalette()` and calls `stdPcx_Write`. So the F12 PCX is **8-bit indexed
   with the display palette**: palette-index comparison is possible, not just SSIM. The 16-bit/3D path
   (the harness default through dgVoodoo2) writes a 24-bit BMP instead; `-Software` still produces the
   indexed PCX for a future palette-index metric.

**Not done, and not agent work (each needs a retail run, which only the user starts):**

- Confirm `cogstatus`/`aistatus`/`slowmo` print through the patched build, and record their formats.
- Decompile the `LAB_` handlers for `coords` (0x4ee960), `cogtrace` (0x4ee170), `coglist` (0x4ee2f0) to
  pin their output formats for parsing.
- Frida/`observe_native_calls` hooks on `sithThing_SetPositionAndOrient` and the damage function for a
  per-tick CSV (position, velocity, health). `slowmo` plus a fixed key script may make this unnecessary.
- Palette-index diff: have the port emit an indexed frame, or quantise through the retail palette.
- Route poses beyond the first set: five `walkplayer` eyes are captured (three gated, two triage).
  More poses are cheap now — the port warps its player too (Phase 0.5 item 5, done) — but the two
  triage rows stay ungraded until the AI's engagement timing and the attachment state land.

Still open after the review:

- **Per-tick state.** `coords` is a manual poll. The unlocked `cogstatus`/`aistatus` commands may cover
  script and AI state; health, velocity and bins likely still need a hooked trace. Phase 0.5 owns this.
- **Pitch.** `--shot-at` takes a pitch now, but retail's rendered camera pitch is not its `coords` PYR
  pitch (level 1 prints 1.04 and renders at ~0) and `warp` cannot set pitch, so pairs request 0.
  Setting a genuinely pitched retail view is still unsolved.
- **Player pose.** `--warp` puts the port's player at the row's pose (Phase 0.5 item 5, done), so
  scripts and AI react to a body as they do in retail's reference. One engine gap still differs after
  the warp: the port re-probes the floor each idle frame instead of keeping the attachment state
  (retail's catwalk body stays 0.145 above the catwalk model; the port's falls). At the door the
  settled damage state now agrees within 2 health (retail 81 / 0 shields, port 83 / 0 at 10 s); the
  tint itself is ported on both halves. Per-hit timing remains open.
- **Input replay determinism.** Retail frame timing is not ours; T4 needs fixed-step or a tolerance, and
  the harness has no replay of movement yet.
- **Better than SSIM.** Confirmed the PCX is palette-indexed on the software path (above); what remains
  is the port emitting indices. The gate's SSIM floors are the triage version.
- **Renderer tolerance.** Retail's renderer and Bevy will never match pixel for pixel. Per-shot floors
  now live in `tools/parity/thresholds.tsv` (0.55 for spawn against 0.62–0.65, 0.65 for route against
  0.72–0.74); tighten them as renderer parity improves, never below the verified-pair noise.
- **Fixture hygiene.** Keep traces and numbers in the repo; keep retail screenshots out of any
  GPL-licensed distribution unless the existing NOTICE terms cover them. **Round 279:** the per-level
  spawn fixture set is not usable as it stands — `retail-level{4,7,10,15,18}-spawn.png` are all-black
  1440x900 frames (mean luma 0.0) and the other fifteen carry no pose sidecar, so their SSIMs measure
  framing, not fidelity. `target/parity/survey-shots.tsv` (generated from `spawn-levels.tsv`, one row
  per level at its own spawn) plus `port-capture.ps1 -Shots` / `compare.ps1 -Shots` is the harness for
  regenerating them in one windowed session.

### Outside review (2026-11-01) — what the rounds missed

A cold read of the roadmap against the code and the retail harness. `cargo test --release` is green on the
uncommitted tree (218/218) and `--feel` passes; none of the items below is caught by a gate. Scope and
evidence: items 1–3 come from reading the decompile (`sithTime_Advance`, `0x4dd640`), the harness
script and the committed fixtures, **not** from a new retail capture; `gaps.md` and `formats.md` were
searched, not read end to end, so this is a targeted review rather than a line-by-line audit.

1. **Retail walk traces record injected key time, not game time (high — it undercuts every retail speed
   number).** `Invoke-JkWalkTrace` writes `held_ms = i * HoldMs` and its header says "real (== game) time".
   That equality does not hold here: `sithTime_Advance` (`decomp/004dd640`) advances the game by the
   *frame* delta, clamped to [10, 500] ms, and DirectInput is sampled once per frame — while the
   harness's own notes say retail renders **a few frames a second** under dgVoodoo. A 600 ms hold then
   spans 2–4 frames and is quantised by ±1 frame (±25–40 %). The committed fixture shows it:
   `walk_street90` moves 1.28, 0.64, 0.29 units over three "600 ms" segments. **Fix:** read the engine's
   game-ms counter (`DAT_00836c14`, the same field the `.jks` writer serialises — `formats.md` §save
   header; `JK.EXE` is not relocated) with `ReadProcessMemory` before and after each segment and write
   that delta as `held_ms`. Re-capture the walk legs before trusting any speed comparison.
   **Harness side landed (same day):** `Read-JkGameMs` (`retail-lib.ps1` `JkRetail.ReadU32`) writes a
   7th `game_ms` column (engine clock since the start pose; the capture throws if it cannot be read),
   and `trace-compare.ps1` used to switch its time axis to it when every row has one.
   **Re-captured and reverted (round 294): the engine clock is not the movement axis.** Ten legs were
   captured with it: a 3 000 ms hold produced **17 019 ms** of engine clock in 19 s of wall time while the
   body moved its usual 3.7 units, because the clock keeps accumulating through the console dialog and the
   foreground waits. With that axis the port was sampled 5x too late and three legs failed; `held_ms` —
   the span the key is down — is within a frame of the simulated time (the 1.2 u/s rule predicts the
   measured 0.5-0.9 units per 600 ms segment). The axis is back on `held_ms`, the comparator prints the
   engine clock as a drift figure, and the capture keeps writing the column. The committed fixtures remain
   the reference; a fresh capture also showed run-to-run variance on NPC-populated levels (cantina 1.86 vs
   the fixture's 2.59), so re-capturing is not a repeatable substitute.
2. **The hold loop contradicts its own comment** (comment corrected; behaviour unchanged). The comment above `Send-JkKeyDown` says the key is held
   across the whole trace and re-asserted after each poll; the loop actually sends `KeyUp` after every
   segment, so each segment restarts from a coast/rest (plus the ≥120 ms foreground wait). Pick one and
   make the comment and the port replay (`BK_WALK_FORWARD`, held continuously) agree — today they don't.
3. **The walk-speed "match" is a wall match.** `Rules::walk = 1.2` was set from `walk_street90`'s
   1.07–1.23 u/s, an average that includes the decel into retail's stop at x 3.27; `walk_street45`'s
   2.21 vs 2.20 is both bodies stopping at that same point (retail's y never changes on the "45°" leg,
   so it is a wall slide from the first segment, not a straight run). Neither measures speed. Meanwhile
   the port's default forward is **run = 2.40 u/s** (`--feel`). Measure on an unobstructed leg with ≥3
   steady segments *after* item 1 lands; until then the ledger's *player walking* row should read
   "unmeasured", and the `thing + 0x144` hunt may be chasing a measurement artefact.
4. **Frame-time clamp differs** (new ledger row *frame-time clamp*): the port caps `dt` at 0.1 s with no
   10 ms floor; the engine clamps to [0.01, 0.5].
5. **Stale comments in code that describe a different engine than the code ports** (cheap, but they
   mislead exactly the reader principle 2 is for): `thing_transform`'s doc said "Y-up world", "only yaw
   is applied" and "yaw faces (cos a, 0, sin a)", while `thing_quat` builds the full `rdMatrix_Build34`
   PYR basis in JK's Z-up frame with forward (−sin a, cos a, 0); the `Rules` radius note said
   "0.065 × 10 = 0.65" with `MODEL_SCALE = 1.0` and `PLAYER_RADIUS = 0.065`. Both corrected in this
   review. Expect more: grep for "MODEL_SCALE", "ten times" and "Y-up" before trusting a doc comment.
6. **Repo hygiene.** ~4.7k lines across `src/`, `tools/parity/` and `docs/` sit uncommitted, spanning
   several rounds — one bad edit now loses all of them; commit per round as the rules ask. An empty
   `package.json`/`package-lock.json` pair was left at the root of this Rust repo by a stray `npm`
   run; delete it. `main.rs` (26.5k lines) is where principle 5 says fixes should *not* land, and it
   keeps growing — move the next walker/physics change into `collide.rs`/`runtime.rs` rather than
   adding to it. `tools/parity/*.jks` are engine-written retail saves committed to a GPL repo; confirm
   they carry no retail level data beyond state before the next release.

### Where the next session starts

- **Start from the code, not the game (2026-11-09).** Issue #15, then #14: transliterate level 1's
  exit chain from `decomp/` (`sithPlayerActions_Activate`, the `sithCog_SendMessage` family,
  `jkMain_EndLevel`). After that, walk the tick top-down and replace re-derived movement and
  collision with the engine's functions (`sithPhysics_*` 8 of 12 cited in `src/`, `sithCollision_*`
  5 of 18, `sithControl_*` 2 of 23). The bullets below are earlier sessions' notes; where one ends on
  "needs a retail run", that item waits for the user and is not the next task.

- **Issue #14 closes the full-route gate (2026-11-10).** One `--replay` now carries level 1 from
  spawn to `jkEndLevel` — 43 samples over 1512 ticks, byte-identical across two runs — and every
  sample records position, sector, velocity, both bars, both cogs and the mixer's audio state (the
  audio trace's columns, from the same tick). `route-gate.ps1` also checks full-plan coverage, the
  mechanic→engine-function provenance in `tools/parity/routes/level1-route-provenance.tsv` (each
  `ported` row's port symbol is verified, each `deviated` row must carry a ledger entry), and runs
  the audio and encounter gates as prerequisites. The one mechanic still re-derived — the per-thing
  `sighted` substitution — is a ledger entry, not a gate exemption. (Issue #17 later retired the
  other one, the replay's clock fit: the trace's `t_s` is the simulation's own clock now.) No retail
  run was made.

- **The outside review's `game_ms` re-capture is done and its premise was wrong (round 294).** The
  engine clock tracks wall time (17 019 ms for a 3 000 ms hold), so `held_ms` stays the movement axis and
  the comparator reports the engine clock as drift. No walk-speed work should be retuned against an
  engine-clock axis.

- **`walk5_spawn` passes again (round 293), with its height deviation still tracked.** Retail's fixture is
  `target/parity/trace/walk5_spawn-walk.tsv`: it descends 0.22 -> ~0 and crosses sectors 35 -> 33 -> 34 -> 33 -> 24.
  The port now walks 3.09 of retail's 3.73 units (83 %, two sector samples off, the gate's own tolerance) and
  descends onto the lower room's slab. The fix was narrowing the floor sweep's plane fallback: it now fires only
  when **no surface exists** under the body within `height * 1.1` (18Ascend's data gap), not when a real floor merely
  lies below this frame's drop — the wider rule held the body on sector 35's infinite plane and the leg never moved
  a room. Remaining deviation, **re-attributed at round 356**: the leg's `z 0.422` is the *end-position* delta, and it is
  travel length, not standing height. Both sides walk the same direction (about 225 degrees; retail's `yaw` column is the
  stale 135.01, the motion is not) and the port is simply slower over the same 3 s (3.09 vs 3.73 units, 1.03 vs 1.24
  u/s, the gate's own acceleration ramp). At retail's own end point (7.19, 13.36, sector 24) `--floor-at` gives the port
  `floor_under -> -0.0724` against retail's -0.00, i.e. **0.07**, not 0.42; the port never reaches sector 24 because it
  covers less ground. So the floor-surface choice is not the row's cause and this leg's remaining deviation is the
  walker's speed on loose floor, not the floor's scope.
- **Spawn combat: mechanism recovered and ported (round 298).** The engine's sight is **probabilistic**, not a
  cone test: `sithAI_CanDetectSightThing` (`0x4ec140`) builds a chance from the gap (`base 0.5` unless the AI word
  carries `0x200`; a `(distance - 2) * 0.1` falloff capped at `0.6`; `x 0.75` / `x 0.5` for a player's crouch and a
  still stance; `x 0.05` when the target's `thingflags` carry `0x80` and the actor lacks `0x8000`, and `x 0.05`
  when the actor carries `0x800`; floor `0.05`) and rolls it against `rand/32768`. The constants were read out of
  the shipped image (`0x00523060..0x005230a0`: `2.0, 0.1, 0.6, 0.5, 0.75, 0.05, 1/32768`). The roll runs **once per
  instinct pass** — `sithAI_InstinctUpdate` (`0x4e9e90`) arms each instinct at `now + 1000` before calling it — so
  acquisition takes seconds at range. `AISetMode` (`0x500f50`) ORs its argument into the AI word with no
  translation, and `sithAI_Process` skips an actor whose word carries `0x3000`; the shipped scripts set `0x2000`
  (24 calls) and never `0x1000`, so the port's `0x2000` skip was already right.
  The port had the formula (`detect_chance`) but rolled it **every frame** and bypassed it entirely on the
  `LookForTarget` path, which seeded `ai_last_seen` from the cone alone — that memory is what `BlindFire` shot at
  0.02 s into level 3. Both are fixed: the roll is armed once a second per actor (`ai_detect_at`), the scan path
  rolls `can_detect` and latches detection before it remembers anything, and every memory write goes through
  `Runtime::remember(actor, at, why)` so `BK_AI_TRACE` names the handler (`sight`, `lookfortarget`, `sensedanger`,
  `surprise`). Measured on level 3's spawn with `BK_AI_TRACE=2`: the actors that still fire at `0.00 s` are the
  ones whose first roll passed (`ai: 237 fires PrimaryFire ... (time 0.00 s)`), which is the engine's own first
  pass; retail's "no damage over the series" is a draw outcome, not a missing rule. Tests:
  `sight_detection_rolls_once_a_second_not_once_a_frame`, `look_for_target_scans_the_class_view_cone` (now rolls
  with a plainly-visible target), and the turret test pre-latches detection because it is about `TurretFire`.
- **Weapon framing.** `view.base` is `VIEW_BASE` and a test keeps the drawn weapon below the centre line. The claim
  that `--shot` cannot see the viewmodel is **stale and now corrected (round 284)**: it held only because the capture
  lacked the documented flag. `BK_ARM=11 BK_POV=bryv.3do` draws it — the trace prints `viewmodel: drew bryv.3do
  (13 material part(s), sector light 0.88)` and the PNG differs from the same capture without `BK_POV` in **8 843
  pixels (1.12 %)**, bounding box **x 475..565 of 1024 (0.464..0.552), y 540..767 of 768 (0.703..0.999)** — a 91 x 228
  box hugging the bottom centre. What remains is the retail side of the fit: retail's own first-person frame at a
  matching pose, which needs a retail run.
- **Retail *can* boot any level — through the `[Debug]` chooser, not a savegame (round 297).** The
  Single Player screen's `[Debug]` toggle opens a numbered "Choose Level" list in campaign order, and
  `retail-capture.ps1 -StartLevel <N>` already drives it (click `[Debug]`, click the list's first row,
  press `DOWN` `N-1` times — this scrolls past the visible nine — then Ok). It has been used for levels 4,
  6, 9, 12, 13 and 17, and round 297 booted **level 2** with it: `chose level 2 through the [Debug] level
  select`, `spawn| Pos: (10.80, -11.98, 3.02) PYR: (0.66, -99.98) Sector: 22` — the row's requested pose
  exactly. The earlier "blocked on a savegame" conclusion is superseded. The savegame route stays closed
  and is now explained: `jkGuiSaveLoad_PopulateList` (`0x41ddd0`) lists `player\<profile>\*.jks` and
  **skips names starting `_JKAUTO`**, while the profile is bound only when a player is chosen, so a fresh
  main-menu Load screen is empty by design. `retail-capture.ps1` now seeds `player\Lee\save0000.jks`
  from the freshest autosave before the cleanup deletes them, for the cases that route still needs.
- **Level 2's spawn pair is graded and its deficit is lighting (round 297).** `level2_spawn` (retail pose
  verified) compares at **SSIM 0.3705 (2.01 dB)**, mean abs diff 23.8/255 — the geometry, the tower lights
  and the floor line all agree; retail's frame is far darker and has no HUD in that moment. That is the
  *lighting* ledger row, not a framing or pose error; the number is now the row's baseline.
- **Round-284 note, kept for the record: retail cannot start a level from the command line.** `-JkArgs
  '-level,15maw'` exits JK.EXE with code 3 before its window appears, the same result `docs/gaps.md` records for
  `02narshadda`; and a row without it silently photographs **level 1** (the harness's `level` field is the row's name,
  not the booted level). The trap is closed: a pose miss above 5 units now throws instead of writing a fixture, the
  sidecar records `pose_verified`, and `series-gate.ps1` SKIPs an unverified pose. The unblock is a **savegame recorded
  in the target level**, which `src/jks.rs` already writes, loaded through retail's own load screen (`-Keys` exists).
  The savegame route is itself blocked one step further on: the patched scratch save is valid (the port's reader shows
  `level '15maw.jkl'`, 452 KB, 7 704 records) and the harness reports `patched the savegame to boot 15maw.jkl (level
  number 15)`, but retail's **Load Game menu lists no savegames at all** — with the patch and without it — while
  `saves/` holds `autosave.jks`/`quicksave.jks` and `player/Lee/save0000.jks` exists. Next step: find what retail reads
  to build that slot list (profile `Lee.plr`? a slot index?) or reach the level by the campaign transition. Until that
  lands, the level-2 spawn refit, the per-level spawn survey and the level-14 cutscene grade stay open.
- **Cutscene comparison — closed as not automatable (round 284).** Level 14's intro camera is exact against
  `macamera.key`, but retail cannot be brought to that level by any of the three routes below — **except through the
  `[Debug]` level list, which round 297 proved open** and which has since booted levels 2, 4, 6, 9, 12, 13 and 17 (see
  the bullet above): this row's "not automatable" verdict predates that and applies only to level 14, which has not been
  driven through it. The other two are proved closed: the command line (`-JkArgs '-level,15maw'` exits JK.EXE with
  code 3 before its window appears; `docs/gaps.md` rounds 60-61) and the **Load Game menu** (empty save list with and
  without a patched `player/Lee/save0000.jks`, while `saves/` holds `autosave.jks`/`quicksave.jks`). Retail capture
  stays user-invoked, so the level-14 leg remains a session task, not an automated one. The timestamps that made this
  row gradable stay in the tooling (`series_times_ms`, `series_span_ms`, and the gate's measured-span capture, proved on
  a 7 200 ms sidecar), so any leg that *does* have a retail series grades on its own interval. The port side of this row
  rests on `macamera.key` rather than on a retail frame — stated as the tradeoff, not as a pass.
- **The film's frame and colour are settled, and the pair is gated (round 310).** The still-open item
  from round 309 (`--film-dump` / index-to-content / colour) needed no new instrument: the frame index
  was already right, the palette already matched ffmpeg's Smacker decode of the same frame exactly, and
  the colour difference was Bevy's default `Tonemapping::TonyMcMapface` applied to the UI camera. With
  `Tonemapping::None` on that camera, the port's `BK_FILM_HOLD=147` crawl frame is byte-identical to
  retail's captured frame (0/307,200 pixels, bbox 44,160..595,244), and `tools/parity/film-gate.ps1`
  gates it (SSIM 1.0000, floor 0.99). The menu pair moved up with it (0.9521 → 0.9661). Two film-path
  bugs came out of making the pair deterministic: the 32-bit helper was called with the frame count in
  its flags slot (and `SmackGoto` cannot seek — it repeats one buffer), and every film shared one
  decoder prefix, so a held frame could be read from an earlier run.
- **The draw gate's three route failures were the ambient-base lighting rule, and are now attributed.**
  The pre-merge commit reproduces the recorded numbers exactly; the merged rounds' engine-derived
  ambient base darkens level 1 by ~5 luma and moved the route MAD past the old floors. The rule stays
  (level 2 went 1.99x → 1.02x of retail's mean under it), the floors were re-derived from the A/B in
  `thresholds.tsv`, and level 1's residual is the *lighting* ledger row's open term — the next rung
  there is a per-surface predicted-vs-rendered comparison on that view, not a global constant.
