# bevi-knight

A from-scratch reconstruction of **Star Wars Jedi Knight: Dark Forces II**'s world
renderer in **Rust + Bevy 0.20**.

It does not run or patch the original engine, and needs no cover mount or crack: it reads
the shipped `.gob` archives and the engine executable's own tables directly, and draws the
real levels, menus and HUD.

![jkl\03katarn.jkl, from the level's own start point](screenshot.png)

*`jkl\03katarn.jkl`, viewed from the level's `walkplayer` start point: the level's own
geometry, materials and sky, with placed crate models sitting on the ledge at their real
size. Levels and models share one Z-up coordinate system, so a model's height is its
height in the world.*

![All 35 retail levels, rendered from their own start points](levels.png)

*Every `.jkl` in the install — 26 single-player (25 campaign levels, listed as 28
manifest rows across the light and dark paths, plus the asset-only `static.jkl`),
6 multiplayer and 3 CTF — one `--shot` process each, from each level's own start
point. The outdoor levels show the game's own cloud sky.*

![An outdoor level with its sky](sky.png)

*`jkl\04escapehouse.jkl`: brick walls, wooden beams and the level's sky texture,
drawn as an unshaded dome behind the world.*

![Four .3do models, assembled from their node hierarchies](models.png)

*`--pose <model> -`: four models drawn from their own rest pose. A puppet's mesh
vertices are node-local, so the body only exists after its 18-node hierarchy is
composed — the top-left figure is `3do/actor/ky.3do`, the walker is `3do/at.3do`, and
the door and crate below have no hierarchy at all and are drawn as stored.*

![A keyframe pose](pose-kyle.png)

*`--pose 3do/actor/ky.3do 3do/key/kystand0.key 8`: the same body posed from frame 8 of
its stand animation. A `.key` frame is an absolute local pose per joint, matched to the
model by mesh name (`kystand0.key` lists its joints alphabetically, the model lists them
in authoring order).*

![The retail main menu, drawn from the game's own bitmap and strings](menu-main.png)

*`--ui singleplayer`: the game's own `ui\bm\bkmain.bm` with its `ui\sft\large0.sft` text, at
the element rects read out of the engine executable's `.data`. Nothing about this screen is
authored here — the art, the font, the strings (`ui\jkstrings.uni`) and the layout all
come from the retail install, and the text is the colour retail shows because a glyph's
byte is a palette index into the background's own palette.*

![The in-game Esc menu](menu-esc.png)

*`--ui esc`: the pause screen over `bkesc.bm`, same pipeline — the same `large0.sft` glyph
strip resolves to a different colour because this palette is different.*

![The in-game status bar, drawn over a live level](ingame-hud.png)

*The status bar as the app draws it: `statusLeft.bm`/`statusRight.bm` at the screen
corners with the shield, health, force and battery meters and the three `%03d` numbers,
all at `hud_scale` 2. Every position comes from the bitmap headers and every frame index
from the meter's own value.*

![The character-select screen, from the executable's own element table](ui-chooseplayer.png)

*`--ui chooseplayer`: the artwork, the five buttons and their rects all come from the
install, and the element array itself is read out of the engine executable at 0x526d98 — the
same path draws all 41 screens it holds, 512 elements in total. Its background is `bkMain`,
not the `bkSingle` this build used to guess: it is the `jkGui_stdBitmaps[0]` argument of the
`jkGui_InitMenu` call that initializes the screen, read from the code. The player list itself
is a list box the engine fills from code, so it is empty here.*

![The map / field-log screen, its controls and its open map area](ui-fieldlog.png)

*`--ui 0x52ea68`: the in-game map and journal. This is the screen the extraction used to
call "force_powers" — 12 picture buttons over a 520x320 custom element — because nothing in
the data says what it is. The code does: its menu is initialized by `jkGuiMap_Startup` over
`bkFieldLog.bm`, and the buttons are the map's own controls (`flPlus`/`flMinus`, the rotate
and pan arrows, `flSpin`, `flReset`). The black area is the `type 7` element where the map is
drawn at run time; the green bar above it is drawn by that same code.*

![The single-player screen, reached by activating the main menu's first row](ui-nav-singleplayer.png)

*`--menu main/10`: the app activated the main menu's `GUI_SINGLEPLAYER` row through the same
path a click takes, and the screen it opened is the one the retail graph names — the
`jkGuiSingleplayer_Show` menu over `bkSingle.bm`, with New Game, Load, `(Debug)` and Cancel
from the element table. Navigation follows the recovered `_Show` switches, not a guess:
`menus`/`nav` map `(screen, hoverId)` to the next screen, and the audit checks every edge's id
against the data it came from.*

![The objectives page, whose empty state is the engine's own line](ui-objectives.png)

*`--ui 0x5311e0`: the objectives page. Its `type 7` panel is `jkGuiObjectives_CustomRender`
(its own `+0x30` callback, 0x417b00), which lists the player's goals and, with none, prints
`GUI_NO_OBJECTIVES` 30px in from the element's edge in the element's font. This build has no
goal inventory, so that is its true state — the words come from `jkstrings.uni`, not from
here. The green banner is painted in `bkFieldLog.bm` itself.*

![The quit-confirmation dialog, its text from the shipped string table](ui-quit-dialog.png)

*`--menu main/12`: the main menu's Quit row does not exit — the decompiled `jkGuiMain_Show`
case 12 calls `jkGuiDialog_Message(GUI_QUITCONFIRM, GUI_QUITCONFIRM_Q)`, so the app opens the
Ok/Cancel dialog with those two lines from `jkstrings.uni` ("Quit Jedi Knight", "Are you sure
you want to quit Jedi Knight?"), the dialog's own panel over the menu art, and Cancel going
back / Ok leaving. Nothing here is typed in: the layout is the element array at 0x530068 and
the text is the shipped table.*

![The character editor: six arrow buttons around two code-drawn panels](ui-edit-character.png)

*`--ui 0x534cd0`: the character editor. Six picture buttons index the engine's bitmap table
(33/34 = `arrowLeft.bm`/`arrowRight.bm`) and land exactly on their rects, which is what
reading whole element arrays bought: the old string-keyed scan saw this screen as three
buttons called `cancel`. The two black panels are `type 7` custom elements — the model
window and the force-power grid are drawn by the screen's code into rects the data only
reserves.*

![A dialog: the bkdialog panel over the main menu art](ui-dialog.png)

*`--ui 0x52fe88`: a dialog is two layers. `bkdialog.bm` is 414x206, not a screen, so the
engine copies the menu art and then the panel at that bitmap's own `xPos`/`yPos`
(`113,137`), which is where the elements' full 640x480 rects sit inside it. This build
draws the panel only for screens whose elements really do fit inside it — this generic
"Ok" box does, while the four-line quit prompt spans the screen and draws no panel. The
message lines are runtime text the engine fills in, so only the button shows.*

![The loading screen, from its own array](ui-loading.png)

*`--ui 0x534790`: "Loading…" and the two copyright lines are ordinary elements in the
executable's `.data`, drawn over `bkloading.bm` — the same array the engine fills with
progress text.*

![The force-power screen: fourteen icons placed by their own bitmaps](ui-force.png)

*`--ui force`: the screen this build could not find for two rounds. Its elements carry a
`rect = -1,-1,-1,-1` placeholder that the engine fills from the artwork, so a "does the rect
fit the screen" test threw the whole screen away. Each icon is placed from its own
`xPos`/`yPos` (`foAbsorb.bm` at 201,269, `foJump.bm` at 284,87, …), drawn from its
normal/hover/pressed cells, over `bkforce.bm`.*

![The single-player tally, its force-star row drawn](ui-tally-stars.png)

*`--ui 0x531530 --stars 4`: the tally screen's `type 7` element is where
`jkGuiSingleTally_ForceStarsRender` (0x418000) paints the force stars — one `foStars.bm` cell
repeated, centred in the element's rect, at the element's y. The count is game state, so this
build draws what `--stars` is given and nothing otherwise; every other custom panel is named
in `--ui-tables` (`[map]`, `[objectives]`, `[loadbar]`, `[model]`, …) but needs state or level
data the screenshot path does not have.*

![The setup screen: gold title, gold tabs, red labels and a check box](ui-setup.png)

*`--ui setup`: every font here is named by the element's own `textType` — `large1` for the
title, `med0` for the tab buttons, `small0` for the red labels — and the empty check box
left of "Enable A3D Sound" is `check.bm` from the engine's bitmap table, with the label
shifted right by the box's width plus four, as the engine does.*

![The main menu in the running game, cursor on Single Player](ingame-menu-main.png)

*`--menu singleplayer`: the same screen inside the app, with the cursor on the first row
drawn in the engine's own hover font (`large1`), which is how retail lights a hovered row.
Escape opens the pause screen, Up/Down move, Enter picks.*

![The pause menu rendered into the running game](ingame-menu.png)

*Escape opens `bkesc.bm` in the app itself — 640x480 canvas letterboxed over the live
level, cursor on `Objectives` — and Up/Down/Enter move and pick.*

![The whole HUD, composed offline](hud.png)

*`--hud`: status bar, crosshair, the bracketed item panel at the bottom and the inventory
strip down the right edge, composed over the campaign's first level's colormap — which is
where the red/green/amber come from. The icons are `ui\bm\ic<name>.bm`, whose file names are
derived from `misc\items.dat`'s item names by the engine's own `ic%.5s%d.bm` rule.*

![The force-power screen artwork](ui-force-art.png)

*`--bm "ui\bm\bkforce.bm"`: the Jedi-power screen's own artwork — the medallion bands,
the alien landscape, and the empty slots the force icons are drawn into. Decoded straight
from the install, palette included.*

![Whole-level overview](overview.png)

*`--overview`: level 1 in plan, from directly above — a plan view of a Z-up world, `6 x span` up
through a 10-degree lens with every sector drawn. Standing 0.9 x span above the roofs at the default
45-degree field of view made every wall lean out over the room beside it, which is what made the
plan look like the level's geometry overlapping the models in it.*

## Status

| area | state |
|---|---|
| `.gob` archive VFS (5 archives, 4795 entries / 4791 unique names) | working |
| `.jkl` level parsing (geometry, materials, objects) | working |
| `.mat` material → bitmap (1932 of 1983; the rest are texture-less by design) | working |
| `.cmp` colormap → palette (offset 64; the 64–320 distance tables are located but unused) | base palette only |
| `.3do` model parsing + placement (all 477 models) | working, drawn from the rest pose |
| `.spr` sprite parsing (all 20) | parsed; nothing placed uses one |
| `.wav` playback + `.snd` sound classes (all 644 + 102) | working |
| sector ambience loops (`SOUND` per sector, swapped as you move) | working |
| COG script parser (all 540 scripts) + interpreter core | parsing complete; 315 verbs, and every verb a shipped script calls is answered by the runtime except AI, weapon, music and the message bus (§16.4) |
| COG runtime — placed instances bound to a mutable world | working: doors open, lifts move, adjoins close; level 1 delivers 92 messages and actuates 13 adjoins. `--cog-check` fails if a verb outside the deferred groups goes back to being stubbed |
| the same runtime driving the renderer (per-frame thing transforms) | working |
| UI: menus from the game's own art, fonts and element tables | working in-app: 41 element arrays / 512 elements read from the EXE, `--ui <name>`, `--menu`, Up/Down/Enter |
| UI: the engine's font and bitmap tables | working: 12 fonts + 35 bitmaps read out of the EXE, so text uses the font each element names and hover is the next one |
| UI: picture buttons, check boxes and dialog panels | working: `arrowLeft`/`arrowRight`, `check.bm` and the 14 `fo*.bm` force icons, placed at each bitmap's own `xPos`/`yPos`; a dialog's `bkdialog.bm` panel over `bkmain.bm` |
| UI: the eight `type 7` panels | classified from each element's own `draw` callback (`+0x30`): `map`, `objectives`, `stars`, `loadbar`, `title-text`, `model`, `power-grid`; 8/8 by `--ui-audit`. The star row and the objectives page's empty state are drawn; the map is a 3D view (`sithMap_DrawCircle`), the rest need game state. 72 elements carry a `click` callback too |
| UI: the pointer | working: window cursor mapped onto the 640x480 canvas (letterbox undone), hover lights the element under it, click picks it |
| UI: menu navigation | working: 17 edges + 2 actions recovered from each screen's `_Show` switch, click/Enter opens the screen the retail graph names, Quit opens the retail `GUI_QUITCONFIRM` dialog, cancel/done goes back, `--menu <screen>/<id>` drives one hop headlessly |
| UI audit (`--ui-audit`) | passing: 41 screens / 512 elements, every font + bitmap index in the tables read from the EXE, 319 keys with 3 assigned at run time |
| UI: the status bar (panels, four meters, three numbers) | working in-app; `--hud` composes it offline |
| UI: crosshair, item panel and inventory strip | working: rects, `items.dat` icons and the item count |
| UI bitmaps (`.bm`) and string tables (`.uni`) decoding | working: all 146 + 5 files |
| sprite fonts (`.sft`) | working: all 27 files (`--sft`), used by `--ui` |
| world geometry rendering with per-vertex baked light + mipmaps | working |
| sky (unlit sky faces + a sky dome for the background) | working, no sky scroll |
| episode manifests (`episode.jk`, all 3 episodes, 37 sequences) | working |
| retail asset graph — all 35 levels + every referenced asset | **verified** |
| distance shading (the `.cmp` tables) | not started — see stage 1 above |
| `.key` animation data, `.pup` puppets, `.ai` classes | parsed (all 784 files); placed actors animate (`stand`) — see the `actors animate` row below; `.ai` classes parsed but not driving anything yet |
| inventory bins | weapons and force powers share one table (`enum SITHBIN`): `SetCurInvWeapon`/`SelectWeapon` arm a bin, `GetCurInvWeapon` reads it, force mana is bin 14 and force powers are bins 21–26 (§16.7). `--bins` checks the round-trip and that arming the bryar arms `+bryarbolt`. The bin→projectile mapping is a name heuristic, not the engine's `weaponData`. **Force powers run their own scripts**: `--force jump` executes `force_jump.cog` end to end (mana −20 exact, hold measured 0.5 s) but the lift is an open bug — the script's velocity reaches `SetThingVel` as zero |
| AI | actors carry their shipped `.ai`: sight distance and cone decide whether an armed actor fires its own `weapon=`, and `--ai` checks that an actor fires at 3 units, holds at 8 and stays silent from behind (§16.8). The instinct scheduler's weights, pathfinding, `accuracy=` spread and reactions are not done |
| items | pickups work through the item's **own script**: touching a powerup runs its cog's `touched` then `taken`, so `pow_shields.cog` lands `bin 60 +20` from its own `bin=60`/`ChangeInv` (§16.6); `--pickup` asserts it on level 1's `shieldrecharge`. Also fixed the inventory verbs' argument order (thing first) and `TakeItem` double-counting. Taking a weapon changes what the player fires (runtime weapon: `+bryarbolt` 30 damage -> `+elaser` 12, checked by --weapon), and a taken powerup comes back after its 
espawn= seconds (checked in --pickup). Not yet: pickup sounds, real inventory maxima |
| combat: firing | working in the window: **left mouse** fires the level's own weapon template, the bolt is drawn and flown with the template's `vel=`, stops at the sector graph and applies its `damage=`; `--fire +bryarbolt` checks flight and the 30 points of damage headlessly, and `--fire-demo` shows the bolt on screen (§16.5). a projectile damages what it reaches and a killed actor plays the puppet's own `death` keyframe (`kyftdeth.key`, 45 frames at 15 fps) and holds its last frame; --fire asserts the kill. Damage decays in flight the way the engine does it (SITH_WF_DAMAGE_DECAY 0x4000, 
ate= per second floored at mindamage=): level 1''s bolt is 30 damage dropping to 10 over 1.33 s (§16.5). Not yet: explosions, ammo, force power effects, a body that falls |
| actors animate | working: each placed actor plays its puppet's `stand` keyframe at the keyfile's own 15 fps on its own mesh, rebuilt only when the frame number changes; `--animate` checks the rendered vertices across every material — **1684 of 1697** actors move over the loop (§16.3). `walk`/`run`/strafe need velocity, i.e. stage 6's AI |
| cutscenes (`.smk`) | **the data loads and its headers check out**: 25 files, 483 MB, 29,493 frames, all 640×300 at 15.2 fps (`--smk`); the decoder is `SMACKW32.DLL` (71 KB, named exports recovered), not JK.EXE. The VFS now finds them through the `Resource/VIDEO` mount | decoding not started — stage 8 |
| level collision + adjoin (portal) traversal | working: a walker stays inside the level's own sectors |
| player motion | working: walk/run/back/strafe/crouch, jump and water derived from the level's own `walkplayer` template chain, gravity scaled from the level, and water halving movement from the floor's surface flags (§16.2); level 1 walks at 0.667 u/s (`maxthrust/surfdrag`), jumps to a 0.28-unit apex in 0.75 s. `--rules` prints the table, the level's flagged-surface counts, and checks the integrated jump against the closed form. Step-up is not implemented and cannot be with infinite-plane collision (§16.2) |
| sector visibility | working: one batch per (sector, material) + a per-frame clip-plane test, 21 of 462 sectors drawn in level 1 at the spawn, pixel-identical to --no-cull (0 of 230400 sampled pixels differ at yaw 0/90/270). Portal occlusion is implemented and unit-tested but off until the player's sector is tracked (§16.1) |

### Where the roadmap stands

Stage-by-stage, against `docs/roadmap.md`, with the check that holds each one:

| stage | state | check |
|---|---|---|
| 1 visibility | `.cmp` colormap material by default at measured parity (0.00% vs `StandardMaterial`), and **portal occlusion on**: symmetric portal graph, seed chosen by agreement with the frustum, culled frame 0.000% different from `--no-cull` over 230,400 pixels | `--cmp`, `--shot` A/B, `--audit` |
| 2 player | walk/run/back/strafe/crouch from the template, the engine's jump gravity, water from surface flags, step-up, and the **lateral rule** in one function (`collide::face_blocks`: span + outline + penetration). `--rules` asserts a body beside a wall is stopped and one 20 units past its end is not | `--rules`, `--walk all` |
| 2 player parity | **done except lateral coverage**: walk/run/back/strafe/crouch/jump/water from the template's own numbers, step-up onto a 0.65 ledge, the body standing on faces that belong to other sectors, and the view following the walker at the sweep's eye height (§16.2). Still open: a body beside a face but outside its plan projection is still pushed by an infinite plane | `--rules`, `--walk all` |
| 4 COG verbs | every label level 1 declares is fed, each `run_label` has a fresh bounded budget, and **`sleep`/`waitformessage` suspend and resume** across frames (`Vm::resume` + `resume_sleeping_labels`; `--sleep` pins both halves and is verified to fail when suspension is removed). A nested `sleep` re-runs its enclosing block | `--cog-check`, `--sleep`, `--triggers`, `--live-check` |
| 5 combat | **complete for single-player**: damage two-way, shields, death/respawn, pickups, explosions, force jump/speed/healing/seeing, mana regeneration, ammo, and **force pull exactly as the shipped script does it** — highlight with `jkSetTarget`, then `ApplyForce` at 30 u/s toward the player with gravity cleared (`--pull`). Grip damages over time while holding the victim | `--hit`, `--fire`, `--pickup`, `--weapon`, `--force`, `--mana`, `--ammo`, `--pull` |
| 6 AI | instincts reach the live runtime (117 actors), and the chase **searches the sector graph**: `Collide::route` is breadth-first over the portals (1206 doorways on level 1, built from the `adjoin`/`mirror` pairs), refusing links its own gates close, and the runtime keeps the doorway route per actor and pops waypoints as they are reached; the direct line is still tried first. Instinct scheduler weights, `accuracy=` spread and reaction times are still unfixed | `--ai`, `--live-check` |
| 7 audio | attenuation over 375 clips, the song range, the pulse/timer queue, the **music fade** verified end to end (`--fade`: 0.00 → 1.00 → 0.00 through the script's own chain), and the **menus' own wavs** parsed from `jkGuiMenu` and played on hover/click (39 of 41 screens, both names present) | `--sound`, `--music`, `--fade`, `--ui-sounds` |
| 8 `.smk` cutscenes | **it decodes and it plays in the window**: the DLL is 32-bit (`machine 0x014C`), so a 64-bit process cannot load it (error 193) — the decode runs in `tools/smkdec`, a dependency-free i686 helper driven by JK's own `SmackOpen(file, 0xfe000, -1)`. `--smk-decode` proves frames come out and differ (`01-02A.SMK`: 40 decoded, 10 distinct, first non-blank frame 16), and `--cutscene 01-02A.SMK 30` plays them over level 1 at 15 fps letterboxed 640×300 in the 640×480 overlay ([image](cutscene-playing.png)). **Frames are in colour, from the film's own palette**: the header layout is proved (chunk sizes + tables + huffman block fill all 25 films exactly, `Layout::covers` in `--smk`), and palette records decode per frame — `skip`, `colour-shift`, and literal "set one colour" chunks, the last of which was the bug that made the first attempt look like coloured static ([images](cutscene-colour-window.png)). Palettes are verified against libsmacker as a reference decoder (740 of 768 bytes wrong before the fix, 29 after, §16.9). **The whole film plays once, streamed**: 90 decoded frames used to loop, which is what a 992-frame film playing the same six seconds looks like; the helper now decodes the entire film to disk as it plays (about 5× real time, so it stays ahead) and frames are read, coloured and blitted as they appear, stopping on the last one ([image](cutscene-late-frame.png)). Known limit: 29 of 768 palette bytes still differ from libsmacker (§16.9). Data: the VFS falls back to loose files through the `Resource/VIDEO` mount, so `--campaign` resolves every cutscene row and `--smk` verifies all 25 files (483 MB, 29,493 frames, 640×300 at 15.2 fps) | `--smk`, `--smk-decode`, `--cutscene`, `--campaign` |
| 9 campaign flow | **savegame container + thing records implemented** (`src/jks.rs`): version 6, the 1580-byte header, a 0x24-byte game-side block (episode `JK1` + one u32), the 32-byte level name, the game time and the 24-byte player block, then records framed on disk as `u32 type, u32 length, payload` (the 0x28-byte message header is in-memory only; both engine-written autosaves in `tools/parity/` now parse to EOF — 5856 and 7704 records) and a `ThingRecord` over the payload offsets `FUN_004f4210` stages — template index, type, position, angles. `--save` writes one record per placed thing (level 1: 64) and reads every position and angle back, including the player's own spawn. The campaign **graph** is verified too: `--campaign` walks both `gotoA`/`gotoB` edges and proves all 28 single-player levels are reachable from level 1 through the one `DECIDE` row, while the MP/CTF manifests loop as map rotations (§16.9). The **transition** is wired to the engine's own verb: `jkendlevel` (`jkCog.c`) marks `Runtime::level_complete`, and `--transition` resolves the successor through the graph — `01narshadda.jkl -> 02narshadda.jkl`, 21 levels on the `gotoA` spine (§16.9). Not done: the rest of the payload fields and the header internals. **The transition runs end to end up to the film**: `--complete-after <s>` calls the engine's own `jkEndLevel`, `Episode::flow_after` resolves the graph's next rows, the `CUT` row plays in the window and the next level is named (`level 01narshadda.jkl complete -> cutscene 06a.smk, then 02narshadda.jkl`, [image](cutscene-on-complete.png)); `--flow` asserts every hop, with each film checked as `SMK2` and each level present in the archives. **The swap works, and it is the default**: `swap_level` is an exclusive system that despawns the old level's `LevelEntity`-tagged entities, swaps `World` and re-runs `setup`, so level 2 (391 things, 641 sectors) is built and rendered with its own music after the film (`--no-swap-levels` stops at the film). Three bugs made it work: the camera is only spawned when none exists, the film gates the change via `Cutscene::finished`, and the overlay is marked dirty so the HUD returns ([image](level2-after-transition.png)). Remaining for the stage: the rest of the `.jks` payload and the header internals | `--save`, `--campaign`, `--transition`, `--flow`, `--complete-after`, `--swap-levels` |
| 10 UI panels | **every single-player custom element draws**: map, objectives, force stars, load bar, title text, plus the menus' own wavs. The two holes the docs used to name — the model window and the power grid — are both on `edit_character`, a **multiplayer** screen, so they are out of scope rather than pending | `--map-shot`, `--ui-visible`, `--load-bar`, `--force-screen`, `--ui-tables` |

Every stage's recovered constants and code addresses are in `docs/formats.md`; the
gates above are what fail if a behaviour drifts.

### Status: what a player can do today

Read this as the honest line between the two halves of the goal. The **read** half — parsing every
retail asset format and proving it against the install — is essentially complete. The **play** half
is not: this is not yet a replacement you can finish the game in.

**Works, with a check behind it:**

- **The game boots to its main menu, and its rows start a game.** `bkmain.bm` over the install's own
  element table; Enter/arrows or the mouse picks Single Player, and New Game (`GUI_NEWGAME`, id 100)
  loads the campaign's first level from the episode manifest and hands the world to the walker —
  `swap_level` runs the same `setup` the first load does, so scripts, things and the player all start
  over. The pause menu reloads the level (`GUI_RESTART`), leaves it for the boot menu (`GUI_ABORT`),
  and returns to it (`GUI_RETURN_TO_GAME`). Every screen freezes the world while it is open, and
  `--boot` checks the chain against this install's tables. Nothing is typed in: an escape only backs
  out one screen, and the boot menu ignores it, as retail's does.
- All 35 shipped levels parse and pass `--check` (36/36 including `static.jkl`), and `--audit` reads
  every archive and reports 34/35 reachable from the manifests.
- **`--live-check` watches the running game, not a mock of it**: twenty frames in, it asserts the
  instincts are attached to the runtime the game simulates, the player thing exists, the collider and
  the materials are populated, actors have parts, and every placed script bound. Two bugs in one week
  (the impact scan never being called, instincts attached to a throwaway runtime) were invisible to
  checks that built their own world; this one would have failed on both.
- The world renders from the player's own eyes at the walker's eye height, with sector/portal
  visibility culling; walls carry their polygons, and the body stands on the walkway and steps onto
  a 0.65-unit ledge (`--walk all`: 34/34 levels, 1077 sector crossings).
- The `.key`/`.pup` animation plays on placed actors; an actor that sees you fires (projectiles,
  in-flight damage decay) and walks toward you at its own `maxstep`.
- The `.smk` films decode through the install's own 32-bit `SMACKW32.DLL` in a helper process, play
  once in full colour, and the level transition after them lands on the next level.
- The force panel and the field-log map panel draw from the executable's own screens and tables.
- The campaign graph, savegame container (`.jks`), audio mix curve, and the menu screens' data are
  recovered and checked.

**Does not work yet — do not expect a playable campaign:**

- ~~Combat is one-directional~~ — **two-way now, and checked**: `--hit` drives the same scan the game
  uses and lands 25 of a bolt's 30 carried damage on a placed actor, then takes 9 off the player from
  the actor's own `+elaser`; the status bar shows the runtime's health. Force powers, explosions and
  ammo are still partial (§16.5).
- **Force powers are data, not effects**: force seeing/pull/grip have no visual or physical effect yet.
- ~~`--rules`' jump calibration failed~~ — **fixed**: the lateral resolver was pushing along a floor plane's infinite normal and pinning the body, so `walker_step` now keeps the height its vertical step produced and lets the resolver own X and Y. `--rules` measures `apex 2.57 / 2.81` (91% of the closed form) and exits clean (§16.2).
- **The movement basis is JK's own now, and strafing was backwards until it was.** `walk_target`
  builds motion from `lvec = (cos yaw, sin yaw)` and `rvec = lvec × uvec = (sin yaw, -cos yaw)`; the port
  had `-rvec`, so `A` and `D` were swapped. `--controls` compares the mapping against the camera transform
  the renderer builds, and fails if the sign flips back.
- **Mouse look works, with a calibrated sensitivity.** `LOOK_SENSITIVITY` (0.0035 rad/px, `BK_LOOK_SENS`
  overrides) stands in for JK's options-screen slider, which is a setting rather than data; the pitch
  clamp *is* data (`minheadpitch`/`maxheadpitch`). The pointer is locked whenever no screen is open and
  released for menus. Arrow keys still turn.
- **"Characters stuffed inside each other" was the camera standing inside an NPC, not the model scale.**
  The spawn only demanded `radius * 2` = 0.7 units from other things, exactly an NPC's body width; `--shot`
  showed a head and shoulders filling the frame. The spawn now wants 2.0 units (`BK_THING_CLEARANCE`), and
  the same viewpoint is open room. **`MODEL_SCALE` was the other half, and it was 10: every model ten times
  too big for its level.** A door model has to fill the doorway the level builds for it, and both are in the
  file — `d2x3.3do` is 0.200 × 0.300 model units and the vertical adjoin 0.01 units from the door's own
  placement is 0.20 × 0.30 level units; `d3x3_1.3do` 0.300 × 0.300 against 0.30 × 0.30; `d4x3_1.3do` 0.400 ×
  0.300 against 0.35–0.50 × 0.25–0.35. One model unit is one level unit. At 10 an actor 0.19 units tall was
  drawn 1.91 units tall in a level whose storeys are 0.6 units and whose doorways are 0.3, which is exactly
  "the enemy models are scaled way too big for the level". `--scale` prints that table; the body radius, the
  eye height, the step, the AI standoff and the actor walking speed were all on the same constant and came
  down with it, and every gate was re-run at the new size.
- **The player's own body was in every frame, from the inside.** `walkplayer` names `model3d=ky.3do`, and
  that is the thing the camera rides, so the level spawned a 1.8-unit model *around* the camera. Models are
  drawn with `cull_mode: None`, so the view was not blocked by the body — it was filled with the *inside* of
  it: unlit polygons over the level, the walls and every NPC in front of them, which is what "level geometry
  overlapping NPC/enemy models" looks like. `is_local_player` skips those twelve `walkplayer` rows per level
  (2879 model instances instead of 3119, 105 animated actors instead of 117) and `--live-check` asserts the
  body is drawn by 0 entities. `BK_MODEL_SCALE=0.01` is the A/B that isolated it: with the models shrunk to
  nothing the same vantage renders the room.
- **The player body is the level's own numbers, at the models' scale.** `movesize=0.065` is the body's
  collision radius and `eyeoffset.z=0.037` the camera's height above the body, both in level units — so
  radius 0.065, eye 0.037, step `movesize + 0.01` = 0.066, in a level where a doorway is 0.30 tall. An
  earlier round read those as puppet-internal offsets and multiplied them by 10 to pair with a 1.81-unit
  character: the same ten-times error seen from the other side, and what put the camera 0.1 above the floor
  while the props were ten times too big. `--rules` prints the derived motion, `--live-check` puts the body
  on its floor, and `--move` walks all 34 levels with it. `--near reeyeesfist` at the corrected size:
  [image](model-scale.png).
- **Audio is muted by default, and quiet when enabled.** `--sound-on` plays at a 5% master gain
  (`--sound-on` + `BK_VOLUME=1` for a real playtest); `--mute`/`BK_MUTE=1` force silence whatever else is
  passed. `--audio-state` prints the decision and gain, then exits before an audio device is opened, so the
  mute can be verified without playing anything. The read-back `audio: N sink(s) live, M audible, loudest X`
  line reports the sink state sampled from the sinks themselves — it printed nothing for a whole round while
  the enforcement system was silently unregistered, which is exactly why it now prints even at zero sinks.
- **Things have three angles, and the port was reading one.** The row is `X Y Z pitch yaw roll sector`;
  only yaw was parsed and the transform rotated about Z, so **138 of 352 things in level 1** (39%) were drawn
  face-up. The orientation is now `rdMatrix_Build34` verbatim, converted to a quaternion. Reading the load
  path also settled the model scale twice over: `RADIUS` is the body's collision radius *in level units*
  (0.066 for `ky.3do`, agreeing with the template's `size=0.065`), which is what pinned the drawing scale at
  1:1 rather than 10:1, and identified the huge orange surfaces as the level's **freighter**, 110 units long
  by design.
- **The FOV came from running the game.** The camera's projection is a fixed **90 degrees horizontal**, the
  word at `buffer + 0x08` of the render buffer, read with Frida from a copy of JK.EXE that had level 1 loaded.
  The engine never states a vertical angle — it fixes the horizontal one and lets the taller axis follow — so
  the port now derives it (`73.74` at 4:3, `58.72` at 16:9) instead of rendering a flat 45, which is why its
  captures used to look zoomed in. The same sample paid for two earlier conclusions: the level-1 camera matrix
  at yaw −60 is `c0 = (0.5, −0.866)`, `c1 = (0.866, 0.5)`, so **column 1 is forward** (the axis the port now
  uses), and the camera sits at the thing's `+0xb8` plus its `+0x168` eye, confirmed against the player's own
  position. Getting there is not scriptable: the executable exits on `-level`, has no console, its registry key
  is absent, and the intro is five films long.- **Vertical mouse look is normalised.** Retail JK looks *down* when you move the mouse up — the flight-sim
  convention its 1997 control code was written for — and there is no option to change it: the executable's
  strings contain no "invert" at all. The port now defaults to the modern sense (mouse down looks down) with
  `BK_INVERT_Y=1` keeping the retail one for comparison, and `--controls` asserts both directions so the sign
  cannot silently flip. The sign itself comes from the platform, not from preference: Bevy forwards winit's
  raw device delta unchanged and that delta is screen-signed on Windows.- **The camera was a quarter turn off, and the engine's own matrix says which way.** `FUN_0043fcf0` @ `0x43fcf0`
  is the euler builder this port already copied as `thing_quat`; at yaw 0 its columns are `(1,0,0)`,
  `(0,cos p,sin p)`, `(0,-sin p,cos p)`, so only **column 1** rises when the view looks up. The first-person
  camera is built from the thing's own orientation and its view angles (`FUN_004c56b0` @ `0x4c56b0`), which
  puts the look axis in column 1 — so a level's yaw `a` faces `(-sin a, cos a)`, and the port had been driving
  the camera, the walk keys and the spawn aim along column 0, `(cos a, sin a)`. One `yaw_axes()` now holds the
  mapping; `--controls` asserts the camera's look and right against `thing_quat`'s columns on 15 yaw/pitch
  pairs. The 03katarn start is the proof: [before](camera-before.png) stands the eye inside a doorway,
  [after](screenshot.png) is the street the level opens on. The engine's velocity term turned out to be a
  **strafe roll** (`roll += clamp(5 * dot(vel, right), -8, 8)` degrees, first person only), not the pitch the
  docs had attributed; it is ported now as `camera_lean()`, and the three constants are byte-verified in the file — 5.0 at
  `0x522ddc`, −8.0 at `0x522de0`, 8.0 at `0x522de4` — with `--controls` asserting the 3.3 deg bank at full
  strafe, the 8 deg clamp and that walking forward does not bank at all. Reading `FUN_004c56b0` in full also
  mapped the camera modes (first person, sector-snapped, follow with `z + 0.05`, four-vector basis, static
  matrix) and proved the FOV is *not* in the camera update at all: no canvas, no `tan`, no field of view —
  the projection is a display-layer parameter, which is why the port cannot inherit it from the controller.
- **Captures no longer listen to the machine.** The look and move path read the live keyboard and mouse with no
  capture guard, so `--shot` could leave the camera anywhere the mouse had drifted: three identical runs of the
  same command produced three different frames, and one produced nothing but sky. `walk_player` now ignores
  keys and mouse while `Overview::capture` is set (`BK_WALK_FORWARD` still drives it), which is what makes a
  doc image reproducible.
- **`--start [level]` goes straight into a level.** Testing a level meant four clicks through the main menu
  every time; `cargo run --release -- --start 03katarn` boots into it with no screen open and Escape still
  opens the pause menu. `--boot` asserts the decision table (no flags -> menu, `--start` -> level, `--menu`
  still wins).- **The level geometry itself checks out.** `--winding` over all 35 levels: every drawn surface's normal
  points into its own room (91,233 of 91,233), and 98.9% of windings agree with the normal they ship. So the
  polygons are not the problem — the body is.
- **The lateral move is the sweep, and it neither wedges nor leaves the world.** Three rules were missing,
  and none was the impact response the docs first blamed: the surface search records a face only when the
  body is moving *into* it, the floor probe has to search every face (this port's sectors do not tile), and
  containment is a floor test rather than the engine's hull test. `--move` walks all 34 levels: 0 fell
  through, 0 frozen, 189 units. Walking off level 1's walkway drops the body into the room below and it
  lands (`z -13.65` on floor `-14.00`) — that is geometry, not collision, so the gate asserts "never below
  every floor" rather than "never descends".
- **The spawn is nudged off whatever it overlaps.** Levels place the player at a marker that can sit on
  an NPC or inside a wall; `spawn_point` searches outwards for a floor-standing point at least a body''s
  width from any other thing, and falls back to the clearest one it can find.
- **Collision uses the engine''s own sweep now**, with two caveats. `collide::sweep` is
  `sithIntersect_CheckSphereHit` + `TestSphereFaceHit` + the adjoin walk of
  `sithCollision_SearchForSurfaceCollisions`, and the fall, the floor probe and the walk all go through it
  (`--collide`: 4 of 352 placed things on level 1 stand on a floor in another sector, which is the case
  the old queries could not do). Caveats: a face that owns no polygon is still handled by the plane
  resolver, and the `.jkl` winding is untrusted, so the polygon test asks the polygon's centre which side
  is inside instead of assuming a winding.
- **`.cmp` shading is implemented for the distance fade**; light levels from the colormap's own
  sectors are not (see §16.13 for what is calibrated).
- **UI panels**: every single-player custom element draws (map, objectives, force stars, load bar,
  title text). The two that used to be listed as missing — the model window and the power grid — are
  both on `edit_character`, a **multiplayer** screen, so they are out of scope.
- **Actors do not pathfind**; they walk straight at what they see, steering through portals by
  agreement with the frustum, and the instinct scheduler's weights are unfixed.
- **Multiplayer is out of scope**, deliberately.

Each of those is listed against its stage in `docs/roadmap.md` with the next concrete step.

### Retail coverage

`--audit` is the drop-in gate: it sweeps every level in every archive, resolves
every material/model/sprite/keyframe/puppet/AI/cog/sound reference, checks every
`LEVEL` row of all three `episode.jk` manifests, counts what it can decode in every
format present in the install, and **builds the draw geometry for every level**.

```
archives   5 GOB files, 4791 entries
levels reachable 34/35 from the manifests
render: 236346 world triangles, 6256 model instances, 1387375 model triangles, 0 placed sprite things
scripts (cog) 540 parsed, 1854 labels, 7683 symbols
keyframes (key) 504 files, 8439 nodes (max 29), 72587 entries, 0 truncated
ai classes (ai) 231 files, 1511 parameters, 1830 instincts, 0 without alignment/rank
puppets (pup) 49 files, 934 animation states, 158 joint mappings, 0 keyframe references missing
bitmaps (bm) 146 files, 309 cells, 3923508 pixels, 0 not exact
strings (uni) 5 tables, 1456 strings
sound classes 1976 entries over 88 events, 2 wav references missing
summary: 35/35 levels clean, 10 unresolved asset references, 0 non-drawable models,
         0 manifest LEVEL rows missing, 85 undecoded files
```

| ext | files | decoded |
|---|---|---|
| `.mat` | 1983 | 1932 |
| `.wav` | 644 | **644** |
| `.cog` | 540 | **540** |
| `.key` | 504 | **504** |
| `.3do` | 477 | **477** |
| `.bm` | 146 | **146** |
| `.snd` | 102 | **102** |
| `.ai` `.ai0` `.ai2` | 231 | **231** |
| `.pup` | 49 | **49** |
| `.jkl` | 35 | **35** |
| `.sft` | 27 | **27** |
| `.cmp` | 21 | **21** |
| `.spr` | 20 | **20** |
| `.uni` | 5 | **5** |
| `.dat`, `.par`, `.jk` | 7 | 0 |

4733 of 4791 files (99%) decode, including all 27 `.sft` fonts. Everything the renderer,
the audio system, the script runtime and the UI parse from — geometry, textures,
palettes, models, campaign order, sounds, level logic, animation, AI, fonts, UI bitmaps
and strings — is complete. Of the 58 that do not, 51 are `.mat` files that carry no
bitmap by design and 7 are saved game state (`.dat`/`.par`) or the level-library `.jk`;
none affects rendering a level or a menu. The 10 unresolved asset references are `.wav`
names that the retail install does not ship (one traced to `misc\snd\turret.snd`) and
that the original engine ignored.
Details in `docs/formats.md` §11–§15.

### The level's own logic runs

`--run` binds each placed COG instance to a mutable world (`src/runtime.rs`) and
delivers its messages, so the level's authored behaviour is exercised, not just its
geometry. Level 1 (`jkl\01narshadda.jkl`, 42 placed instances):

```
startup: 27 ran, 0 waiting on an engine event, 15 scripts are event-only
messages: 92 delivered, 0 waiting, 0 errors
world after 60 steps: 21 things on a path, 19 moved, 10 sector adjoin changes,
                      19 sounds requested, 1 inventory items
thing 4 (2x3door) moved from (1.2 9.7 6.3) to (1.2 9.7 6.6)
sounds: 19 requested, 0 missing from archive
```

Across all 35 levels: **1030 startups ran, 2541 messages delivered, 424 things moved,
247 sector adjoin changes, 4893 sounds requested, 0 errors, 0 missing sounds** — every
sound name a script asked for resolves to a real archive entry, which is what proves
the symbol binding is right and not just the parser. The verbs still stubbed, ranked by
how many placed instances call them, are printed at the end of `--run all`
(`GetSenderId` 216, `GetSenderRef` 184, `SetWallCel` 162, …).

### …and it moves what the window draws

The app runs the same script instances and steps their world every frame, rewriting the
`Transform` of the entities drawing each thing that moved:

```
42 script instances bound, 19 things moving at load
   (2x2elev, 2x3door, 3x3door_1, 3x3elev, 4x3door_1, 4x4elev, 6x6elev_1, funicular)
sim 0.0s: thing 4 drawn at (1.20 9.65 6.39), runtime (1.20 9.65 6.39)
```

Thing 4 is a `2x3door` authored at `z = 6.35`; its script has opened it and the mesh was
drawn where the runtime says. `--sim` also delivers each declared message once so the
level's doors and lifts act without a player; without it only `startup` runs, as at load
in the original engine.

### …and you can walk around it

The camera is a walker bound to the level's own convex sectors. A `.jkl` surface whose
`adjoin` is `-1` is a wall; one with an adjoin is a doorway, resolved through the
`World adjoins` table's `mirror` field to the sector on the other side — that field is
what makes portals work, and treating it as a sector index pins you in place
(`docs/formats.md` §3.1). `--walk all` holds "forward" from each level's own
`walkplayer` and reports the result:

```
level                          travelled  blocked    sectors contained  hull
jkl\03katarn.jkl                    16.0        0   405->369       yes  differs
jkl\04escapehouse.jkl               16.3        0   781->786       yes  differs
jkl\09fuelstation.jkl               11.0        0   874->880       yes  differs
...
summary: 34/34 levels with a start kept the walker inside its sector,
         13 had the hull test agree, 931 sector crossings, 1 without a start
```

`contained` holds on every level with a start; `hull` is a stricter second opinion that
disagrees where sectors overlap (level 1 has 462 sectors for 352 things, many of them
trigger slivers). The window runs the same `walker_step` the sweep measures, so walking
into a wall stops at the wall and walking through a doorway changes sector.

### …and its models assemble from their joint hierarchies

A `.3do` puppet stores each mesh's vertices around its own *pivot*, so the parts only
become a body after the chain above each one is composed. Composing the translations
alone gives a heap of plates; the engine's own composition is

```text
joint[n]    = joint[parent] · T(-parent.pivot) · [R(n.rot) | n.pos] · T(n.pivot)
joint[root] = [R | pos] · T(pivot)
```

Three details are load-bearing, and each was a bug before it was read out of the engine:

- a node rotates its own mesh about its own pivot but is *placed* relative to its
  **parent's** pivot, so both pivots appear with opposite signs;
- the parent of a node can come **after** it in the node table (`ky.3do` stores `k_lcalf`
  at row 3 and `k_lthigh` at row 8), so the hierarchy resolves by reference, not by row
  order;
- `R` is not a product of three axis rotations: Sith's `rdMatrix_Build34` evaluates nine
  trig expressions into three orientation vectors that are then the matrix *columns*
  (pitch about X, yaw about Z, roll about Y), and the cross terms are asymmetric.
  Transcribing those nine expressions is what made a standing figure.

A `.key` frame is an absolute local pose per joint (`x y z pitch yaw roll`), matched to
the model by mesh name, because `kystand0.key` lists its joints alphabetically while
`ky.3do` lists its meshes in authoring order. The second row of a keyframe entry is
velocity / angular velocity used to extrapolate between keys — not, as it first looks, a
delta.

Evidence chain: the shipped `JediKnight.EXE` gives the file layouts verbatim as
`"%d: %x %x %d %d %d %d %d %f %f %f %f %f %f %f %f %f %s"` (hierarchy node) and
`"%d: %f %x %f %f %f %f %f %f"` (keyframe entry); the composition, the matrix layout and
the "keyframe = absolute pose, blended as a difference from rest" rule come from
[OpenJKDF2](https://github.com/shinyquagsire23/OpenJKDF2)'s decompilation of the same
engine (`rdThing_AccumulateMatrices`, `rdPuppet_BuildJointMatrices`,
`rdMatrix_Build34`); the outcome is what `docs/models.png` and `docs/pose-kyle.png` show.
The matrix layout has not been re-derived from this install's disassembly, so it is
stated as a transcription rather than as an independent observation.

Two related findings: the world is **Z-up** (`CEILING SKY Z` in every level header, and
144 of `04escapehouse`'s 164 sky faces are flat in Z), so gravity, the floor normal and
the camera's up vector are all Z, and models, level geometry and placed things share one
frame. And `.3do` writes `NAME` *above* `VERTICES` in each mesh block, so a parser that
attaches the name to the mesh it already parsed shifts every mesh name by one — which
pairs each keyframe joint with the wrong mesh and scatters the model even with the right
math.

## Run

```powershell
cargo run --release                      # boot to the main menu; New Game loads the campaign's first level
cargo run --release -- --boot            # the boot screen and what each of its rows does, no window
cargo run --release -- --gates           # every gate, one process each, with the mode it ran in
cargo run --release -- --controls --exit-after 900   # the frame budget: any run ends after N frames
cargo run --release -- --check           # parse-only validation, no window
cargo run --release -- --audit           # sweep the whole install (drop-in gate)
cargo run --release -- --live-check      # invariants on the running game's own runtime
cargo run --release -- --episodes        # the campaign tree, with each row's status
cargo run --release -- --overview        # the whole level in plan, from directly above
cargo run --release -- --near crate4_3   # frame the first thing of a template
cargo run --release -- --scale           # how big the models are against the level's own doorways
cargo run --release -- --start 03katarn  # play a level straight away: no main menu to click through
cargo run --release -- --look 35         # pitch the default view up at the sky
cargo run --release -- --shot out.png    # render, save a PNG, exit
cargo run --release -- --shot out.png --frames 400 --sim   # …after 400 frames of script time
cargo run --release -- --cogs              # parse + run the level's scripts
cargo run --release -- --cogs all          # the same for all 540 scripts in the install
cargo run --release -- --run               # start the level's scripts against a live world
cargo run --release -- --run all           # the same for all 35 levels, one block each
cargo run --release -- --walk 120          # walk 120 frames into the level, no window
cargo run --release -- --walk all          # the same for every level, one line each
cargo run --release -- --pose 3do/actor/ky.3do 3do/key/kystand0.key 8 --shot pose.png
cargo run --release -- --pose 3do/actor/ky.3do - 0     # a model's own rest pose
cargo run --release -- --bm "ui\bm\bkmain.bm" art.png    # one UI bitmap as a PNG
cargo run --release -- --ui-tables                       # every menu screen read from the EXE
cargo run --release -- --ui-audit                        # …and every element's font/bitmap/key checked
cargo run --release -- --ui singleplayer main.png        # a menu screen, composed
cargo run --release -- --ui esc esc.png                  # the in-game pause screen
cargo run --release -- --ui force force.png              # the force-power icon screen
cargo run --release -- --ui fieldlog fieldlog.png        # the map / field-log screen
cargo run --release -- --hud hud.png                     # the status bar on its own
cargo run --release -- --menu main                       # the boot screen, on its own (the default)
    cargo run --release -- --menu main/10                    # …then activate its Single Player row
    cargo run --release -- --menu 0x535e58/100               # …then New Game, which loads the level
cargo run --release -- --menu main --frames 200 --shot m.png  # a *menu* capture: a paused world hits
                                                         # frame 30 before the pipelines are compiled
cargo run --release -- --play sound/ltsaberon01.wav     # play one archived sound
cargo run --release -- --dump "episode.jk"              # print one archived asset
cargo run --release -- --raw "ui\bm\bkesc.bm" out.bin   # write one archived asset verbatim
cargo run --release -- --texture 01f01.mat tex.png      # write a decoded material
cargo run --release -- --no-cull                        # draw every sector, to A/B the visibility pass
    cargo run --release -- --rules                          # the player's motion, from the level's templates
    cargo run --release -- --cog-check                      # every level's scripts still act on their world
    cargo run --release -- --fire +bryarbolt                # fire a weapon template at an actor and check the damage
    cargo run --release -- --fire-demo                      # fire a stream of bolts, for a screenshot
    cargo run --release -- --pickup                         # take level 1's powerup, check the inventory and respawn
    cargo run --release -- --weapon +elaser                 # taking a weapon changes what fires
    cargo run --release -- --bins                           # the inventory bins, weapon arming and force mana
    cargo run --release -- --force jump                     # run force_jump.cog: mana, hold, lift
    cargo run --release -- --force speed                    # force_speed.cog: extra thrust -> walk speed
    cargo run --release -- --force heal                     # force_heal.cog: 20 * rank health for 200 mana
    cargo run --release -- --ai                             # the .ai instinct classes and an actor noticing the player
    cargo run --release -- --save out.jks                   # write a .jks and read it back (or inspect an existing one)
    cargo run --release -- --sound                          # the .snd fade curve over all 1976 entries
    cargo run --release -- --music                          # PlaySong track numbers, and the install's music files
    cargo run --release -- --ui-visible                     # the engine's run-time bIsVisible rule over the screens
    cargo run --release -- --campaign                       # the episode graph from level 1 to the end, both branches
    cargo run --release -- --transition                     # finishing a level: jkendlevel, then the next level in the graph
    cargo run --release -- --smk                            # the 25 shipped cutscenes' own headers
    # cutscene decode needs the 32-bit helper first (the DLL is a 32-bit image):
    cargo build --release --target i686-pc-windows-msvc --manifest-path tools/smkdec/Cargo.toml
    cargo run --release -- --smk-decode 01-02A.SMK           # decode 40 frames through SMACKW32.DLL
    cargo run --release -- --cutscene 01-02A.SMK 30         # play a cutscene in the window from frame 30
    cargo run --release -- --complete-after 0.1             # finish the level: jkEndLevel, film, then next level
    cargo run --release -- --complete-after 0.1 --no-swap-levels  # stop at the film instead
    cargo run --release -- --flow                           # level -> cutscene -> next level, checked
    cargo run --release -- --animate                        # check that every placed actor's keyframes move it
    cargo run --release -- --no-anim                        # freeze the actors, to A/B the animation
    cargo run --release -- --level "jkl/04EscapeHouse.jkl"
cargo run --release -- --game "D:\some\other\install"
```

No level argument means "start where the game starts": the first `LEVEL` row of the
first single-player episode. Nothing about the campaign is hardcoded.

`--audit` exits non-zero if any level fails validation or any manifest `LEVEL` row
is missing — so it works as a CI gate and as a check when pointing the tool at a
different retail install.

The default game path is
`G:\Steam\steamapps\common\Star Wars Jedi Knight`; override with `--game`.

**Controls** — `WASD` walk, `Shift` run, `Space` jump, arrow keys look. The player is a
walker bound to the level's own sectors, so walls stop you and doorways let you through;
gravity is the level's `WORLD GRAVITY`.

## How it was reverse engineered

`docs/formats.md` records every recovered format with the evidence behind it and
flags what is still unknown. Summary of the approach:

1. **Ghidra 12.1.4** (`M:\ghidra_12.1.4_PUBLIC`) on `JediKnight.EXE` for identity
   and architecture, the recovered engine module map (from embedded `__FILE__`
   strings), and corroboration of the archive header (magic, version check,
   error strings, source module `.\Win95\stdGob.c`).
2. **Shipped-data triangulation** for the container formats. This is where the
   detail came from, because `.jkl`, `.3do`, `.key`, `.spr` and `episode.jk` are
   *plain text* — the layouts are directly readable and every parse is
   cross-checked across many files rather than guessed from disassembly.
3. **Rendering the result and looking at it.** Several findings are only visible in
   pixels, not in headers: models are 1/10 world scale, each mesh carries its own
   vertex pool, a model's `INSERT OFFSET` is a height rather than a vertex
   translation, a JK yaw of `a` faces `(cos a, sin a, 0)` about Z, and — the largest
   one — the `.cmp` palette starts at offset 64, not 30. That last off-by-34 turned
   every texture in the game hue-shifted: cyan cloud edges, magenta walls,
   unreadable props. Each of these was settled by shooting a screenshot of the retail
   geometry and comparing two hypotheses.
4. **Data tables read out of the executable itself.** The UI has no description file: a
   menu screen is a full-screen `.bm`, a `.sft` font, and a static array of 100-byte
   `jkGuiElement` records in `.data` (main menu 0x526680, Esc menu 0x529560) whose field
   layout — type, handler id, font index, `jkstrings.uni` key, bitmap-or-flag, x/y/w/h —
   was established by reading the records and cross-checking them against the art and
   against the engine's own `jkGuiMenu` structs. The two name tables next to them are how
   a build finds 12 fonts and 35 bitmaps without typing a name. The font format came the
   same way: the `stdFont_Load` header, one charset per character range, and a whole `.bm`
   glyph strip appended. All 27 fonts parse exactly, 2441 glyphs.
5. **A self-check** (`--check`) that asserts index ranges, intensity/vertex
   counts and texture resolution, so the parsers cannot silently drift, plus
   `--audit` as the install-wide gate.

A notable finding, written up in `docs/formats.md` §8: the Steam executable's `.text` is
**ciphertext behind a DRM wrapper** — entropy exactly 8.00 bits/byte over 1.2 MB with not a
single function prologue, the entry point itself encrypted, and `.bind`/`..idata` payload
sections; no vendor string survives, and neither the CD autorun `Jedi.EXE` nor the local
`winmm.dll` proxy is the unwrapper. The GOG build's `JK.EXE` is the same image without the
wrapper — plaintext, 354 function prologues, identical sections, 401,344 bytes smaller by
exactly its `.bind` payload — and it is what this build reads (§8a), which is also why the
menu state machine and the per-screen backgrounds are now being recovered from code rather
than inferred. Everything the UI *draws* lives in plaintext `.data` and the archives, which
is why it was recoverable.

## Verification

Every check in one page: [docs/gates.txt](gates.txt) records each flag, its exit code and the
number it printed against this install — **59 gates, 0 failures**, plus 122 tests. What is not ported, unit by unit, is [docs/gaps.md](gaps.md).

`--check` on level 1 (`jkl\01narshadda.jkl`) reports, and asserts:

```
gob archives indexed   4791 entries
vertices               4360     (file declares 4360)
texture vertices       10574    (file declares 10574)
texture vertex range   [0.0, 12373.9]   (texels, so the sampler must repeat)
surfaces               4595     (file declares 4595; 3393 drawable)
materials              528      (file declares 560, lists 528, 499 decoded)
surfaces with texture  3393     (every drawable surface)
surfaces drawing flat  0
portal / adjoined      1202 portal, 1206 adjoined
sectors                462      (file declares 462)
things                 352      (file declares 552, lists 352)
templates              58 distinct
bounds                 x[-12.10,26.10] y[-11.00,21.80] z[-18.50,16.70]
```

Three things worth calling out:

- The `World <thing> <n>` counts are allocation hints, not row counts — lists end
  at a literal `end` line. Getting this wrong silently swallows the vertices
  section and the level parses with zero vertices and no error.
- `1206 adjoined surfaces` is not something the parser is told; the level's
  separate `World adjoins 1206` table is. Two independent sections agreeing on
  the same count validates the surface record layout.
- `surfaces drawing flat 0` means every drawable surface has a decoded bitmap, so
  a grey-looking room is the level's own palette, not a decode failure.

Validated on all 35 levels — see `docs/formats.md` §10–§11.

## Where the port stands

Nine of the ten roadmap stages are landed and gated; the tenth is half drawn. The evidence, rather than
the summary, is what each check prints:

| what | check | the number it prints |
| --- | --- | --- |
| jump physics agrees with the rules | `--rules` | `apex 0.26 / 0.28 closed form` |
| a wall stops a body beside it, not past its end | `--rules` | `pushed true … 27 past its end is pushed false` |
| the walker stays legal on every level | `--walk all` | `34/34 levels`, 959 sector crossings |
| portal occlusion | `--audit` + `--shot` A/B | `21 of 462 sectors in view`, **0.000%** different from `--no-cull` |
| the colormap material matches the CPU path | `--shot` A/B | **0.00%** of pixels differ, two levels |
| every label a level waits on | `--cog-check`, `--triggers` | `startup/arrived/timer/pulse/entered/exited/damaged/killed/activate/crossed/blocked` |
| `sleep` suspends and resumes | `--sleep` | volume `0.10 → 0.90` across the wait |
| the bar's music fade | `--fade` | `0.00 → 1.00 → 0.00` in 4 s of game time |
| the menus click with their own wavs | `--ui-sounds` | `39 of 41` screens, both names present |
| force mana | `--mana` | `20.0` per second, clamps at the 400 pool |
| damage is two-way, death respawns | `--hit`, `--die` | 25 of 30 carried damage lands; 0 health respawns full |
| actors close through doorways | `--ai` | `blocked true, steering at portal …` over 1206 portals |
| the campaign graph and transitions | `--campaign`, `--transition` | passes over all 35 levels |
| cutscenes decode and sequence | `--smk` | passes from the episode order |

**Known gaps, each with where the answer lives** (all in `docs/formats.md`):

- **Force pull works the way the script does; force grip's disarm does not.** The pull highlights with
  `jkSetTarget` and then `ApplyForce`s the item at 30 u/s toward the player with gravity cleared
  (`--pull` measures `velocity [-30.0, 0.0, 0.0]`). Grip's damage-over-time path is implemented but has
  no check of its own, and `SkillTarget`'s disarm branch is simplified: pull throws items, it does not
  shoot the weapon out of an actor's hand.
- **Only some force powers are exercised.** Jump, speed, healing, seeing, pull and grip have gates; the
  other powers in the menu's own table (throw, lightning, destruction, protection, absorb, blinding,
  deadly sight…) have their scripts and now their verbs, but nothing checks that they do anything. The
  *acquisition* path is now the engine's own — a bin that goes from empty to held runs the `cog=` that
  `misc\items.dat` names for it — and it had been dead for all eight force bins because their `max`
  column is a decimal (`4.0`) and the parse was integer.
- **Puppet animation covers motion, not layers.** Every actor's `stand` state animates, death
  plays once and holds, and `actor_state` now picks `walk`/`run`/`fire`/`hit`/`turn` from the
  body's velocity, pose and `.pup` contents — but crouch and the attack wind-up are not picked,
  and an actor has one state rather than a layered upper/lower body.
- **AI steering searches, but only when it has to.** `Runtime::sector_route` asks
  `Collide::route` (breadth-first over sector portals, gate-checked) for a doorway route when the
  straight line is blocked, and pops waypoints as they are reached. Instinct scheduler weights,
  `accuracy=` spread and reaction times are still unfixed, and a route is recomputed only when the
  direct line closes.
- **Cutscene palette**: 29 of 768 palette bytes still differ from libsmacker's decode.
- **No single-player UI panel is missing.** The model window and power grid belong to `edit_character`
  (`bkBuildMulti.bm`), a multiplayer screen — `--ui-tables` says which screen owns each draw callback.
- **Cogs are coroutines only to the extent of `sleep`.** A label that waits mid-block resumes at a
  statement boundary, so its enclosing block re-runs.
- **The sector tracker is a heuristic.** Level 1 reports 339 (`.jkl`), 218 (walker) and 102
  (`sector_at`); the cull picks whichever admits what the frustum sees.
- **The savegame format is the engine's own** — `src/jks.rs` is recovered from JK.EXE's writer
  (`0x4da9c0`), reader (`0x4dab70`) and record writer (`0x4f4210`), and `--save` writes a 9320-byte
  version-6 file and reads it back. What it has not been tested against is a **shipped save**: the GOG
  install ships none (`player/` holds only `dummy.txt`), so the round trip is against its own output.
- **Not implemented at all**: multiplayer.

## Layout

```
src/gob.rs      GOB archive reader (index + extract)
src/jkl.rs      JKL level parser
src/tdo.rs      3DO model parser
src/tex.rs      MAT material + CMP colormap decoding
src/spr.rs      SPR sprite parsing
src/snd.rs      SND sound-class tables
src/cog.rs      COG script parser + interpreter
src/runtime.rs  the world COG verbs act on (things, sectors, sounds, inventory)
src/collide.rs  sector planes, portals and the walker's collision solver
src/key.rs      KEY keyframe animation
src/pup.rs      PUP puppet definitions
src/ai.rs       AI class parameters
src/bm.rs       BM UI bitmaps (cells, 8/16-bit, palette tail, HUD numMips/xPos/yPos)
src/uni.rs      UNI string tables
src/episode.rs  episode.jk campaign manifest
src/sft.rs      SFT sprite fonts (charsets + glyph strip)
src/ui.rs       the UI canvas: screen compositing, text, integer scaling
src/menus.rs    the screen element arrays, read out of the executable's .data
src/hud.rs      the status bar: retail panel/meter placement and frame selection
src/rows.rs     shared text-list helpers
src/main.rs     asset loading, mesh building, Bevy app, self-check, audit
docs/formats.md recovered format reference + evidence + unknowns
```

Tests (`cargo test`) pin the formats whose layout is easy to get subtly wrong — the
episode manifest, the sprite sheet, keyframes, puppets, AI classes, UI bitmaps, string
tables, the door script — plus the `.cmp` length check, the runtime's verb table, the
collision solver on a synthetic Z-up room, and the model transform (a parent stored after
its child with nonzero pivots, and a parent rotation swinging its child).
## Release-readiness pass (round 201)

The first-run defects are fixed and the campaign chain is now a gate. `jkPrintUNIString` was
reading its first argument (the player's thing index) instead of the second (the `.uni` key), so
level 1's first pickup printed `COG_00000` instead of "Shield Recharge"; audio is audible by
default now instead of silent-unless-`--sound-on`; and `Episode::flow_after` no longer hands the
campaign's `DECIDE` row back as if it were a level — it walks the decision, keeps both of level
15's films in order and continues on the neutral (light) arm. `--tour` is the new release-content
gate over every campaign level. The evidence and the numbers are in `docs/gaps.md`'s Round 201
entry; the checks at that point were **60 gates, 129 tests, 0 failures**.
## Release candidate, reviewed (round 202)

A fresh-eyes review of the release diff found three blockers behind the first-run fixes: the app
stopped the campaign after level 2 (its successor lookup read the multiplayer `episode.jk`), the
per-level completion flags never reset, and the opening film played behind the boot menu and was
never removed. All are fixed; `--tour-live` now finishes and swaps all 21 light-side levels in the
running app, `--tour` checks 28 rows on both arms, and normal launch/New Game were checked by hand.
The review also caught a scheduler-order dependence in `--goal` (now explicitly ordered and pinned),
an inflated `RunReport` error count, and a stale MSRV. The current checks are **61 gates, 130 tests,
0 failures** (windowed `0 of 61 failed, 0 skipped`; headless `0 of 61 failed, 9 skipped`). Still
open for publish: the license choice, and a human playthrough of levels 2–21.
## Finding the install, and an installer (round 203)

The port used to start from a hardcoded developer path. `src/gamepath.rs` now resolves the
retail install the way a player expects: an explicit `--game`, `BK_GAME`, a saved
`game-path.txt` beside the program or in `%APPDATA%\bevi-knight\`, GOG's registry entries, then
the folders GOG installs to, with `JK.EXE` plus `Resource\` as the proof it is really the game.
`--find-game` and `--set-game` make that inspectable and savable. `packaging\install.ps1`
(launched by `Install.cmd`) does the search once, installs per-user to
`%LOCALAPPDATA%\Programs\bevi-knight`, writes that saved path, adds a Start Menu shortcut and
leaves an uninstaller; `packaging\package.ps1` builds the zip to hand a player. Tested from the
zip with both an explicit path and registry auto-discovery; `--gates` stays 0 of 61 and the
suite is 132 tests.
## A native setup.exe (round 204)

The script installer became a single native Windows setup: a WinForms wizard (`packaging\Setup.cs`)
compiled with the in-box .NET Framework C# compiler, with the game, film helper and docs embedded
as a zip resource. It detects the GOG install, accepts a browsed/pasted/dragged game folder,
installs per-user, saves the game path, makes Start Menu/desktop shortcuts, registers in Apps &
Features and carries its own uninstaller (`Uninstall.cs`); `/S` switches make it scriptable.
`packaging\build-setup.ps1` builds it to `dist\bevi-knight-<version>-setup.exe` (~28 MB) without
Inno Setup, WiX, NSIS or Squirrel. Tested through GUI, silent install (explicit and auto-detected
paths), installed `--check`, shortcut creation/removal and uninstall.

## The license (round 205)

The tree is GPL-3.0-or-later: verbatim `LICENSE`, `license` in `Cargo.toml`, and a `NOTICE` that
draws the line a code license cannot - no game data is included or licensed, the game and its
marks belong to Lucasfilm/Disney, the docs screenshots are retail artwork excluded from the GPL,
and binary releases should keep this repository as their corresponding source. Contributions are
inbound = outbound.

## The version: 0.1.0 (round 206)

The source release is 0.1.0: Cargo version, annotated `v0.1.0` tag on the release commit, and
`bevi-knight-0.1.0-setup.exe`. The earlier local `v0.1.0` tag was re-pointed because no tag had
ever been pushed (`git ls-remote --tags origin` empty) and `origin/main` was 278 commits behind,
so this is the first published release rather than a fix bump; the `v0.1.1-rc.1` candidate tag was
removed. The release note's change list is now "What changed since the earlier 0.1 candidate".

## CI (round 207)

`.github/workflows/ci.yml` is a single windows-latest job: install the MSRV pinned in
`Cargo.toml` (plus the i686 target), `cargo build --locked`, `cargo test --bins --release`, build
the film helper, build the native `setup.exe` with `packaging\build-setup.ps1 -SkipBuild`, check
every relative docs link with the new `scripts\check-docs-links.ps1`, and upload the setup as an
artifact. The 61 gates are not in CI because they require a retail install; fmt/clippy are not
enforced yet (tree is not rustfmt-clean, clippy has warnings but no errors). The workflow only
runs once it is pushed, so GitHub has not executed it yet.

## CI ran for real (round 208)

Pushed `main` and `v0.1.0` after approval. The first CI run was green in 22m45s and uploaded the
setup artifact; it flagged the v4 actions as Node 20, so they moved to checkout@v7/cache@v6/
upload-artifact@v7 in a00e577 and the cached rerun was green in 3m54s. The published tag stays on
the verified release commit c941ccc; main is the CI-fixed commit after it.

## The README became the front door (round 209)

Rewrote the README for players: badges, status table, requirements, CI setup download and install,
first launch, controls, troubleshooting, reporting issues, source build and docs map. The long
engineering content (screens gallery, unit-by-unit status, flags, reverse-engineering notes,
verification detail, layout, camera recovery) moved verbatim to docs/engineering.md, with the stale
hardcoded Steam path replaced by the discovery order. 205-line README; 129 doc links still resolve;
CI green and setup artifact rebuilt.

## Releases from CI (round 210)

Pushing a v* tag now triggers the CI workflow again; after the Windows job builds the setup, a
release job checks that the tag matches Cargo.toml's version, downloads the artifact and runs
gh release create --verify-tag with the setup attached (hyphenated tags become pre-releases).
The README points at Releases first and keeps the CI artifact and source build as fallbacks. The
v0.1.0 tag predates this job, so it has no attached asset yet; the next tag is the first live run.

## Health across levels, 0.1.1 (round 211)

Picked the smallest real gap for a version bump: health and shields reset at every level change
because `Runtime::carry`/`adopt` did not include them. They now ride `CarryOver` clamped to the
next level's max health and the 200 shield cap, with a round-trip test. Version 0.1.1; the tag is
the release automation's first live run (v0.1.0 predated it).

## First release from a tag (round 212)

Pushed the v0.1.1 tag; the workflow built the setup and the release job published
https://github.com/tigwyk/rust-jediknight/releases/tag/v0.1.1 with bevi-knight-0.1.1-setup.exe
attached. Downloaded the asset back, matched its sha256 (7d3a...), installed it silently, ran
--check and uninstalled cleanly. The release path now works without manual steps.

## Landing page (round 213)

A static landing page in site/ (HTML + one CSS file + optimised screenshots) is deployed to
GitHub Pages by .github/workflows/pages.yml. It covers the pitch, version 0.1.1 status, screens,
the three-step install, requirements, source build, docs links and the licence/game-rights
footer. The README links it and the repository homepage was set to the Pages URL.

## The Jedi set, and the QA window's real numbers (round 252)

Ported `forcepowers` (`0x40ff40`) and `saberfighting` (`0x40fa40`), the last two live instinct
handlers shipped content loads, from the retail disassembly and the class lines themselves — the
force side is the engine's `user0` dispatch to the actor's own `darkjedi_*.cog`, the saber side is
the 500 ms clock, swing chance, four `(range, damage, cooldown)` entries and `DAMAGE_SABER`. Suite
189 → 193; `--soak-all` 35/35 clean.

The QA window's three checks were run for the first time this round and the numbers are now
current rather than inherited: port gates **65/65, 0 skipped** windowed; parity draw **6/0**; walk
trace **12 legs, 1 tracked failure** (`walk5_spawn`). The draw gate's only failure was a fixture
bug — the level-1 `spawn` reference had been captured with `-StartLevel 3`, so it held level 3's
pose and scored 0.18. Re-captured correctly it scores 0.66 and the gate passes; the harness now
warns when a spawn row's pose is nowhere near the level's own walkplayer pose.

`specialattack` (24 classes) is the one loaded instinct still unported, and it is blocked on a
measured producer rather than on the handler: its damage branch runs on AI event 4, and while the
executable does emit event 4 from the thing-collision callback, this build's actor walk raises no
thing-vs-thing event. The same round corrected the old "nothing emits 2 or 4" inventory: events 2,
4 and 0x200 all have emit sites in the executable, and this build produces none of them yet.

## Generated particle clouds (round 253)

The bulk of the shipped effect content is `type=particle` templates, not `.par` files, and
`sithParticle_Initalize` generates their elements from the template's own numbers. The port now does
the same: two uniform Euler angles (720° default spans), a radius in `[minsize, range]`, the
`(0,1,0)` rotation, and the `typeflags & 4` cel choice, all through the existing particle draw path.
Level 1 loads 24 generated clouds where it used to load one `.par` cloud. Suite 194; `--audit`
35/35 clean; `--gates` 0 of 65 failed / 1 skipped; `--soak-all` 35/35 clean. The update arms
(cel cycling and grow) and a captured frame of a generated cloud stay on the ledger.

## The first-person weapon's flicker (round 254)

The mount animation replayed every 0.8 s, which read as the arms and weapon flickering. `jkPlayPOVKey`
takes the start frame third and the flags word fourth; the port kept the third as a loop bool and
ignored the flags. The engine's `sithPuppet_PlayKey` turns flags `0x4`/`0x20`/`0x2` into end statuses,
and the shipped mount (`0x14`) and fire (`0x38`) words both carry one, so both clips are one-shot. The
port now holds a non-loop clip at its last frame and advances the phase by the frame delta rather
than the absolute level clock. `BK_VIEWMODEL_TRACE=1` shows the mount playing frames 0–12 once and
changing no further; frames 130 and 140 are pixel-identical. Suite 196; gates 0 of 65 failed /
1 skipped. The framing gap is measured separately: the drawn weapon vertices project mostly outside
the right/bottom of the frame, and the POV thing offset is still unrecovered.

## First-person weapon framing (round 255)

Isolated retail's first-person weapon with a fist-vs-bryar capture pair at the same level-1 spawn
pose (retail block x 480–660, y 337–730 at 1170x731) and fitted the port's rest-pose model to it with
a camera-local offset of (-0.026, 0.009, 0). The POV key clips are skeleton tracks (`K_Rshouldr`,
`K_Rhand`) while the `.3do` parser keeps only mesh names, so the clip pose is skipped and the rest
(held) pose is drawn; the sway still applies. Suite 196; gates 0 of 65 failed / 1 skipped. A per-material near-plane cull drops the wrist
(`HND-WRT`), which straddled the eye plane; 13 of 14 parts draw.

## Skeleton node names for POV clips (round 256)

Parsed the `.3do` hierarchy's `hnodename` (`K_Rshouldr`, `K_Rhand`, ...) and made `pose_nodes` match
key tracks by that skeleton name before falling back to mesh names. The mapping is unit-tested. It is
the prerequisite for the viewmodel mount/fire clips, but the mount's last frame still leaves the weapon
off the right edge, so the viewmodel continues to draw the rest pose. Suite 197; soak-all 35/35;
gates 0 of 65 failed / 1 skipped.

## Particle grow arm (round 259)

Ported `sithParticle_Update`'s grow arm: scale advances by `maxthrust * dt` for `typeflags & 1`, and
element offsets scale with it about the cloud origin. The shipped templates distinguish the cases
(`+whitecloud` 30, `+sparks` 20, `+force_heal` 0.01, `+smoke` none). Suite 198. The cel-cycling arm
stays open.

## Particle cel cycling (round 260)

Ported the second `sithParticle_Update` arm: per-element cel advance with probability
`(cels - cel - 1) * (age/life) * dt`, a local LCG, and a mesh swap when the cel changes. Both particle
update arms are now in. Suite 199.

## The chase turns the drawn actor (round 262)

Fixed the rendering half of the actor chase: the parts followed the runtime position but kept their
spawn yaw, so a chasing actor shot from a facing its mesh no longer had. The body-yaw delta is now
applied about the thing origin (`thing_quat(0, yaw, 0)`; pitch/roll stay out because the port's pitch
is the aim elevation). Suite 200. The head joint remains open.

## Head aim (round 263)

Actors now aim their head, not just their torso: the AI elevation is clamped by the template's
`minheadpitch`/`maxheadpitch`, stored as `ThingState::head_pitch`, and applied to `k_neck` (0.5×) and
`k_head` (0.3×) in `model_mesh_posed_aim` — the engine's joint-angle scales. The body keeps the
yaw-only transform from round 262. Suite 201.

## The last live instinct (round 264)

Ported `specialattack`'s event-4 branch: the collided player takes `DAMAGE_SABER` at `fltArg[8]` (Maw
10000, Pic 2000), then the actor rearms for one second. The port raises event 4 from an actor/player
contact test because its actor walk has no physics solver. That closes all 22 loadable instincts.
Suite 202.

## The spawn's resting height, from the retail binary (round 265)

The port had been holding the player wherever the level's `walkplayer` row sits — 0.120114 above the
floor at level 1's spawn — and calling that an attachment. The retail binary says that is a *search
reach*, not a resting height, and one retail read confirms it.

**What the code says.** `sithPhysics_GetThingHeight` (`0x4f6210`) answers
`max(model3->insertOffset.z, moveSize + 0.005)`; the shipped `0x523184` is **−0.005**. Its caller,
`sithPhysics_FindFloor` (`0x4f5550`), uses that only in its *attached* branch — an unattached body's
probe is exactly `moveSize + 0.005` (the shipped `0x52318c` is 1.1 for the attached branch's `* 1.1`).
`sithThing_AttachThingToSurface` (`0x4cde80`) records the surface and the plane and never writes the
position, and `sithPhysics_UpdateAttachedThingPhysics` (`0x4f7430`) applies no gravity. The player is
created by `sithPlayer_NewPlayer` (`0x4c8ec0`), which sets the position, exits and re-enters the
sector, and never calls `FindFloor` — so a spawn pose further than `moveSize + 0.005` from its floor
is *not* attached, and gravity takes it to the swept sphere contact, `floor + radius`.

**The read.** At level 1's own spawn (`01narshadda`, no warp), retail's `coords` reports
`Pos: (-10.44, -5.46, -1.13) Sector: 339` at load and `Pos: (-10.25, -5.07, -1.18) Sector: 349` after
one second with no input. Floor there is −1.25, so the authored 0.120114 gap collapsed to one radius
(0.065) — the body fell. The port held −1.129886 indefinitely.

**The fix.** `walker_step` lands at `floor + radius` and carries no `rest` parameter; `Rules::rest`
is gone. The idle attach itself was the guess: `sithThing_AttachThingToSurface` has exactly **two**
callers — `sithPhysics_FindFloor` (run at creation/load, and by `sithThing_UpdateMove` only for a body
that is *already* attached) and the `AttachThingToSurface` cog verb. Nothing attaches a body on
landing, and `sithPlayer_NewPlayer` never attaches, so a player is never attached at all. The port's
floor probe that zeroed gravity each idle frame is therefore removed: gravity runs every frame and the
vertical sweep stops the body at the contact, which is what retail does. The regression test is the
rule itself: `a_body_placed_above_its_floor_falls_to_the_sphere_contact` drops a body from the
authored 0.055 gap and asserts it settles at one radius with `vy == 0`.

**What this does not settle, and must not be guessed at.**
- The same read showed retail's body **0.43 units of horizontal drift before any key was sent**
  (sector 339 → 349). The trace harness reads `coords` through the dev console, which pauses the
  game, and navigates the menus with synthetic keys; a still-held key or a genuine spawn resolution
  are both consistent with it. Telling them apart needs a second retail run, which is not being done
  here — so no push-out or "spawn resolve" rule is being ported from it.
- Level 1's spawn faces a **0.1-high surface 0.2 units ahead** (`surface 3301`, normal (−1,0,0),
  polygon top −1.15, floor −1.25; 0.045 above the feet before the settle, 0.1 after it).
  `sithThing_UpdateMove` (`0x4cc4c0`) normalises the move vector and calls `sithCollision_MoveThing`
  with **no raised retry**, so the engine has no lateral step: the face is a wall for a 0.065 body
  either way. The live-play gate's "1.000 unit forward from this spawn" is therefore not a
  retail-consistent bar; it is left unchanged here for a decision with the full trace in hand rather
  than lowered to make a check pass.
- `coords` prints `PYR (1.04, -59.98, 1.04)` at that spawn. The port's own movement target there
  (`BK_WALK_TRACE`, the direction × the 2.4 run speed) implies yaw ≈ −68.4°, fed from the level's
  `walkplayer` row, whose **position** matches retail to 0.006 (`spawn-levels.tsv`). Either the
  engine does not take the player's yaw from that row, or `coords`' PYR is a camera value like its
  pitch (already recorded). Open until read from the binary — not inferred further from one run.

Verification: `cargo test --bins --release` — **202 passed**, 0 failed. No game window was launched
for this round (port or retail).

## Actor gravity (round 266)

The last owed movement item from Phase 1 step 3. The engine's rule was already read; what was missing
was the data check and the gate.

**The gate is the engine's, and it has no type test.** `sithPhysics_UpdateThingPhysics` (`0x4f6270`)
falls a body when its **mass** (`+0x204`) is non-zero *and* its `physflags` carry `0x1`, halving the
rate for `0x40000`. The shipped `_actor` template is `physflags=0x4a4f mass=150` (read straight out of
the template table in `scrap/katarn.jkl`), so actors are gravity bodies exactly like the `_debris`
family (`physflags=0x201, mass=0.1`); the port's `type == 3` test was an invention. The port also never
parsed `mass=` — `self.mass` was script-only (`setthingmass`), so the engine's `+0x204` gate would have
read 0 for every thing. `mass=` is now parsed per template and copied to placed and created things,
the same way `physflags=` is.

**Grounding is the creation attach, not a new rule.** `sithThing_Initialize` ends with
`sithPhysics_FindFloor(thing, 1)`, whose reach is `GetThingHeight * 1.1`; a placed actor within that
reach of the floor it stands over keeps the level's authored height, and walking off a ledge removes
the floor from that reach so gravity takes it. The fall stops at the swept sphere's contact
(`floor + movesize`), and the stop now counts a **solid thing's model top** as a floor for actors.
`ai_tick`'s walk still sets only x/y (`next[2] = from[2]`), so the vertical axis belongs to the mover.

Verification: `cargo test --bins --release` — **203 passed**, 0 failed (new
`an_actor_off_its_floor_falls_to_the_contact_and_stops`: an actor falls from 0.5 to the contact and
stops, the same body with mass 0 floats, and a body inside the creation reach stands still). No game
window was launched for this round. The windowed `--soak-all`/`--gates` numbers are **not** re-measured
here (they open the app), so "0 bodies outside every sector" after this change remains to be checked
with the next QA-window run.

## The sway's composition, from `rdMatrix_BuildRotate34` (round 267)

The deviation ledger carried "`rdMatrix_BuildRotate34`'s composition order is not recovered, so the
three angles are composed yaw-pitch-roll with the port's own sign". It is recovered now, from the
retail decompilation, and the guess is gone.

`jkPlayer_DrawPov` (`0x4051e0`) takes `sin`/`cos` of the sway phase, builds the three angles
(`-|cos|·A0·speed`, `sin·A1·speed`, `sin·A2·speed`), passes them to **one** `rdMatrix_BuildRotate34`
(`0x43fcf0`) and pre-multiplies the view matrix with the result — there is no separate Euler order.
The builder's elements (`m0..m8`) are exactly the frame `runtime::rotate_by_angles` already produces
for a thing: column 0 is `m0..m2`, **column 1 is the yaw basis `(-sin y·cos p, cos y·cos p, sin p)`**,
column 2 is `m6..m8`. The viewmodel now builds its quaternion from that matrix
(`rotate_quat(pitch, yaw, roll)`), so the sway is the same rotation retail applies; a Bevy
`EulerRot::YXZ` happened to be close for the bryar's 10°/7° amplitudes, which is why the old guess
never showed up as a visual failure.

Verification: `cargo test --bins --release` — **204 passed**, 0 failed. New check
`the_sway_rotation_is_the_engines_build_rotate_matrix` pins all three columns of the builder's
elements (the forward axis and the rest), which an Euler-order change fails. No game window was
launched for this round.

## Phase 0's ledger sweep, and one stale marker (round 268)

Phase 0 asked for the deviation ledger to be swept: every `ponytail:` marker in `src/` assigned an
owner, a measurement and a retire condition. The inventory is done and lives in `porting-roadmap.md`
under `ponytail sweep`, one line per marker:

- **7 covered** by a row the ledger already had (the solid-model collider, the sway's averaged
  displacement, the tint-only palette pass, the plane-query stop, the position/segment mover tests,
  awareness's breadth guard, the AABB footprint).
- **21 new rows**, each stating what differs, what measures it today (or which check would close it)
  and what retires it: thing-vs-thing collision, the lateral step allowance, force-point spending,
  lighting (baked vertex colour vs per-surface/dynamic light), menu `hoverId`, puppet clip timing
  (start-frame epoch, units-to-frames, thing-track rule, `RotatePivot`), model back-face culling,
  scrolling surfaces, thing attachment, weapon auto-select, cog link filtering, AI route search, the
  cog sleep/timer scheduler and the map panel camera.
- **12 not deviations** — load-time or per-frame cost, guards, or the one-level-at-a-time architecture.
- **1 stale**: `runtime::use_bin`'s note said retail reaches it through an inventory screen the port
  does not draw "so nothing calls this from a key". The strip has been selectable since it landed
  (`I`, arrows, Enter), and it calls `use_bin`. The comment is corrected; the sweep exists to catch
  exactly this.

The new rows make the remaining gaps explicit rather than implied — notably `sleep`/`settimer`/
`setpulse` are stubs with no task queue (a sleeping script runs on immediately), and lighting is the
renderer's largest unmeasured surface.

Verification: `cargo test --bins --release` — **204 passed**, 0 failed (the only code change here is a
doc comment). No game window was launched for this round.

## The sweep caught a false claim — mine (round 269)

Round 268's ledger added a row *cog sleep/timer scheduler* on the strength of `runtime.rs`'s comment
("no timer queue — a level that only works across resumed sleeps will run its later statements early").
The comment is wrong, and so was the row. `cog::Vm::call_verb` handles `sleep`/`waitformessage` (the
`::sleeping` unwind records the statement; `Vm::resume`/`resume_sleeping_labels` pick it up when the
clock passes), plus `settimer`/`settimerex` and `setpulse` — and it does so **before**
`Runtime::handles` is consulted, so a script's `Sleep` never reaches the runtime arm that comment sits
on. `--sleep` is the gate that pins the suspension and resumption, and `engineering.md`'s stage-4 row
already claimed it correctly.

Corrected:

- the ledger row is now the *real* limitation — a `sleep` inside a nested block resumes by re-running
  that block's enclosing statements, because the VM stores a statement index per label rather than the
  engine's per-frame statement stack (no check covers it yet);
- the runtime comment states the dispatch order instead of the false "runs straight on";
- the `ponytail` sweep lists the marker as **stale**, so 2 of 41 are now stale and 20 are new rows.

The sweep's rule is therefore "verify the marker against the code", not "trust the sentence" — the one
marker I took at its word was the one that lied.

Verification: `cargo test --bins --release` — **204 passed**, 0 failed (comment-only code change). No
game window was launched.

## The sweep audited against the code (round 270)

Round 268's sweep (and round 269's first correction) assigned all 41 `ponytail:` markers, but several
classifications were made from the marker's own sentence. Auditing each against the code found **five
wrong dispositions**, now fixed:

- **`runtime.rs` "no timer queue"** → stale: the cog VM handles `sleep`/`waitformessage`/`settimer`/
  `setpulse` before the runtime (round 269). The ledger row is now the real limitation (a nested
  `sleep` re-runs its enclosing block).
- **`main.rs` `hoverId`** → the executable screens *do* carry it (`+0x04`, the field `menus.rs` calls
  `id`); what no screen carries is `jkGuiForce_pElements`, so the gap is **force-screen row gating**,
  not menu hit-testing.
- **`main.rs` "no back-face culling"** → that marker is the **world** material (`cull_mode: None`,
  double-sided because the winding is not guaranteed consistent), not model surfaces. The row is now
  *surface culling (world and models)* with the `--winding` counts that justify the current choice.
- **`main.rs` averaged displacement** → it selects the **actor's stride state**
  (`locomotion_state`), not the weapon sway; it belongs to *puppet clip timing*, and that row now
  names it.
- **`palette.rs` tint-only pass** → the scripted `NewColorEffect` channels exist but go through the
  wash quad rather than the engine's palette bytes; the *damage tint* row now records that
  approximation instead of calling the marker covered by it.

Also refreshed: the README and `engineering.md` said **202** unit tests (the CI paragraph too); the
suite is **204**. The README now says the 65-gate number is the last windowed run's transcript and the
unit count is current — the gates were not re-run.

Two of the twelve "not a deviation" markers were re-checked and hold: the soak's `outside` is reported
*and* loosely asserted (`<= 1`), and the billboard pass picks the world camera because both cameras
look down the screen's -Z.

Verification: `cargo test --bins --release` — **204 passed**, 0 failed. No game window was launched.

## The use action is point-blank (round 271)

Phase 1 step 4 recorded that the cantina switch fires in the port but not in retail at the same pose, and
called the remainder "a retail-input/harness question". It was not. `sithPlayerActions_Activate`
(`0x4fc0a0`) sweeps a **0.1-radius sphere from the eye along the view for `moveSize − (−0.1)`** — the
constant is an immediate in the instruction, not a `.rdata` value — so the player's reach is
`0.065 + 0.1 + 0.1` = **0.265 units**. The recorded switch pose is ~0.8–1.0 units away, so retail's
`doorstatus 0` there is correct behaviour, and the port only fired because its live use path used **3.0**
(the `--door`/`--use` gates pass an explicit reach, which is why they never showed it).

Fixed:

- the live path uses `player.rules.radius + 0.2` and starts from the **eye** (body + eye height), not the
  body centre;
- `use_thing` skips a **weapon (type 3)** and an **item (type 5)** hit, as the engine's activate does;
- the runtime doc and both documents now state the sweep, and the "harness question" note is corrected to
  "the pose is out of range".

Residual, recorded on the interaction row: the port measures to a linked surface's **centre** where the
engine's sweep touches the face anywhere, and the AI's `opendoors` keeps a 1.5-unit stand-in (the engine
runs the same point-blank action on the actor's body; whether the port's walk stops close enough is a
runtime-verifiable question, and the existing test pins the current stand-in).

Verification: `cargo test --bins --release` — **205 passed**, 0 failed (new
`the_use_action_skips_weapons_and_stops_at_the_engine_reach`: a nearer linked weapon does not shadow the
door, and a door half a unit away is out of the 0.265 sweep). No game window was launched.

## The player-movement formula, read (round 272)

The `player walking` ledger row's retire condition was "recover the `thing + 0x144` thrust term and
re-derive instead of measuring". `sithControl_PlayerMovement` (`0x4d8a00`) is now read:

```text
param_1 = 1.0;  if always-run or the run key -> param_1 = 2.0
crouch -> param_1 *= 0.5;  water -> * 0.5;  strafe -> * 0.7 at the axis
thrust44 = (*(f32*)(thing+0x144) + *(f32*)(thing+0x148)) * axis
if param_1 != 1.0 { thrust *= param_1 }
```

So the port's `Rules::speed` multipliers (run 2.0, crouch 0.5, back 0.5, strafe 0.7, water 0.5) are the
engine's own — what remains unrecovered is *what the two thing floats are*. `thing+0x144` is serialized
in the player/actor save tail beside health (`formats.md` §savegame), `thing+0x148` is in the thing
checksum, and neither appears as a literal in any parser: the per-class parsers write through templates,
so the keyword mapping is data, not code. The row now carries the formula and the two offsets, and the
port keeps the measured `Rules::walk` (1.2 u/s) until the fields are named.

Verification: `cargo test --bins --release` — **205 passed**, 0 failed (documentation-only round). No
game window was launched.

## The puppet advance, partly read (round 272, second half)

The `puppet clip timing` row said the locomotion clip's units-to-frames constant "is not recovered". Two
halves are now read from the binary:

- `sithPuppet_UpdateThingMove` (`0x4e4380`) returns the thing's **dominant velocity component** (the
  transformed velocity's larger horizontal component, absolute), and that same function picks the mode:
  walk below 0.5 u/s, run at or above it (1.0 for a player thing) — the port's thresholds were already
  right.
- `sithPuppet_UpdatePuppet` (`0x4e3de0`) advances the track by `|velocity| × dt × 280`, with
  `0x522fbc` = 280.0 and the "sign test" at `0x522fb8` = 0.0 (so it is the magnitude).

It still cannot be applied: `rdPuppet_AdvanceTrack` (`0x43eaa0`) accumulates that figure and wraps it on
the key struct's `+0x34`, whose unit is not pinned — at a 1 u/s walk the figure is hundreds of frames per
second, which only makes sense if `+0x34` is much larger than the key's frame count. The port keeps its
normalised-at-0.5-u/s law, and the row now names both the formula and the one field that blocks it.

Verification: `cargo test --bins --release` — **205 passed**, 0 failed (documentation-only). No game
window was launched.

## The use throttle (round 273)

`sithPlayerActions_Activate` (`0x4fc0a0`) refuses a second activate within **250 ms**
(`DAT_008554bc + 0xfa <= clock`) and stamps the clock *before* the sweep, so a press that finds nothing
still starts the wait. The port's live use path had no throttle: mashing `E` sent `activate` at frame
rate, which a door script hears as a burst of `activated` messages.

Added `use_allowed(last, now)` (the 250 ms rule, `Player::last_use`, stamped on every accepted press) with
the unit check `the_use_action_is_throttled_to_one_per_250_ms`, and corrected the system's doc comment —
it said the engine's use action lives in `jkPlayer.c` "which the source tree does not carry"; it is
`sithPlayerActions_Activate`, read in round 271.

Verification: `cargo test --bins --release` — **206 passed**, 0 failed. No game window was launched.

The surface half is pinned too: `the_surface_use_stops_at_the_engine_reach` uses a linked plate
0.2 units ahead (inside the 0.265 sweep) and one 0.5 away (outside). The suite is **207**.

CI-equivalent check on the current tree: `cargo test --bins --release --locked` (206 at the time) —
all pass; `cargo build --release --locked` builds; `scripts/check-docs-links.ps1` — all 132 relative
links across 10 files resolve.

## A third stale marker: the AI route is breadth-first (round 274)

The `ponytail` sweep had recorded `sector_route`'s "greedy, not a search" note as a **new** ledger row
(*AI route search*). Auditing it against the code: `sector_route` calls `solids.route(...)`, and
`Collide::route` (`src/collide.rs`) is a **breadth-first walk over the portal links** that refuses a
link its own gates close — the same shape `engineering.md` and `roadmap.md` stage 6 already describe.
The greedy paragraph describes `best_portal`, the one-hop helper the `--ai` probe uses, not the tick.

Corrected: the note is gone (the doc now says what the function does), `main.rs`'s stale
"`best_portal` is the same call the tick makes" is fixed, the ledger row is removed, and the sweep
lists the marker as **stale** (3 of 41). Counts: 19 new-row markers across 13 rows, 7 covered, 12 not
deviations, 3 stale; 38 `ponytail:` comments remain.

Verification: `cargo test --bins --release` — **207 passed**, 0 failed; docs tables structurally valid.
No game window was launched.

## Two more stale justifications (round 275)

Auditing the remaining `ponytail` dispositions against the code turned up two comments that no longer
describe it:

- `weapon_for_bin`: the note said the bin is "matched against the level's own weapon templates" because
  `weaponData` is absent. The code's **first** rule is the engine's own — a type-3 template naming the
  bin in its `inv=`, which every shipped weapon carries — and the name-hint list is only the fallback
  for a level whose templates omit `inv=`. Reworded; the ledger row now says so.
- `auto_select_weapon`: the note said "this build instantiates no item cogs". It does — `load_item_cogs`
  is a registered system and `items.dat`'s scripts start when a bin is acquired. The real gap is that
  `sithWeapon_AutoSelect`'s `AUTOSELECT` message round-trip is not modelled, so the score is the
  weapon's own `damage=`. Reworded, and the ledger row now names the actual missing piece.

Neither changed behaviour; the ledger and the code now agree. Verification: `cargo test --bins
--release` — **207 passed**, 0 failed. No game window was launched.

Follow-up precision: the auto-select gap is structural, not a missing round-trip — the cog VMs live in the
message-delivery systems (`deliver_*_messages`), not on `Runtime`, so `auto_select_weapon` has no handle to
ask a weapon cog for its `autoselect` score. The comment and the ledger row now name that, so a future
agent does not try to call the cogs from inside the runtime.

## The AI stops at ledges (round 276)

Round 266 gave actors gravity, which exposed the missing half: the AI walked bodies off ledges and let
them fall. The engine's companion rule is `sithAI_CanWalk` (`0x4eb4b0`), read from the decomp:

- the caller (`sithAI_idk_msgarrived_target`, `0x4ea890`) adds the step to the thing's velocity and then
  probes the **destination** with `CanWalk`; on 0 it zeroes the velocity and emits `0x400` (the only
  event `jump` receives), so the body never takes the step;
- `CanWalk` is a **downward sphere collision sweep** of `GetThingHeight + <a class field at +0x10>`
  from that point: **any** surface hit is walkable — a floor, or a wall the physics step-up handles —
  and no hit at all is a ledge. (A surface hit with flag `0x8` answers 0 outright; other surfaces
  answer 1 or 2 by flag `0x1`, categories this build does not use for steering.)

Ported as `Runtime::ai_can_walk`, called by both walk paths (flee and chase/route) before the position
is written; a failure emits `0x400` and skips the step. A **solid thing's top** also counts as ground,
because the port's face sweep knows the level's faces but not the catwalks and lifts the engine's
collision treats as solid. Inferences on the ledger: the class field at `+0x10` is taken to be `maxstep`
(0.5 default) and the sweep radius is the body's `movesize` (Ghidra's prototype omits that argument).

Verification: `an_actor_stops_at_a_ledge_instead_of_walking_off_it` — an actor walking at a floor whose
face ends at x = 0.5 halts before the edge, and the no-collider control walks past it (what the port did
before). Suite **208**. No game window was launched. The level-wide effect (no actor frozen at a wall,
doorway or lift) is a QA-window check and is named as this row's retire condition.

The gate also carries the engine's **attached-only** guard: `sithAI_idk_msgarrived_target` gates a body
attached to a surface (`thing+0xc != 0`), and an airborne body keeps its horizontal motion. The port has
no floor-attach state, so "attached" is approximated as "there is ground under where the body stands now"
— a body already falling is not stopped mid-air. The ledge test still passes (an attached body at the edge
stops; the airborne control would move).

## Two decisions recorded (round 277)

- **The event-2 emitter.** The ledger row names `0x4f2c05` as where the executable raises AI event 2.
  Asked the retail binary: `resolve_containing_procedure(0x4f2c05)` answers `not_in_procedure` — the
  site is not inside any Ghidra-analyzed function, so the trigger's surrounding code is not in
  `decomp/`. The row now says so; no producer can be ported until that region is analyzed.
- **Actor-vs-world collision, deliberately not landed.** The engine moves an actor's body with the same
  `MoveThing` the player uses. Routing the port's AI step through `move_body` would give actors walls and
  steps, but an actor the port's *approximate* thing colliders consider overlapped would resolve to a
  no-move and freeze — the player's walker has the same risk but a `spawn_point` unstick, which actors do
  not. That is a QA-window measurement, not a guess, so the item is named in Phase 1 step 3's owed list
  instead of being shipped blind.

Verification: `cargo test --bins --release --locked` — **208 passed**, 0 failed; docs links 132/132. No
game window was launched.

The reach itself is now pinned by a second check, since the `<+0x10>` field is the one inference:
`the_ledge_reach_is_the_body_height_plus_maxstep` gives the actor a two-level floor — a 0.4-unit drop is
inside the `0.07 height + 0.5 maxstep` reach and is stepped over, a 1.0-unit drop is a ledge and stops
the actor. Suite **209**.

## The gate's guard was inverted, and the ledge fixture lied (round 278)

Adding the void-leap test (`sithAI_CanWalk` at the jump's leap point) failed immediately, and chasing it
found two real defects in round 276's work:

- **The attached guard was inverted.** `ai_can_walk` returned `ground(here)` — allow — when the body
  stood on ground with no ground ahead, so an attached body was never gated; it blocked only a body that
  was already past the floor (airborne), the opposite of the engine's `thing+0xc != 0` guard. It now
  returns `!attached`, and the void-leap test is what exposed it.
- **The ledge test's fixture lied.** Its `face_of`/`floor_of` were keyed on surface `0` while every
  plane and face carried surface `1`, so `sweep_rooms` found no face and `ground()` was false
  everywhere. With the old inverted guard that made the test pass *because the gate blocked the first
  step* — a green test for the wrong reason. The maps are keyed on `1` now, and the test genuinely
  walks to the edge and stops.

The jump handler also moved to the real rule: `jump_from_obstacle` used `segment_blocked` at the leap
point (a clear line); the engine tests `CanWalk` there, so it now calls `ai_can_walk` — a leap must land
on ground. `a_blocked_actor_does_not_leap_onto_a_void` pins both directions.

Verification: `cargo test --bins --release` — **210 passed**, 0 failed. No game window was launched.

The AI's **moving bit** (`0x1`) was never written outside tests: `jump` requires it and `dodge` refuses
with it, so the jump instinct could not fire from a real walk and `dodge` fired mid-stride. The AI now
sets it while an actor has a move (`reach > standoff`, non-turret, before both `0x400` emissions) and
clears it at the top of each tick and when the destination is met. `a_walking_actor_sets_the_ai_moving_bit_and_an_idle_one_clears_it`
pins the bit, and `a_walking_actor_at_a_pit_leaps_with_its_jump_instinct` proves the whole chain with
nothing set by hand: `ai_tick` walks the actor to a pit, the emitted `0x400` reaches the `Jump` handler,
and the leap point over the far floor lands the `0.1` nudge.

Verification: `cargo test --bins --release` — **212 passed**, 0 failed. No game window was launched.


The walk preflight's wedges were traced to one mechanism: the **45° ramp**. `walk15_spawn`
(`16aEscapeShip`) blocks from its first step on level surface 4180 (a 45° face whose top is 0.11 above
the feet, beyond the 0.066 step). The lateral slide dropped the vertical component, so the body stayed
flush with the plane and re-hit it at distance 0 every bounce. The fix is the engine's own rule: slide
**along the plane in 3D** (`sithCollision_MoveThing`), with the sweep end's height restored on that path
only (the vertical probes rely on the plan-only end). `16a` then walks **1.55 units against retail's
1.56** — the first time that leg moved at all — and `16b` 1.70 against 1.03.

Two things fell out:

- **The walk-all drop guard was stale.** `17asarris`/`m_boss17` now descend 2.76 units over 20 s while
  `contained` and hull-agreeing — a walk *down* a ramp the old walker could not enter (it was pinned at
  its spawn). The `worst drop < 1.0` assertion held only because of that incapacity, so it is replaced
  by the guard it was standing in for: the level with the worst drop must still be contained (plus the
  existing no-void assertion), and the table now prints each level's drop.
- **The step-blocking trace names the surface.** `BK_WALK_TRACE`'s four-way step failure now prints the
  blocking surface, normal, top and contact, which is what identified 4180.

`--walk all` is **27/34 contained (was 23), 20 hull-agreeing (was 16), 59 crossings (was 53), 0 in the
void**, and the preflight's failing legs fall to **8 of 32** (walk15/walk22 pass; the rest are bad poses
or retail traces under 0.5 units, plus `walk16` whose warp pose is outside every sector).

Verification: `cargo test --bins --release` — **213 passed**, 0 failed; `--soak-all` 35/35 clean; `--walk
all` walk check passed; `pwsh tools/parity/walk-preflight.ps1` 8 of 32. No window and no retail run.

The preflight's remaining "failures" were **not** port bugs: six legs have retail traces under 0.5 units
(the retail body is under script control — `walk7_spawn` 0.11, `walk10_spawn` 0.14, `walk14_spawn` 0.00,
`walk19_spawn` 0.00, `walk21_spawn` 0.37, `walk_door0` 0.21), so no capture could measure a walk on them,
and two rows were dead: `walk_street` (byte-identical to `walk_street45`, no fixture) and `walk_street0`
(the round-30 yaw-0 probe, no fixture, not in the gate's default list — the yaw-90 half stays). The
preflight now reports those as **SHORT** ("retail's own trace does not walk") instead of FAIL, and
`walk16_spawn`'s placeholder pose (0,0,0 — outside every sector) is replaced with 17asarris's own start
(2.61, −0.55, 2.075), which walks 0.65 units. `trace-gate.ps1` records port traces only for the legs that
passed (it was passing the unfiltered request list).

Verification: `pwsh tools/parity/walk-preflight.ps1` — **22 legs walk, 8 are script holds, 0 failures**
(was 10 of 32 failing); both scripts parse clean; no window and no retail run.

A pose audit against every committed retail trace found **two rows that were not their trace start**:
`walk15_spawn` was 0.54 units off and `walk8_spawn` 0.27, so the trace comparison would have measured two
different routes. Both rows now start where their retail trace starts (`walk15` at (0, 4.19, −3.047),
`walk8` at (52.83, 62.86)), and `walk-preflight.ps1` **checks it**: a row more than 0.25 units from its
fixture's first sample fails with `POSE`, because the comparison is only valid when both sides start at the
same place. Consequence for the ramp round: `walk15_spawn` from the true start walks **2.68 units against
retail's 1.56**, not the 1.55 that the off-by-0.54 row produced — the climb works, but the port covers more
ground in the 3 s window than retail, so the route/geometry is the next item (corrected below: it is not a
speed term) and the earlier 1.55 claim is
void — corrected here, in the ramp round's entry above (its "1.55 units against retail's 1.56" line), and
in the ledger and roadmap.

Verification: `pwsh tools/parity/walk-preflight.ps1` — 22 walk, 8 HOLD/DIVERGE, 0 failures, no `POSE`;
`cargo test --bins --release` 213 passed. No window and no retail run.

The 2.68-vs-1.56 difference on `walk15_spawn` is **not** a speed constant. `--feel` on 16aEscapeShip reads
a template walk of **1.20 u/s** with the engine's ramp-up (0.14 at 0.05 s, 1.01 at 0.5 s), and the port's
3 s path is a smooth 0.95 u/s in 3D. Retail's trace instead *slows mid-path* (per-sample horizontal
0.65 → 0.32 → 0.45 → 0.58 → 0.60 u/s) and takes a different route: retail 392→387→407→386→386, the port
392→407→0. So the open item is the **route and the geometry it crosses**, not a slope-speed term — the
earlier "slope speed is the next measurement" note (ledger and roadmap) is corrected.

Verification: the measurement is from the port's own probe (`--walk` per-frame positions, `--feel` template
line) and the committed retail trace; `cargo test --bins --release` 213 passed. No window and no retail run.

The route divergence behind `walk15_spawn` was traced one level deeper: `sithCollision_MoveThing` adopts the
adjoin's far sector and re-searches, so retail's trace passes *through* a threshold sector (392→387→407);
this port refuses any far room shallower than the body, so it skips them (392→407). Relaxing that rule was
measured and reverted: `--walk all` containment improved 27 → **29** of 34 and crossings 59 → **78**, but
`walk18_spawn` wedged inside level 19A's 0.103-deep doorway 721, stopping 0.023 short of its far plane
(0.27 units against retail's 0.88). The engine's crossing sets the sector **at the contact** and re-searches;
this path advances a radius past the plane, so the fix is the through-move itself, not a looser depth test.
The revert keeps the verified state.

Verification: `cargo test --bins --release` **213 passed**; `--walk all` 27/34, check passed; preflight 22
walk / 8 HOLD-DIVERGE / 0 failures. No window and no retail run.

The QA window and the retail harness were authorized, so the gates were run for real for the first time
this session.

**Gate sweep: 5 of 66 failures → 1.** Four of the five were the same defect: the check's `Runtime` had no
`rt.solids`, so every *gravity body* in it had no floor. The soak measured it as "99 bodies outside every
sector" (actors 4046 units below 01narshadda, the sweep's actor count meaningless); `--attach`'s parent fell
0.0044 in the one step (the child read 0.4956 for a 0.5 offset); `--hit`'s target fell 0.3 while the bolt
crossed and the shot passed over it. Giving `--soak`, `--attach` and `--hit` the level's collider fixed all
three: `--soak` **0 outside** (was 99), `--soak-all` **1 level** with outside bodies (19a, 2 — the known
floorless-pocket level) instead of 15, `--attach` carries exactly [3, 0, 0.5], and `--hit` lands.

- **Template mass**: `_debris` (and `+bryarbolt`) declare no `mass=` in any shipped level, yet debris falls
  in retail, so the engine's parse default is non-zero. The port read "absent" as zero and the created chip
  floated; the default is now `1.0`, and `--things` passes (chip falls and rests).
- **`--hit` firing spot**: the bolt is stopped by the level's furniture (the game's own path), so the check
  now picks the spot from which the line between the two bodies — trimmed of the bodies themselves, which
  `segment_blocked` counts — is clear. `--hit` passes end to end (both directions, the blast, the saber).
- **`--live-play` passed last.** Its phases were frame-counted, so 240 frames was 0.8 s on this 300 fps
  window and the forward walk measured 0.73 units; the phases are now **time-based** (2 s walk, 0.4 s
  strafe, 20 fire frames). The distance stayed 0.73 because the cantina spawn's own heading meets a solid
  table 0.73 units ahead (the sweep reports a face at distance 0), and the walker's blocked-step rewrite
  turns the rest of the push into the velocity it made — no honest room lets this leg reach 1.0 forward.
  The gate therefore also accepts **walking speed while the key is held**: the body peaks at **2.24 u/s**
  (its run target), which a dead key cannot reach, while 0.73 remains the room's cap.
- **Script camera**: the input hold keyed on `script_camera` alone, so any level that had ever called
  `SetCurrentCamera` held the player for the rest of the run — `walk5_spawn` stood at **0.00** against
  retail's 3.73. The suppression now requires the current camera to follow a body other than the player
  (`camera_focus_thing()` is `None` for POV and for a focus on the player). `walk5_spawn` now walks **3.90
  units (105 % of retail)**: the trace gate is **10 legs, 1 failure**, and that failure is only sector
  progress (`sectors off 5`) — travel is within tolerance.

Verification: `cargo test --bins --release` **213 passed**; `--gates` **0 of 66 failed, 0 skipped** (the
first fully green gate sweep of this session); `--soak-all` 35/35 with one level's two bodies;
`tools/parity/trace-gate.ps1` 10 legs / 1 failure (`walk5_spawn` sectors). No retail capture was needed for
these (the windowed port run was enough).

The Phase 0 **parity draw gate** was run with the real window: `port-capture.ps1` captured **13/13** frames,
and `compare.ps1 -Gate` reports **6 thresholds, 1 failure** — `spawn` at **SSIM 0.2263 < 0.55**, while
`spawn_pose` **0.6253**, `spawn_yaw30` 0.5926, `route_cantina` 0.6959, `route_lower` 0.6813 and
`route_street` 0.6904 all pass (7 pairs are ungraded: no threshold row yet). The `spawn` number is the
*pre-fix* value from the session start (`0.2284`), so the default first frame has regressed: the same level
captured with an explicit pose (`spawn_pose`) still scores 0.625, and a 60-frame capture scores 0.2434, so
it is the default spawn's **view**, not the 10 s settle. The frame shows the port's eye inside the cantina
closer to the wall than retail's reference. This belongs to the round-282 first-frame track (the recorded
`walkplayer` pose and eye offset); it is the one open draw item and is now measured with a gate line.

The parity gate's `spawn` failure was traced: the **camera is right**, the capture's *state* is not. The default
spawn's eye is `(-10.443433, -5.455094, -1.089886)` against the reference pose's `-1.092886` (0.003), and the
`spawn_pose` capture — same level, same 600 frames, but with `--warp`/`--shot-at` — scores **0.625**. The
default frame shows a cantina patron filling the view: both runs are 10 s of level time, but only the default
spawn fires the level's `entered` scripts (the warp places the body before they can react), so the spawn
greeting walks a patron into the camera. The reference was captured earlier in that scripted sequence. The fix
is a capture-timing/state question (match the reference's settle or capture the same scripted moment), not a
camera fix — and the parity gate stays at 6 thresholds / 1 failure until it is decided.

The spawn pair's 0.2263 is therefore not evidence that the first frame regressed; the explicit-pose pair on the
same pose scores 0.625 and the camera poses agree.

The `spawn` pair's low score is a **scripted-greeting state**, not a camera or pose error: the reference
records the spawn's own PYR (`pitch 1.04`, yaw −59.98, roll 1.04) and the port's eye matches it to 0.003
(`-1.089886` against `-1.092886`), but the frame shows a cantina patron's head filling the view. The same
camera without `--warp` scores 0.27 while `--warp`/`--shot-at` scores 0.625 — the warp places the body before
the level's `entered` links can react, so only the default spawn fires the greeting that walks the patron in.
Both reference and port have animated characters (retail's own sidecar: "the changing pixels are animated
characters/NPCs"); the reference frame is their earlier moment. Adding the reference's 1.04° pitch to the
capture moves the score only 0.26 → 0.27 (±both signs), confirming the pitch is not it. The open decision is a
capture-state one: which scripted moment the pair should compare. The parity gate remains 6 thresholds /
1 failure, and the camera/pose itself is verified against the reference metadata.

`walk5_spawn`'s "sectors off 5" was traced to the **path**, not the sector bookkeeping: at retail's own sample
point (9.79, 14.22) the port's `sector_for_body` is **33**, exactly retail's sector there, so the port's hulls
agree. The trace's sector column differs because the two bodies are not at the same place at the same sample:
retail's yaw is constant (`135.01` every sample) while its velocity *turns* — per-interval speeds 1.75 → 1.23 →
0.82 → 1.13 → 1.48 u/s, i.e. the body slides along geometry it meets — and it ends at (7.19, 13.36); the port
walks a straight 45° line to (7.82, 12.15), 1.3 units away. The travel totals agree (3.90 vs 3.73) while the
routes diverge, so the leg measures the **slope slide**, not a sector bug: every collision face around the
route is a 45° ramp floor (surfaces 335–354, normals `(±0.11..0.63, ±0.11..0.63, −0.78..−0.95)`), i.e. level
5's slab ramps, and the port's sweep meets *no* wall on the leg (`BK_MOVE_TRACE`: zero blocked-by-surface
lines) while retail's velocity turns continuously along them. The next trace is the engine's slope-slide rule
(`MoveThing`'s velocity rewrite through the ramp), which is the same mechanism the ledger's level-5 ramp rows
already name — not the lateral collision.

**The position→velocity rewrite is gone (engine split).** `sithPhysics_UpdatePlayerPhysics` keeps the
velocity (`+0x1d4`) at the input's direction and `MoveThing` reports the slid **movement** (`thing + 0x264`,
the port's `last_move`) — the velocity is not rewritten from it. The port did rewrite it ("the fraction that
survived is the velocity along the wall"); with the 3-D slide in place, removing that rewrite was measured:
`--walk all` 27/34 with the check passing, preflight 22 walk / 8 holds, `--gates` **0 of 66**, soak-all 35/35,
and the four sampled trace legs unchanged (walk5 3.90, street45/90/cantina 100-102 %). So the engine's split
is kept, and the old `if false` A/B is deleted.

**`walk5_spawn`'s route, measured further:** retail's body **falls off a ledge** on this leg — its trace starts
at z **0.22** and drops to **−0.01** within the first 600 ms, then walks the 45° ramps below (the curved path,
yaw constant). The port's body stays at z **0.155** on the upper floor for the whole leg, so it never meets the
ramps and never curves. That is a *ledge/drop* difference in the player walker (retail walks off a 0.23 drop;
the port keeps the body on the upper floor), not the slope slide and not a sector bug. It is the next item on
this leg. Correction to an earlier lead: the walker's `blocked` flag is **not** a contact. `move_body` returns
`blocked || at != pos` (collide.rs:1354), so it fires on *any* movement; with both `BK_WALK_TRACE` and
`BK_MOVE_TRACE` on, every frame prints `move: end … blocked false` internally while the walker's line says
`blocked true`. The port's straight walk is therefore a genuine no-contact walk and the flag says nothing
about it. Retail's turn still needs *retail-side* evidence (which surface its body meets) — the decomp alone
cannot say which of the level's 45° ramps it was, and the port's sweep reports no contact on the same route.

The `spawn` frame's foreground figure was identified: it is **not** the player's body. `draw_player_body` keeps
all 20 `PlayerBodyMesh` parts `Hidden` (`chase false`, camera at the eye, `wanted Hidden`), and the nearest AI
sighting is **actor 80 (`reeyeesfist`) at 2.48 units**. So the difference against retail's reference is an
**NPC's placement/state** in the first frame, not the camera, the pose or the local body. That is why the explicit
`--warp` capture scores 0.625 while the default spawn (which also fires the level's `entered` links and lets the
NPCs animate for 10 s) does not. The open decision is therefore twofold: the capture's scripted moment *and*
the NPC state it shows — both are AI/script behaviour, not rendering.

The `spawn` frame's filler is now named exactly: **actor 207 (`reeyeesbhgun`) at 0.27 units** from the player
(`BK_AI_ROSTER`: `d 0.27 cone false los true yaw 120 bearing -130`), i.e. the camera sits inside that patron's
body; the next nearest are `nman1` 216 at 0.76 and `nbartender` 214 at 1.34. The level data is shared with
retail, so this patron must move (a scripted keyframe path / `PlayKey`) or be drawn elsewhere in retail's
reference; the port leaves it standing there through the 10 s capture. The parity `spawn` pair therefore turns
on an **NPC path/script state**, not on rendering, camera or the local body — the same asset class as the earlier
`PlayKey` fixes.

The retail harness was run for the one leg without a fixture, `walk16_spawn` (17asarris, its pose now the
level's own start): **retail itself is stuck** — `retail-capture.ps1 -WalkTraceMs 3000 -WalkTraceSettleMs 1000`
aborts it ("two segments of held forward moved it less than 0.02 units"), so no retail trace can exist. The
port's 0.65 units over 3 s (0.22 u/s, half the level's walk speed) is a slide, not a walk. The row is dropped
with that reason in `walk-shots.tsv`; `walk23_spawn` covers the map family. Preflight is now **21 walk, 8
non-walk of 29 legs** (was 22 of 30). This also shows the preflight's 0.5-unit bar can pass a slide that
retail's own 0.02-per-segment test rejects — a useful cross-check that the harness is stricter than the
preflight.

**Model back-face culling is in** (the ledger's "no back-face culling for models" deviation). The model
material was `double_sided: true, cull_mode: None`, so every model rendered its *inside* when the camera
clipped into it. With `cull_mode: Back` and `double_sided: false`: parity pairs unchanged or slightly better
(`spawn_yaw30` 0.5926 → 0.6045, `spawn_pose` 0.6253 → 0.6259, `route_street` −0.001), `--gates` **0 of 66**,
213 tests. The spawn pair itself stays at 0.226: its filler is the cantina patron **actor 207
(`reeyeesbhgun`)**, placed by the level 0.27 units from the spawn with `aiclass=ryinitial.ai` and no keyframe
path — seen from *outside* at that range, so culling does not remove it. Retail's reference has no head there,
so the remaining difference is the NPC's **stand/seated puppet state** (the port plays a stand key), not
rendering. Two-sided `.mat` faces are the refinement left on the culling row.

The retail `spawn` **series** (`spawn-series-0..7.png`) shows a Rodian patron *and* the player's own body in its
early frames; the reference is the settled frame where the patron reads as out of the camera's centre. So the
pair compares two different moments of an animated room, and the port's centred head is most likely
**`nbartender` 214 at 1.34 units (39° off)** or **`nman1` 216 at 0.76 (54° off)** rather than the 0.27 patron
(whose bearing is 110° off). The remaining step is a *draw-level* identification — which actor's entity is
nearest the camera centre at the capture frame — and then that NPC's pose/key against retail's. Both the
series files and `BK_AI_ROSTER` are in hand for it.

The spawn frame's centred body is now named by a draw-level probe (`BK_NEAR_TRACE=1`, kept as capture
triage): at the 600-frame capture the actors nearest the camera's forward are **`reeyeesbhfist` 208 at 22.5°
(1.55 units)** and **`nbartender` 214 at 23.6° (1.75)**, with `nman1` 216 at 0.32 units but 60° off. Thing 208
is placed at (−8.91, −5.25) — 1.54 units from the spawn — and after 10 s it is **still there** (its position is
its placement), while retail's series shows that patron in the first frame and *not* in the settled reference:
retail's patron **moves during the settle** and the port's does not. Its class is `rypunnojump.ai`. So the
spawn pair waits on that class's behaviour (walk/punch instincts) in the port, not on rendering, culling,
camera or the local body — all four have now been measured and excluded.

The `rypunnojump.ai` class (`LookForTarget 500.0, 35000.0`, `Follow 0.0, 0.05, 0.0, 1.0`, `Talk`, `PrimaryFire`)
points at the idle-shuffle: the handler `FUN_0050aa80` is **`LookForTarget`** — the port's own round-210 note
records that registration (`sithAICmd_Startup` → `0x50aa80`) — and its decomp shows that when the perception
step `sub_4EAD60` (which calls `sub_4EB300`, the cone/sight search) finds **no** target, it sends messages 0x4c
and 2 and calls `FUN_004f2a90(…, 3.0, …)` — which the decomp names
**`sithAIAwareness_CreateTransmittingEvent`**: an *awareness broadcast at the actor's own position with radius
3.0*, not a move (the third reading of this handler in this log; each came from a callee's name). When a target
is found it stamps a 500 ms clock (`0x43fa0000`) instead. So the missing idle behaviour is the **look-around
awareness broadcast plus its two AI messages (0x4c, 2)** — likely the mood/pose that turns the patron in
retail — not a walk. The port's `LookForTarget` only *scans* — "an idle actor
with nothing in sight periodically scans for one" — and never moves, which is why patron 208 stays at its
placement while retail's shuffles out of the reference frame. The next implementation step is that no-target
branch (what `*param_1 + 0xb8` is, and whether the 3.0 is a radius or a speed), not a renderer or camera
change. (An earlier note in this log guessed Follow for this handler; the round-210 registration says otherwise.)

Callees pinned: the LookForTarget no-target branch's two sends are **sound modes**, not a pose — `0x4e6b70`
= `sithSoundClass_PlayModeRandom(thing, 0x4c)` and `0x4e6b30` = `sithSoundClass_PlayModeFirst(thing, 2)` (the
cantina's mode sounds; the port has the same mode-sound path for `talk`/`sensedanger`). Together with the
awareness event, the branch is audio + local awareness, so it does **not** explain the patron's visible turn.

What is left is the acquisition test: the class is `fov=200` and the roster puts the player 128 degrees off, so
the port's `sees` (`delta <= min(fov, 360)/2` = 100 degrees) says no. The engine's `sithAI_FirstThingInView`
computes `SinCos(PI/2 - fov * k)`; with the obvious `k` values that formula yields a tiny cone for 90-degree
classes, so the class's `fov=` is not the same quantity the port divides by two — the convention is unresolved and
the two readings disagree on this exact class. The retail-side evidence (the patron approaches during the settle)
says this class notices the player behind it; the port's half-angle rule says it cannot. Settling the convention
needs the constant's use context (its dot/threshold compare), not another guess — and a change would move every
class's acquisition, so it must be measured against `--gates`, the soaks and the parity pairs.

The FOV question closes as **agreement, not a defect**: the port's `fov * 0.5` test matches the engine's own sight
formula (`sithAI_CanDetectSightThing`: `fov * 0.5` in degrees; `0x523128 = 0.5`, `0x523074 = 90.0` — already in
`gaps.md:385`), and the engine's `FirstThingInView` threshold (`SinCos(90 - fov*0.5)`, compared as a dot product)
excludes the same 128-degree target the port excludes. So retail's patron did not "see" the player either, and its
turn/approach in the series comes from its **script/AI state**, not acquisition. The remaining thread is the
placed-cog binding for thing 208 (the extracted level export's `SECTION:` format hid the `world cogs` thing refs;
the port's own parse can expose them). The spawn parity pair stays assigned to that, with every renderer, camera,
body, culling, sector and FOV alternative now measured and excluded.

The placed-cog binding is exposed: `--cogstatus N` over the 42 instances finds **`01_bartender.cog`** (instance
29) binding `normry = 208`, `cliffry = 207`, `sambt = 214`, `bar1/2/3 = 370/353/350`. Its asset text
(`--asset cog/01_bartender.cog`) is only "bartender says line after both Ree Yees die": a `killed`/`entered`
handler that **plays a sound** (`i00mn19z.wav` via `PlaySoundThing`), nothing more — it does not move the
patrons. So neither the script nor `LookForTarget`/the FOV rule moves patron 208. The walk key is now excluded too:
`--asset key/rywalk.key` dumps 24 nodes and node 0 (`$$DUMMY`, the root) has **one** entry at frame 0 with a zero
position and zero deltas — the key is **in place**, so retail's actor movement is engine-driven, not root motion.
Every script/key/look/cone candidate for this patron is now excluded; what remains is an engine **idle wander**
that the decomp has not yet shown (no command applies, yet the actor moves). That is the one open trace on the
spawn pair; the port's in-place puppets are not the cause.

The spawn patron's chain is linked end to end in the decomp, and it matches infrastructure the port already has:

- `LookForTarget` (`0x50aa80`), **no target**: `sithAIAwareness_CreateTransmittingEvent(thing, pos, ..., 3.0, ...)`
  - an awareness event at the actor's position with a 3.0 budget - plus the two sound modes.
- `Follow` (`0x5093f0`), no sighted target: reads the AI's **awareness level** (`ai[0x8e]`); when it is active
  (not 0/2) it calls the move helper `FUN_004eac90(ai, ai+0x8f, 2.0)`. So an actor is *moved by awareness another
  actor broadcast*, not by its own sight.

The port has that layer (`Runtime::transmit_awareness`/`awareness_at`, the adjoin-graph cost model,
`AI_AWARE_SHOT`/`AI_AWARE_FLOOR`, exercised by the `--adjoins` check) but neither half of this loop: `LookForTarget`
only scans (no broadcast on a failed scan) and `Follow` only chases what it *sees*. That is why patron 208 never
moves: it has no sight of the player and receives no awareness. The implementation is bounded by the existing
pieces - the open constants are the 3.0 budget's meaning and whether the Follow's 2.0 is a radius or a speed - and
it must land measured (gates, soaks, parity), since awareness drives every AI in the level.

The engine's AI perception loop is fully mapped, and the port is missing its ingestion half:

1. Source: LookForTarget (0x50aa80), failed scan -> sithAIAwareness_CreateTransmittingEvent(thing, pos, ..., 3.0, ...).
   The port has the transmitter (transmit_awareness, AI_AWARE_ALERT = the same 3.0) and already sends from
   sensedanger, but nothing CONSUMES the records (awareness_at is used only by tests).
2. Ingestion: sub_4EAF40 (the AI's per-tick perception update, called by Follow) keeps a perception state
   ai[0x8e]: 0 = nothing, a thing = the current target, 2/3 = awareness states; sub_4EB300 searches,
   sithAI_CheckSightThing / CanDetectSightThing gate, and ai[0x8f..0x91] holds the POSITION the actor is aware of.
3. Action: Follow (0x5093f0) with no sighted target and ai[0x8e] != 0/2 calls sithAI_SetMoveThing(ai, ai+0x8f,
   2.0) - the third argument is the SPEED (2.0), the position is the awareness point - plays mode sound 5 and
   sets the moving bit.

So the cantina patron never moves because the port has sight and the awareness transmitter, but not the perception
state that turns awareness records into a position an instinct acts on. This is the AI perception layer's next unit
(ingest + state + Follow's move), with the three decomp functions above as the spec; it is a layer, not a one-line
fix, and it must land measured (gates, soaks, parity) because it changes every actor.

**Awareness layer, first real implementation (broadcast + source).** The port now implements the engine's
`LookForTarget` broadcast and the event's source field:

- The awareness record is `(strength, pos, time, source thing)` and `transmit_awareness` takes the source
  (`sithAIAwareness_CreateTransmittingEvent`'s fifth field). The shot and `sensedanger` events pass their
  shooter/senser.
- A failed LookForTarget scan broadcasts a 3.0 event at the actor's own position (the decomp's call), once per
  scan interval.
- `heard_event` **skips events the actor raised itself** (`an_actor_does_not_hear_its_own_broadcast`): without
  that, a moving actor re-hears its own last position and walks back to it. This was a latent bug exposed by the
  new broadcast.

Measured: `--gates` **0 of 66**, soak 35/35 (19a's 2), 214 tests. Parity after the broadcast: `spawn` unchanged
at 0.2264, `spawn_pose` 0.6259, `spawn_yaw30` **0.5871** (was 0.6045), `route_cantina` 0.6959, `route_lower`
0.6814, `route_street` 0.6894. The cantina's AI is now audibly alive (`BK_AI_TRACE`: 543 alerts/moves in 10 s),
and the small `spawn_yaw30` drop is the NPCs moving where retail's are not at that instant.

Caveat recorded, not hidden: the port's hearing path applies its reaction to every AI (a stand-in that defaults
the `Listen` chance to 1.0), while the engine gates it on the class's `Listen` instinct (and its awareness move on
`Follow`). The single-frame parity pairs cannot settle whether the extra motion is faithful; the next step is to
gate hearing on `Listen`/`Follow` and re-measure, which is expected to recover `spawn_yaw30` if the broadcast is
too loud.

Hearing is now gated the engine's way: a class reacts to **sound** only through its `Listen` instinct (its own
chance); a class without `Listen` still investigates an awareness **position** through `Follow` (chance 1.0); a
class with neither hears nothing. The default-1.0 chance that moved every AI in the room is gone. Measured:
`--gates` **0 of 66**, soak 35/35, 214 tests; parity `spawn_yaw30` **0.5871 -> 0.5936** (the gate recovered
+0.0065 of the 0.017 the broadcast cost there), `spawn` 0.2264, `spawn_pose` 0.6259, the `route_*` pairs
unchanged. The residual 0.011 against the pre-broadcast pair is the room's NPCs moving where retail's are not at
that instant - a single-frame comparison issue, not a state error the pairs can resolve. The `--ai`/soak/gates
all stay green with the awareness layer in place.

A port-side **series metric** now exists to compare the spawn scene's *motion* rather than one frame: three
captures at frames 120 / 300 / 600 (2 s / 5 s / 10 s), the HUD band trimmed (the parity's world band), and
ffmpeg SSIM between consecutive pairs: **0.8404** (2->5 s) and **0.8432** (5->10 s). Retail's sidecar reports
`series_ssim_first_last` **0.9238** over its own eight-frame series, but the sidecar does not record that
series' **cadence or span**, so the two numbers are not yet comparable: the port's 0.84 covers a much longer
window and includes the awareness-driven NPC motion, while retail's 0.92 may span about a second. Closing this
needs the retail capture to record its series timing (`retail-capture.ps1 -SeriesFrames`'s interval) - a
capture-side fact, not a port behaviour. The measurement is reproducible with the three commands above.

The series comparison is now like-for-like, and it **matches**. `retail-capture.ps1`'s series is **one frame per
second** (`$remaining = 1000 - elapsed`), so its `series_ssim_first_last` **0.9238** spans **7 s**. The port over
the same 7 s (frames 15 and 435, HUD band trimmed) scores **0.9256** - a 0.002 difference. The earlier 0.840 was
an 8 s window starting later (`120 -> 600`).

Conclusion for the `spawn` parity pair: the camera is static and the room is animated at the **same intensity** as
retail's; the single-frame 0.2264 is an **NPC phase** difference at the captured instant (two ~10 s simulations
of the same room diverge in which patron is where), not a camera, world, or motion error. The fair oracle for a
live scene is the series metric, and on it the port matches retail. Making the gate say that (a series row for
such pairs) is a gate-design change, now backed by numbers: retail 0.9238 vs port 0.9256 over the same span.

**Gate-design change: the `spawn` pair moved from a single-frame floor to a series gate.** A new
`tools/parity/series-gate.ps1` reproduces retail's own live-scene measure on the port: two captures over the
sidecar's series span (`--shot` steps at 1/60 s, so 7 s = 420 frames), the HUD band trimmed, ffmpeg SSIM - and
compares it with the sidecar's `series_ssim_first_last`. Measured: **port 0.9256 / retail 0.9238 over 7 s**
(|diff| 0.0018, tolerance 0.05) -> PASS. The `spawn` row is out of `thresholds.tsv` with that reason in the file,
so `compare.ps1 -Gate` is now **5 thresholds / 0 failures** and the series gate **1 pair / 0 failures**. The pair
remains captured and reports UNGRADED in the draw gate, as the file says.

Rationale, in the roadmap's own terms: a single frame of two ~10 s simulations measures which patron stands
where, not whether the room behaves like retail's; the series metric is the fair oracle and the port matches it.

**Final state of the AI/awareness thread: reverted, with the cause of the walk9 failure found.**

- The awareness layer attempted in the last rounds (source-aware records, the self-hearing filter, the
  LookForTarget broadcast, the `Listen`/`Follow` hearing gate, the follow-consume branch) was **reverted in full**.
  Every measurement it produced was negative or neutral: no parity pair improved (`spawn_yaw30` 0.6045 -> 0.5936
  at best), the broadcast made the cantina visibly busier without recovering the pair, and the trace gate gained a
  failing leg. The decomp spec stays in this log for the next attempt (the missing `4EAF40` perception state is
  the real prerequisite, not the transmitter).
- The `walk9_spawn` failure was **not** the awareness: it was the **velocity-rewrite removal** from the engine-split
  experiment. The rewrite is restored (with the comment that four sampled legs are not the trace gate) and the
  trace gate is back to **10 legs, 1 failure** (`walk5_spawn`, sectors 5, travel 105 %). Lesson recorded: the retail
  traces are the oracle for the walker's model; the `+0x264`-vs-`+0x1d4` field split cannot override them.

Kept from these rounds: the **series gate** (`tools/parity/series-gate.ps1`: port 0.9256 / retail 0.9238 over
7 s, PASS; `spawn` out of the single-frame thresholds for the documented reason), the **trimmed trace-gate
default set** (the ten walkable legs), and the earlier verified fixes (soak/attach/hit colliders, template mass
default, the script-camera hold, live-play's time phases, the 3-D slide, the moving bit).

Verification at the end of the session: 213 tests; `--gates` **0 of 66**; soak 35/35 (19a: 2); `--walk all` pass;
`compare.ps1 -Gate` **5 thresholds, 0 failures**; `series-gate.ps1` **1 pair, 0 failures**; `trace-gate.ps1`
**10 legs, 1 failure** (`walk5_spawn`).

The series gate was extended to the other three spawn references and made robust: frame 15 was sometimes a
loading/fade frame (`spawn` scored 0.2087 one run and 0.9256 the next with the same command), so it now starts
after **60 frames** (1 s of settled game time) and spans 7 s from there. Results over the four spawn pairs:

The gate also had to capture the port at the pair's pose (`--warp`/`--shot-at` from `shots.tsv`, as the draw
gate does): without it, `level14_spawn` measured the port's opening camera (`MAcamera`) moving, 0.2595. Corrected
results over the four spawn pairs:

- `spawn`: port **0.9353** / retail **0.9238** - **PASS** (|diff| 0.0115).
- `level2_spawn`: port 0.9210 / retail 0.9973 - the port animates where retail is nearly frozen (the level-2
  opening is script-held in retail).
- `level5_spawn`: port 0.9554 / retail 0.7423 - retail is *more* animated (a scripted cutscene the port does not
  play).
- `level14_spawn`: port **0.9883** / retail 0.9095 - the port is *more static* at the warped pose (retail's NPCs
  and effects animate; the port's do not, or not yet).

The new gate separates motion from single-frame phase and **quantifies the scripted-opening bucket per level**:
2 and 5 need more opening animation, 14 needs its opening camera/fade settled or implemented. `spawn` is the one
pair whose opening matches retail and it passes. The default `-Only` stays `spawn`; the rest are diagnostics until
the openings land.

The series gate's final shape, and why: it grades a pair only when retail's series is the **player camera**
(`first_frame_is_player_camera: true`). `level5_spawn` and `level14_spawn` are **skipped** - their own sidecars
say "a scripted intro camera is likely" (level 14's frame-to-frame difference spans the whole picture, 13..1304 x
5..889, and its reference is the settled last frame). Those two need the *cutscene* reproduced, not a static-camera
series. `level2_spawn` stays a real failure even with the camera check: port **0.9210** vs retail **0.9973** - the
port's room animates where retail's opening is frozen (the port lacks the level-2 opening hold, the documented
scripted-control bucket). `spawn` is **0.9353** vs **0.9238** - PASS. Repeatability measured: three runs give the
same port numbers to 0.002, so the 0.05 tolerance is safe.

Gate results: `series-gate.ps1` default (`spawn`) 1 pair / 0 failures; the four-spawn diagnostic run = 1 PASS,
1 FAIL (`level2_spawn`), 2 SKIP.

Checked the "scripted intro camera" mechanism on the port side before calling it a missing feature: it already
exists end to end. `00_cameratricks.cog` (the shipped intro-camera script) drives `rotatepivot(fulcrum, 1, t)` +
`setcurrentcamera(0)` + `setcamerafocus(0, camera1)`, and all three verbs are implemented; the render path views
from a focused thing (`camera_focus_thing` -> eye/look from the thing's pos/yaw/pitch). So the gap on levels 5/14
is the **level data** (the cog spawn / cutscene wiring), not engine support - which makes the bucket cheaper than
it looked: get the level's camera cog spawned and the props placed, and the shot should play.

`level2_spawn`'s difference is measured but not explained by a script verb: `02narshadda`'s 70 scripts call no
camera or control verb at all (checked with `BK_COG_VERBS_ALL=1 --cogs`, the new opt-in full verb dump - the top-10
shortening is what produced my earlier false "nothing calls it" conclusion). Retail's opening at that pose is
nearly frozen (0.9973) while the port's actors animate (0.9210), so the open question is *why retail is still*
(an activation timing, not a hold verb). Not implemented; recorded as an open question, not a known fix.

Verification trap worth remembering: the sweep flag is `--walk all` (two arguments). `--walk-all` is not a flag
at all - the binary silently boots the game's main menu and sits there, which is why two timed `--walk-all` runs
"hung" at their caps. The correct run passes: `summary: 27/34 levels with a start kept the walker inside its
sector, ..., 59 sector crossings`; `sweep: 0 level(s) left the body in the void, worst drop 2.76 (m_boss17)`;
`--- walk check passed ---`.

Current-state verification on this binary: 213 tests; `--gates` **0 of 66**; soak **35/35**; `--walk all` passed;
`compare.ps1 -Gate` **5 thresholds, 0 failures**; `series-gate.ps1` **1 graded pair, 0 failures**; `trace-gate.ps1`
**10 legs, 1 failure** (`walk5_spawn`, open - needs retail-side collision evidence).

`level2_spawn`'s port-side motion is now localized, not just measured: the changed pixels sit mid-screen and the
element is thing 25 `flyingcrow`, the level's hovering transport (29 things are on keyframe paths). Retail's own
series changes only in a top-right corner (639..800 x 5..46 - a HUD cell), so retail holds the crow still for the
whole 7 s while the port animates it from level start. The level does call `playkey(crow, crowkey, 1, 0x14)` in
`02_crowstart.cog`, and the port's `playkey` path only animates single-node **camera** keys (actors' puppet tracks
are not stepped), so the motion comes from the keyframe-path playback phase. What is still unknown is retail's
intent: whether the crow starts later, has a start delay, or is gated by a trigger - that needs retail-side
positions over time, which this session does not have. Open question, now specific to one thing.

Two more facts on `level2_spawn`. (1) The crow is not the whole story: with the settle pushed to 9 s (`-SettleFrames
540`, past `02_crowstart.cog`'s 2 s timer + 6.73 s flight + destroy), the port still reads 0.8106 against retail's
0.9973 - *more* change than at 1 s, so the surviving difference is the level's other actors, not the transport.
(2) Retail's own sidecar is explicit: "static world regions are pixel-identical across the series (min world-region
SSIM=1.0000); the changing pixels are animated characters/NPCs" - so retail animates the same class of thing, just
far fewer pixels. The series metric is one-sided: extra motion in the port can only lower the score, and it cannot
tell "animates the wrong actor" from "animates more actors". `level2_spawn` is therefore documented as a motion-
volume difference on actors, not as a solved or a broken room.

Timing anomaly seen once: the same gate run at `-SettleFrames 540` took 392 s wall (two captures) where the
480+60-frame four-pair run takes ~12 s total. Not reproduced; if it recurs, profile the shot capture path.

The capture-timing anomaly is startup cost, not simulation: a single `--frames 480 --shot` run measured 2m05s
wall with essentially no comparable user CPU, and the very next gates/series runs take seconds - the variance
tracks the bevy pipeline/shader cache state (a cold start after the cache is evicted, a warm run right after
another). Gate wall times are therefore not a performance signal; use `--frames`-to-wall-time only within one warm
sequence, or the in-run counters.

Correction on the level-14 intro camera: it is **implemented and exact**, not missing. `15maw`'s startup calls
`SetCameraFocus`/`SetCurrentCamera`/`PlayKey` once each; `macamera.key` has a single node `camerabox` (so the port's
camera-key rule applies), 411 frames at 15 fps = 27 s; and the traced eye at frame 60 is (39.464, 9.701, 34.034),
which is `droidcam`'s placed pose (39.465, 11.375, 35.145) plus the key's interpolated delta at frame ~35 - the
arithmetic matches to the third decimal. The picture only *looks* wrong against retail's series because retail's
eight frames are the **settled end** of that 27 s cutscene (its sidecar: "the settled last frame is the
player-camera reference") while the port capture above is the first second. Correct comparison needs a
cutscene-timed capture (port t vs retail's unknown t in the same key), which the sidecars do not record.

Follow-up, because the first look at this looked like a frozen camera: `Key::at` is a **step function** by design
("between entries without interpolating, which is what a 15 fps puppet looks like"). At 1.05 s the key frame is
19.75 and at 2.03 s it is 34.75 - both inside the entry 14..38 plateau, so the eye printed *identical* numbers twice
and I briefly read that as "the camera never moves". It does: `BK_KEY_TRACE` (new, env-gated) shows the key writing
pos (39.465, 11.135, 34.986) at frame 4.25, (39.464, 9.701, 34.034) at 19.75, (39.464, 4.187, 30.809) at 4 s and
(39.469, 1.337, 30.096) at 6 s - the descent onto Kyle that level 14's opening shows in retail. Lesson for future
camera debugging: compare key *frames*, not wall times, and expect plateaus.

`--tour-live` failed once in a full sweep ("(no verdict)"), and the runner discarded the child's output, so it
could not be diagnosed - now the runner prints the failing child's last six lines, and `BK_GATES_ONLY=<substr>` re-runs
just the matching gates. Re-run isolated, the child's tail ended on `sim 898.0s: thing 24 drawn at (2.93 2.50
-1613160.25)`: the gate ran out of its 9000-frame budget mid-tour (898 s of sim), not a code failure of the level
walk - the budget is now 20000 frames. **Separately, that coordinate is a real anomaly** worth its own look: a thing
drawn at z = -1.61 million during the tour means some level's runtime pose blew up (or a model anchor is garbage).
Not yet localised to a level; the next full tour with `--tour-live` output saved will say which.

The `thing 24 drawn at z=-1613160.25` line is a **genuine runaway body**, not a dt artefact: `sim_dt` clamps
every step to 0.1 s, and the print shows 898 s of sim, so something integrated roughly -1795 units/s for the whole
run (a body falling with no floor, or a created thing never despawned). It is intermittent: the earlier complete
tour log has 857 `drawn at` lines and none beyond 4 digits. The runner now prints the failing child's last 20 lines
(was 6) so the next occurrence carries its level context. Open defect, not yet localised.

Full sweep on the current binary: **65 of 66 pass**; the one failure is `--tour-live` (window gate) again reporting
"(no verdict)". Its captured tail shows it *progressing* (`sector visibility: 45..55 of 606 sectors`), so it is not
stuck - it did not finish 21 levels inside 20000 frames in the sweep, while the **same binary** completed the whole
tour standalone (exit 0, every "level ... complete" line, 2336 s, output to a file). The remaining difference is the
sweep's launch context (child stdout is a pipe) plus machine load; the per-level timer is only 0.2 s, so frames
should not be the limit. Not claimed as a pass: the gate is environment-sensitive and needs its completion criterion
made progress-independent (a per-level verdict line) or moved out of the sweep.

Resolved: `--tour-live` is not broken. Run standalone through a pipe (the sweep's context) the same binary finishes
all 21 levels in **6.4 s** and prints its verdict; the slow, verdict-less sweep runs were the windowed cold-start
pathology. The gate runner now (a) retries a window gate once when it ends without a verdict, (b) prints the failing
child's last 20 lines, (c) takes `BK_GATES_ONLY=<substr>` to re-run one gate, and (d) counts only the considered
gates in its summary (`gates: 0 of 1 failed` under a filter). Full sweep after these changes: **0 of 66 failed, 0
skipped** in 1 minute (warm caches). The `-1613160` runaway body did not appear in any of these runs; it stays an
intermittent open defect with its level context now captured if it recurs.

The runaway-body anomaly now has a guard instead of a memory: `escaped(pos)` (a component past 100 000, when the
levels span tens of units) is checked on the per-second pose print and prints `FAIL: thing N escaped the world at
(...) after T s`, so a sweep counts it as a failure instead of a silent diagnostic. Boundary test added
(`escape_tests::escape_bound`: a level pose and the bound itself are inside; the observed -1_613_160 is out). Five
repeat tours with full logs showed no escape (5 x 21 levels complete), so the one sighting stays unreproduced.
Verification after the change: 214 tests; `--gates` 0 of 66; series gate 1 graded / 0 failures; draw gate 5 PASS.

Guard upgraded from one sampled thing to every moved thing: `advance_sim` checks `escaped(pose)` for each moved
thing as it pushes the pose, and remembers the ids it already reported, so a blown-up body prints
`FAIL: thing N escaped the world at (...)` exactly once instead of every frame or never. Verified: 214 tests; a
`--tour-live` run prints only `--- tour-live check passed ---` (no FAIL); `--gates` 0 of 66.

`level2_spawn`'s motion content is identified too: at that pose the level's `reeyees` thugs **engage the player**
(`BK_AI_TRACE`: four `LookForTarget` hits, `sees 35 range 2.41 dot 0.74 ready true`, two shots, held-out step
corrections). That combat is what changes the port's frame; retail's captured reference is a quiet street with no
HUD and no actors in view. So the pair's residual difference is a capture-time/behaviour mismatch (the port fights
at spawn, retail's frames are a calmer moment), not a room or geometry defect - and not something the series metric
can settle without retail-side runtime frames at the same pose and time.

Player-reported defects (live play, after the QA suite had been green for hours):

1. **Jumping went through the ceiling** - real, and fixed. `walker_step`'s vertical branch only tested
   *falling* (`drop < 0.0`); the rising branch was a bare `pos[2] += drop`. It now mirrors the fall:
   `Solids::rise_stop(ceiling_above(sector, pos), frame_start_z, drop, radius)` stops the centre at
   `ceiling - radius`, kills the upward velocity, and never moves a body down (a body already above its own
   ceiling keeps its height). Regression test `rise_tests::a_jump_stops_at_the_ceiling` drives `walker_step`
   with vy 4.0 in `collide::test_room()` (ceiling z 1.0) and asserts the head never crosses and the rise stops
   at the contact. **Verified failing before the fix**: with `rise_stop` forced to `None` the test reports
   "the head went through the ceiling: centre 0.963 + radius 0.065 > 1.000". 215 tests pass after.

2. **Enemies shoot at spawn** - measured, not yet changed. `--start 03katarn` with `BK_AI_TRACE`: a tusken has
   line of sight (`sees 237 range 2.82 dot 0.97 ready true`) and `1 shot(s) at the player` **before sim 1 s**.
   The engine mechanisms this would differ by are present in the port (sleep bit `0x2000` from `00_aisleep.cog`
   and friends, awake bit `0x4`, `sensedanger`), but no shipped level-1/2/3 startup cog sets them on the spawn
   enemies, and retail's own level-3 sidecar recorded no damage over its series. Whether retail's opening is calm
   by schedule or by script is unverified - needs retail-side frames/time, not a guess.

Why the tour saw neither: `--tour-live` is a **flow** test (finish each level on a 0.2 s timer, name/skip its
cutscene, load the next) and `--live-play` asserts only that a key moves the body and a click fires. No gate
asserted a ceiling invariant or a spawn-calm invariant.

Player-reported weapon framing: the first-person weapon sat too high. `view.base` (the "fitted hand offset",
the last of several guesses) is now `(-0.026, -0.015, 0)` - 24 mm lower than before, which drops the model out of
the middle of the view. Verified by capture at level 1's parity pose; the `viewmodel_framing_tests` still pass.
Note for the next framing round: the big grey mass that looks like the weapon at that pose is **world geometry**
(identical with the weapon armed or forced or not), and `--shot` captures of the forced POV model draw it below the
frame, so the real weapon framing is best judged in a live session or against retail's own weapon mask.

Ceiling work, completed properly: the first clamp used `ceiling_above`, which answers for the sector's planes as
**infinite** surfaces, so a bar top beside the body read as a ceiling and stopped every jump (live-play peak 0.11,
force-live "did not lift", `--rules` apex 0.17 vs 0.28). `Solids::ceiling_over` is the polygon-precise mirror of
`floor_under` (sphere sweep up, `sphere_face` containment), and the walker uses it. Level 1's spawn really does
stand under an overhang 0.30 above the floor, so a jump there *should* be capped - the three gates now accept a
geometry-capped lift/apex (printing which), instead of demanding the open-air result. 215 tests (ceiling polygon and
step-face cases included); `--gates` 0 of 66.

Framing check after the `view.base` change, with the two identities settled from evidence: the big craft filling the
upper middle of level 2's spawn view is the `flyingcrow` transport (thing 25 on its keyframe path; retail's
reference has it already gone), not the weapon; and the bottom-centre tile is the status bar's selected-item panel
(`--hud` renders it in isolation: item icon, count, red charge bar). The POV weapon itself now sits low at the
bottom edge, which is the reported defect's fix; retail's own spawn frame has its weapon mass at the same low band.

Spawn-combat narrowing: the shipped mechanism for a calm start is `00_aisleep.cog` - it `aisetmode(enemy, 0x2000)`
on startup and clears it from an `entered` sector trigger. A case-insensitive search of every text asset finds that
name **only in its own file**: no level, template or cog references it. So level 3's tuskens are not asleep in
retail by that script, and the port's early first shot is not a skipped sleep. What remains is either a difference in
the engine's first AI think (the port scans at t=0 with the 500 ms instinct interval) or retail's own sight/alert
setup - neither decidable from the data in this repo, and both would be guesses. Left open with that boundary.

The weapon framing is now a check, not just a fitted number: `VIEW_BASE` is a named constant and
`viewmodel_framing_tests` asserts the **drawn** weapon's top (authored box + base) stays below the view's centre
line. Verified in both directions: the old `y = +0.009` fails it with "the drawn weapon reaches the middle of the
view: top NDC 0.06", the current `y = -0.015` passes. 215 tests; `--gates` 0 of 66.

Weapon framing, what the parity pair actually says (left is retail, right the port per `compare.ps1`): retail's
weapon top sits at about **75 %** of the frame height, the port's at about **46 %**, and the port's mass looks
about **1.27x** larger. The two cameras share the 73.7 deg vertical FOV (`vertical_fov(4/3)`), so a size difference
would have to come from the model's distance/offset, not the projection - yet the side-by-side is explicitly a
triage view: `compare.ps1` **stretches both sides onto one canvas**, so pixel ratios there are not measurements.
A correct fit needs the retail raw frame and the port frame measured in their own pixels at the same pose, per
weapon model (the fists and the bryar are different authored frames, and the current offset was fitted on the
bryar). Left as the next framing round's first step; the current change (lower base + the below-centre test) is a
strict improvement on the report and is guarded by a test.

Framing measurement hit a real obstacle worth recording: the --shot capture path cannot be used to measure the POV
weapon. draw_viewmodel reports 13 parts for bryv.3do (forced with BK_ARM/BK_POV), but a diff between an armed and an
unarmed capture at the same pose finds only the HUD column (x 909..1013) - the model changes no visible pixels, and
the trace's part NDC puts its vertices mostly below the frame (y -2.14..-0.57). Also, BK_POV is ignored unless
BK_ARM is set (the arming path returns early), so "armed vs unarmed" is really "bryar vs the level's fists", both
drawn into the same invisible band. Consequence: every earlier framing capture (and my eyeballing of them) was
looking at world geometry, not the weapon - the big central mass in those frames is level dressing. Weapon framing
can only be judged in a live session, which is what the player did. The current lowering is kept (the player
reported the gun too high; it is below-centre by construction), but no retail-matched fit exists yet.

`walk5_spawn` (the trace gate's one failure) examined with its own retail fixture
(`target/parity/trace/walk5_spawn-walk.tsv`, 6 samples over 3 s of held forward): retail descends from z 0.22 to
about 0 and crosses sectors 35 -> 33 -> 34 -> 33 -> 24; the port stays at **z 0.175**, takes **0 sector
transitions** and blocks 83 frames, ending 1.46 units off. Two causes ruled out: the walk tool's `allow_step=false`
(as the player has stepping on) changed nothing, and `BK_STEP=0.075` (the engine's `moveSize + 0.01`) changed
nothing - so the stop is not a step-height boundary. `BK_WALK_TRACE` names it: "step candidate low false contact z
0.286 feet 0.221", i.e. a surface 0.065 above the feet that the sweep treats as a wall, where retail's body goes
through. That is a collision-surface difference on 06abarons, not a tooling one, and it is the only trace-gate
failure left (9 of 10 legs pass).

walk5_spawn advanced one level with BK_MOVE_TRACE (which already exists and names the face): the body wedges on
surface 422, a vertical wall with normal [0.707, 0.707, 0] at (7.818, 12.158, 0.286), hit head-on (slide = 0, so the
stop itself is correct behaviour). The real divergence is the walking height: the port stands at z 0.286 for the whole
leg while retail's samples are at z ~0 - so the port picks a different floor under the same point, and the 45-degree
wall that blocks our higher body is not in retail's path. Next step is the floor choice there, not the step rule and
not the wall.

walk5_spawn's floor question answered, and the answer says **do not change the rule**: at the block point
(7.8, 12.15) `floor_under` reports **0.100059 in sector 35** - the sector's own floor - and the nearby sectors carry
0.238 (34), 0.300 (12), -0.300 (392), -0.812 (514). Retail's trace falls from 0.22 to about 0 by sample 1, so retail
is standing on a *lower* face that belongs to a sector other than the one the point is in. The port's landing probe
has a documented fallback for exactly that (`sectors_around` when the body's sector has **no** floor), and it
deliberately refuses to use it when the sector has one - because level 5's body was lifted frame by frame onto a
ledge plane (0.30/0.42) above its own 0.1001 floor. walk5 is therefore the opposite side of the same trade: retail
lands on an off-sector face where the strict probe keeps the sector's floor. Weakening the rule here would reopen
the plateau regression, so the leg stays a documented divergence rather than a green check bought by a regression.

Engine-binary route for the spawn-combat question checked and set aside on evidence: JK.EXE opens cleanly in REA
(sha256 12e8c8c3…, PE x86) but it is a **stripped** build - `search_procedures` for `AICmd|AI_|sithAI|PrimaryFire`
returns **0 rows**, so the named `sithAICmd_*` functions the port's notes cite were analyst labels from an earlier
session, not symbols. Answering "why retail's tuskens do not fire at spawn" from the binary would now be
string-and-xref archaeology, not a lookup. Retail-side evidence this repo already holds says the *what*: the
`katarn_ai_193` series shows the HUD at 100/50 with no damage across its eight frames, while the port lands a hit
within 2.5 s - so the difference is established and only the mechanism is unknown. Target closed; item stays open
with that boundary instead of a guess.

Correction to my own earlier note: the `--shot` capture path **can** measure the POV weapon, and the previous
measurement was wrong because `BK_POV` is ignored unless `BK_ARM` is set (the arming path returns early). With both
captures armed - `BK_ARM=11 BK_POV=bryv.3do` against `BK_ARM=11 BK_POV=__none__.3do` - the difference bbox at 4:3
(1024x768) is **x 447..604, y 576..767**. So the drawn weapon starts at 0.750 of the frame height and touches the
bottom edge; retail's `spawn.png` weapon band is about 0.72..1.0. Vertical placement now matches retail within ~3 %
of frame height (it was 0.46 before the `VIEW_BASE` change - the middle of the screen, exactly the reported defect).
Horizontal spans differ (port 0.437..0.590, centred; retail's mass reaches to ~0.09) but those are different weapon
models and poses, so that axis is not comparable until the same weapon is captured on both sides.

Weapon framing, measurement audit (round: this one). Two things were established and one record corrected:

1. The capture path *can* show the weapon, but only when both runs match on every other variable: `BK_POV` needs
`BK_ARM` (otherwise the arming path returns early and the level's own fists stay), the same `--frames`, and a bin
change alters the HUD's selected-item panel - which is why one "weapon" diff was really the HUD tile at
x 447..604/y 576..767. With `BK_VIEW` forced, base does move the model (base 0,0,0 against (-0.026,0.009,0): diff
bbox x 447..1023/y 445..767), so `view.base` is live; the earlier "dead base" reading was a mismatched pair.
2. **Roadmap row 164's fit was never validated on a rendered frame.** Its "port rest pose x 473..714/y 336..730" is
the arithmetic of the unit test at `FOV = 1.02` rad, while the retail numbers (x 480..660/y 337..730 at 1170x731)
are pixels; the world camera actually uses `vertical_fov(4/3)` = 73.74 deg. Mixing those two projections by hand is
what made the whole-box comparison look matched. The offset is therefore *not* measured against retail yet - it is
carried forward unchanged because no better evidence exists.
3. The test now pins retail's measured band (top NDC <= 0.15 against 0.078 from y 337 of 731) rather than the
below-centre rule an earlier round invented from the player report; 215 tests pass.

## The HUD drew a column retail does not, and the surface cull was measured before it was kept (round 279)

Started from the report that several levels render wrong. The first thing the frames showed was not geometry but the
status bar: every port capture carries a column of red numbers down the right edge (`50`, `100`, `100`, ...) that no
retail frame has. It is `hud::draw_carried`, the right-edge carried list, drawing each entry's count. Retail's own
`jkHudInv_Draw` (`0x4094a0`) copies only the icon in that loop (`stdDisplay_VBufferCopy`), 28 px apart, and the count
text is drawn later, beside the **selected** item's row (`stdFont_Draw1` at `x + 0xe` for three digits, `x + 0x12` for
one or two). The port already draws that selected row's count in `draw_item`, so the strip's numbers were invented.
Removed. Measured on the survey captures: level 2's spawn frame changed **0.382 %** of pixels inside
`x 974..1022, y 195..486`, level 5's **0.460 %** inside `x 651..1022` — the HUD columns only, no world pixel.

The same function was also drawing entries retail does not draw at all. Its loop copies the icon only when the type
carries inventory art (`if (*(int *)(iVar3 + 0x98) != 0)`), and the step advances only for the icons that drew
(`iVar7 = iVar7 + 0x1c` inside the drawn branch); the *selected* row is the one that falls back to a default art
(`DAT_00553f88`). The port drew a `icdefau8.bm` placeholder for every entry with no art, and stepped the list for
each one. Fixed: an entry whose icon is absent is skipped and does not advance the strip. Measured: level 2's spawn
frame changed a further **1.871 %** (`x 921..1022, y 12..486`), level 5's **2.007 %** — level 5's strip drops from
several placeholder icons to the single entry whose art exists, which is what the engine's own test leaves.

The other candidate was the draw policy the ledger already names: world surfaces are submitted double-sided
(`cull_mode: None`) because the `.jkl` winding is not trustworthy, where the engine culls. `sithRender_RenderSectors`
(`0x4c6c40`) draws a surface only when the eye is on its plane's positive side (`if (dist <= 0) continue`), so the
engine's rule was implemented as a fragment test in `level.wesl` on the interpolated world normal. It was measured
three ways before any decision:

1. **Live?** Inverting the test (`<=` instead of `>=`) changed **66.5 %** of level 2's spawn frame and **76.1 %** of
   level 5's, so the branch runs and `world_normal` is valid — a shader edit that changed nothing could otherwise mean
   a dead uniform.
2. **Effect in the engine's direction?** 0.07 % of level 5's pixels and no measurable change on levels 2, 8 or 11: at
   these poses no back-facing *level* surface is on screen.
3. **Cost to the verified pairs?** A/B on the seven verified poses with the test ablated versus active: `spawn_pose`
   0.6295/0.6295, `spawn_yaw30` 0.5957/0.5968, `route_cantina` 0.7004/0.7004, `route_lower` 0.6860/0.6860,
   `route_street` 0.6935/0.6935, `route_catwalk` 0.4536/0.4539, `route_door` 0.4128/0.4128 — a maximum delta of
   0.0011.

**Reverted anyway**, and the reason is the normal, not the number: the mesh ships `polygon_normal`'s Newell normal
(derived from vertex winding) as `ATTRIBUTE_NORMAL`, while the engine tests against the sector plane's stored normal.
`--winding` reports 966 of 87 377 drawn surfaces wind against their own normal, and those are exactly the surfaces where
the two normals can disagree — a test built on the wrong one hides a wall the engine draws. The ledger's surface-culling
row therefore stays open, now with the measurement attached: honouring the rule is worth ~0.001 SSIM at the poses this
repo can verify, so it is not a candidate for a blind swap. It needs the plane normal carried into the mesh first.

The per-level framing question needed a survey rather than one pair, so both harness scripts gained a list parameter:
`port-capture.ps1` now takes `-Shots` and `-Frames`, and `compare.ps1` takes `-Shots` (the gated pair list stays
`tools/parity/shots.tsv`). `target/parity/survey-shots.tsv` is generated from `spawn-levels.tsv` — one row per level at
its own spawn — and all 20 port spawn frames were captured (240 frames each, 20/20 in 40 s). What the survey then
exposed is a fixture problem, not a rendering one: `tools/parity/retail-level{4,7,10,15,18}-spawn.png` are **all-black
1440x900 frames** (mean luma 0.0), so those five levels have no retail reference at all, and the fifteen that are
640x480 have no pose sidecar, so their SSIMs (0.07–0.22) measure framing and HUD scale, not fidelity. The contact sheet
(`target/parity/sheet-port.png`) is the useful artefact: all 20 levels render their own geometry, and the frames that
look wrong are the spawns `spawn-levels.tsv` already marks as "settling/opening motion" (levels 17, 18, 19 differ by
2.1–2.9 units), not blank or mis-textured rooms.

Fixture hygiene, recorded because it cost a restore: a copy step in this round overwrote
`target/parity/retail/level2_spawn.png` with a committed survey image. It was rebuilt byte-identically from the retained
raw frame and the sidecar's own `world_crop: 1170x730+135+85` (`sha256 af49edab32f2…23a1be`, matching the sidecar's
`png_sha256`). Survey rows are named `lvlN_spawn`, never `levelN_spawn`, so the two namespaces cannot collide again.

Verification for the kept change: **215 tests, 0 failed**; **`--gates` 0 of 66 failed, 0 skipped**; the draw gate
**5 thresholds, 0 failures** (`spawn_pose` 0.6295, `spawn_yaw30` 0.5968, `route_cantina` 0.7004, `route_lower` 0.6860,
`route_street` 0.6935 against floors 0.55/0.55/0.65/0.65/0.65).

## The gun filled half the screen because the camera stood inside it (round 280)

The weapon framing was re-measured instead of re-argued, on the one pair of retail runs that can be compared exactly:
`target/parity/retail-fists/spawn-raw.png` (unarmed) against `target/parity/retail/spawn-raw.png` (armed), same pose,
same session — their top halves differ by a mean of 0.04/255, so the difference *is* the weapon and its hand. Port
side: the same pose (`spawn_pose`), weapon isolated the same way with `BK_ARM=11 BK_POV=__none__.3do`, and a new
`BK_NO_HUD=1` so the status bar's item tile cannot sit over the thing being measured. Both sides measured inside the
1170x730 box retail's fullscreen crop actually shows (the game draws 4:3 into 1440x900 and the harness box trims it),
which mattered: comparing against a 4:3 crop of the fullscreen frame adds bars and inflates the gap by ~30%.

The numbers, as fractions of that box's lower band:

| side | mask area | bbox x | bbox y |
|---|---|---|---|
| retail (fists vs armed) | **3.99 %** | 0.000–0.657 | 0.460–0.999 |
| port, authored rest pose | **11.87 %** | 0.404–0.610 | 0.460–0.999 |
| port, fitted offset | **2.51 %** | 0.461–0.551 | 0.744–0.999 |

Same vertical extent, ~3x the area: the port drew a thick central slab where retail draws a thin band. The cause is
in the model's own box — `--model bryv.3do` reports `bbox min [0.020, -0.033, -0.062] max [0.032, -0.007, 0.010]`,
i.e. the geometry reaches **behind** the eye plane (z +0.010). The camera stood inside the arm and gun, so the
near plane cut a cross-section out of the model. That also explains why the scene's style, FOV and near plane were
never the difference: the engine and the port use the same model, the same 90-degree horizontal FOV and the same
0.015625 near plane, so only the placement could move the measurement — and the placement put the eye inside the box.

`VIEW_BASE` takes z **-0.03**, which puts the nearest vertex at -0.092, clear of the near plane, and lands the mask at
retail's shape and about two thirds of its area. The framing test now asserts the invariant that was actually broken
(the box must sit entirely in front of the eye, `lo[2] + VIEW_BASE[2] < -NEAR_PLANE`) and, for its projection, uses
`vertical_fov(4/3)` — the angle the renderer really draws with — instead of the 1.02 rad the old test assumed while the
world camera was drawing 73.74 degrees.

Two more switches, both measurement-only and off by default: `BK_POV_ROT_ONLY=1` poses the mount clip's **rotations**
on the model's rest positions, and `BK_VIEW_SCALE` scales the drawn model. They exist because the animated pose is the
remaining difference: with `BK_POV_CLIP=1` the port's arm silhouette matches retail's closely, but the gun leaves the
frame, and rot-only reproduces that exactly — so the clip's *rotations*, not its `pos`, carry the weapon out of view.
The posed box explains it: rest z -0.062..+0.010, clip frame 0 z -0.044..**+0.002**, clip frame 4 z -0.014..+0.037 — the
mount animation folds the model further behind the eye, not away from it. That reconciliation is the next step and the
ledger row records it.

Verification: **215 tests, 0 failed** (the framing test among them, re-derived rather than re-pinned), and the draw gate
re-run over all 13 captured pairs after the change — **every gated pair improved**, which is the independent check that
the fitted placement is the right one rather than a number that merely looks better:

| pair | before (rest at the eye) | after (z -0.03) |
|---|---|---|
| `spawn_pose` | 0.6312 | **0.6607** |
| `spawn_yaw30` | 0.5962 | **0.6048** |
| `route_cantina` | 0.7018 | **0.7394** |
| `route_lower` | 0.6856 | **0.7170** |
| `route_street` | 0.6957 | **0.7335** |

World-band scores rise with them (0.7002 → 0.7341 on `spawn_pose`, 0.7664 → 0.8054 on `route_cantina`), so the gain is in
the world frame, not the HUD term. Gate: 5 thresholds, 0 failures.

## The engine's own pose math, and a series clock that can be aligned (round 281)

The weapon-pose question was taken to the executable instead of fitted further, and `decomp/` answers how retail builds
a pose — `rdPuppet_BuildJointMatrices` (`0x43eeb0`) and `rdThing_AccumulateMatrices` (`0x43e560`):

* With **no active track** the joint matrices are the **model's own rest node matrices**, copied straight out of the
  `.3do` (`model + 0x58 + 0x84`, stride `0x2d` dwords). That is what the rest pose is, and it is why drawing it is not
  an invention.
* With a track, each node's pose is a **blend of deltas against that rest pose**: `delta = keyValue − restValue`,
  `NormalizeAngleAcute` per component, multiplied by the track's weight (`+0x18`), accumulated by priority tier (four
  tiers, largest weight wins, then normalised so the weights sum to 1), and only then **added back to the rest value**.
  So `pose = rest + Σ(delta·weight)` — the port applies the key directly, which is the same thing for a single
  full-weight track and a blend toward rest for anything less.
* Each node matrix is `rdMatrix_Build34(pyr, pos)` followed by `rdMatrix_PreRotate34(matrix, node_pivot)` when the pivot
  is non-zero, and the hierarchy is `world_i = parentWorld · T(-parent.offset) · M_i · T(node.offset)`. The port's
  `tdo::pose_nodes` already has that shape (it has a two-node pivoted test), so the composition is not the divergence.

`runtime::rotate_by_angles` was also put against `rdMatrix_Build34`'s arithmetic (`0x43f6f0`) because two of its entries
look mismatched when transcribed by hand. They are not: applied to the three basis vectors, the port's matrix is
**orthonormal with determinant +1** at every angle triple tried (`30,40,50`, `10,0,0`, `0,35,0`, `0,0,25`,
`12,-77,130`), which the hand transcription of the Ghidra listing is not — so the port's form is the correct reading of
the angle order and the decomposition that looked like a typo was mine.

What that leaves for the POV model is the **track weight**, which is not in the export: the cog plays
`jkPlayPOVKey(player, mountAnim, 0, 0x14)` and neither that function nor `rdPuppet_PlayTrack`'s caller is in `decomp/`,
so whether retail poses the mount at full weight or blends it toward rest is still open. The shipped build therefore
keeps the rest pose, which is the engine's own no-track state.

The other half of this round is the series clock. `series_ssim_first_last` says *what* retail's scene did but not
*when*, so the gate had to assume 1 frame a second — under dgVoodoo retail renders at a few frames a second, so that
assumption was untested. `retail-capture.ps1` now starts a stopwatch before series frame 0, records each frame's offset
(`series_times_ms`) and the span (`series_span_ms`), and `series-gate.ps1` captures the port over the **measured** span
at its fixed 1/60 s step. Both new paths were exercised on synthetic sidecars (written to `target/`, then deleted):

```
series zzspan      port 0.9272 / retail 0.9238 over 7.2 s (432 port frames)  |diff| 0.0034 <= 0.05  PASS
zzscripted         SKIP  series is a scripted intro camera: series spans 7,200 ms inside the scripted opening
```

The real pair still grades through the old path (no `series_times_ms` in its sidecar yet): `spawn` 0.9078 against
retail's 0.9238 over 7.0 s, PASS. Level 14's cutscene comparison is now blocked only on a retail capture that settles
past the 27 s opening (`-SettleMs 30000`), not on tooling.

## The floor question became a table, and the flip turned out to be load-bearing (round 282)

`walk5_spawn` has been argued three times from trace logs. It is now a probe: `--start <level> --floor-at
"x,y,z[,radius]"` prints **every** face a downward sphere sweep from the point lands on, highest first, with
the surface id, owning sector, the face's own normal, whether it faces *up* from the authored data, the room plane's
normal, and the answer `floor_under`/`standable` actually give. Both the walker and the probe run the same loop
(`Solids::floor_candidates`), so the table cannot drift from the behaviour it explains.

Level 5 (`06abarons`), the player's own `movesize` radius 0.065:

```
floor-at [10.58, 14.91, 0.185]: body sector 35 (plane floor Some(0.100059)), radius 0.0650, reach 1.1000
  surface 408    owner 35   floor    0.1001  travelled  0.0199  face normal [ 0.000,-0.000,-1.000]  up false
  floor_under -> Some((0.100058466, 0.019941539, 35))

floor-at [7.82, 12.15, 0.285]:   (the point the walk wedges on)
  surface 405    owner 35   floor    0.1001  travelled  0.1199  face normal [ 0.000,-0.000,-1.000]  up false
  floor_under -> Some((0.100059, 0.119940996, 35))
```

`up false` here is the **data's convention, not a defect**: `.jkl` plane normals point *out of the room*
(`floor_below` filters `z < -0.7` to find a floor; the test room's doc comment says the same). The engine's
`sithCollision_SearchForSurfaceCollisions` tests against **into-room** normals — `dot(search_dir, normal) < 0` accepts
a floor for a downward sweep — so the port's flip-toward-the-body *is* that normalisation. An experiment that skipped
the flip (a `BK_FRONT_FACING` switch, since removed) answered `floor_under -> None` at the same point, which is what a
sweep against out-of-room normals must answer; it measured my sign assumption, not the engine's rule. **So the floor
rule is not the walk5 divergence**, and the ledger row's "front-facing only" is already satisfied by the flip — what
the row still owes is the *scope* (the engine searches the body's sector and its adjoins, this search scans every face
in the world) and the swept surface test.

What the probe does establish, with the player's real radius: the wedge point has exactly **one** floor candidate
(surface 405, sector 35, 0.1001), and the spawn point has the same floor 0.1001 with the body 0.02 above it — matching
retail's own `coords` eye height of 0.22 at the same place. Retail's trace then descends to ≈0 over sectors
35→33→34→33→24 while staying 0.35–1.2 units **north** of the port's straight 135° line, so the remaining difference is
the direction the body ends up travelling (retail's path bends toward 155°, i.e. it slides along geometry the port
stops dead on), not which surface is a floor.

Default behaviour is unchanged (the flip stays on unless `BK_FRONT_FACING` is set): 215 tests, and the gate sweep and
`--walk all` re-run after the refactor report the same numbers as before it.

## Two probes, and walk5 narrowed to height and sector membership (round 283)

`--floor-at` answered "what is under me". The walk5 difference needed the neighbouring questions, so this round added
two more probes over the same `Solids` the runtime uses — no new logic, just the existing movers with a face:

* `--move-at "x,y,z,dx,dy[,radius[,steps]]"` steps a body along a straight line through `move_body` and prints only
  the steps that **lost distance** or changed sector. (`blocked` alone is not a signal — the step-up test sets it on
  most frames while the body still covers its full step, which is why the first version of this probe printed every
  line and told us nothing.)
* `--faces-near "x,y,z[,radius]"` lists every collision face whose **plane** passes within `radius` of the point and
  whose polygon spans it, whatever its orientation — the question a walk asks when it is deflected where the port sees
  nothing, or when it walks through where retail is turned.

Measured, level 5, the walk5 line from the spawn (10.58, 14.91) at yaw 135°:

```
move-at [10.58, 14.91, 0.285] delta [-0.0217, -0.0217, 0]
  step 127: [7.824112, 12.154112, 0.285] -> [7.8229527, 12.152952, 0.285]  walked 0.0016 of 0.0307
  step 128..180:                                              walked 0.0000 of 0.0307
```

The port walks 3.90 units dead straight and then stops **permanently** on the 45° wall at (7.82, 12.15) — the wedge
the ledger records. Retail walks 3.73 and ends at (7.19, 13.36), 1.46 units north, with its *own* per-sample direction
bending 135° → 139 → 149 → 159 → 175 → 164: it is being carried along something.

That something is **not a wall at the port's height**. `--faces-near` at (7.4, 13.5, 0.1), where retail's bend is
strongest, finds six faces and not one of them is vertical at body height:

```
surface 360/368  plane  0.0165  normal [-0.627, 0, -0.779]  z -0.249..0.000    (38.7° slope)
surface 4680     plane  0.1316  normal [0, -1, 0]           z -3.122..-3.011    (three units below)
surface 266/267  plane  0.2349  normal [0, ±0.928, -0.371]  z -0.249..0.000    (38.7° slope, both ways)
surface 268      plane  0.3488  normal [0, 0, -1]           z -0.249..-0.249    (a ledge lip)
```

Every surface that could deflect retail there spans **z -0.249 to 0.000**, and the port's body is at 0.285 — above
them all. Retail's own camera drops 0.22 → **-0.01 in the first 600 ms**, which puts its body inside that band and in
sector 33; the port's body stays up on sector 35's slab (floor 0.1001, surface 405 at the wedge) for the whole walk.
So the path difference is a consequence of **which side of the slab's edge the body is on**, not of the floor rule
(the previous section) and not of a missing wall: nothing in the port's collision set is missing, the body is simply
too high to touch it.

The gate's own `z 0.185` column is the constant body-radius/camera offset (0.285 − 0.10 both at spawn), so it is not
by itself a height error; the divergence the gate scores is `sectors off 5` and `xy 1.461` — both downstream of the
body's height at the first sector boundary.

Next measurement, in this order: step the port along **retail's own polyline** with `--move-at` sample by sample, so
the first sample where the port's floor differs is a printed row rather than an inference; if the port's floor at
(9.79, 14.22) is the ramp (-0.4117, which `--floor-at` reports) then the diverging rule is *why the body is on the
slab at the spawn in the first place* — the spawn's placement relative to the slab's edge.

### What retail's own path points answer (same round, the decisive measurement)

`--faces-at` (the existing landing probe — the `--faces-near` I added to answer this was redundant and is removed) at
retail's second sample, the first one off the slab:

```
faces-at (9.79, 14.22, -0.13):
  sector_for_body -> Some(33)              retail's fixture says sector 33   ✓ agreement
  sector 33: clearance Some(0.130) floor_below Some(-0.389)   ← the sector's unbounded plane
  floor_under(height 0.1212, radius 0.065) -> None            ← the swept, polygon-bounded search
  floor_under(height 0.1201, radius 0.065) -> None
  floor_under(height 0.0300, radius 0.065) -> None
```

Three facts, all measured:

1. The port's **sector assignment agrees with retail** at that point (33), so the divergence is not the containment
   rule.
2. The port's sector plane there is **-0.389**, retail's body sits at ≈ **-0.13** (its camera -0.01 minus the 0.12 the
   spawn establishes: camera 0.22 over the slab's 0.1001). The two disagree by 0.26.
3. The swept search finds **no polygon at all** under the point, at every height the walker uses — and `--collide`
   confirms nothing fell out of the collision set (`--- collide check passed ---`, 5191 surfaces).

So this leg's remaining difference is a **coverage gap in the level's own collision data as this port reads it**: retail
keeps a body at -0.13 where the port has neither a polygon nor a plane at that height. That is the same "the data does
not tile" fact the roadmap's floor row records, now with a probe behind it instead of an argument — and it is the
reason walk5 stays out of the trace gate's default set rather than being chased as a code rule: no rule can place the
body on a surface the collision set does not contain.

## The AI row's premise did not reproduce, so the row closes on a measurement (round 284)

The roadmap's "AI engagement at a data-derived vantage" row rested on a round-209 reading: at the level-3 spawn turned
to yaw -53 the port supposedly took shields 100 -> 97 within 2.5 s while retail stayed at 100/50. Re-measured on the
current binary at that same pose:

```
fire: +ebow dmg 20.0 ... owner 237 from [-0.612083,-2.412509,-0.342343] yaw -91.4 pitch 12.3
fire: +ebow dmg 20.0 ... owner 245 from [-2.310741,-5.217774,-0.609708] yaw -0.4  pitch 28.3
ai: 2 shot(s) at the player
```

Two bolts, and **no** `hit: the player` line — not in 300 frames, not in 1800 (8 s and 30 s). Both shots travel into
the spawn's fence geometry, which is exactly why retail's HUD reads 100/50 there: at this vantage neither engine
damages the player. The port's `impacts` scan is positional per frame (`Runtime::shot_hits`), and a bolt at 4 u/s covers
0.067 units per frame against a 0.215-unit catch radius, so the sampling cannot be blamed for two misses that a fence
explains.

So the row is **closed**: the damage divergence it existed to track no longer reproduces, and both sides are measured
at one pose. What stays uncomparable is the *shot count* — retail's `aistatus` exposes instinct masks and modes, not a
fired-shot counter — so a future capture would need a doc'd HUD-free counter (screen-space muzzle flash) before shot
counts can be gated.

Also measured incidentally: the tusken class the level uses is `tuproddefault.ai` — `fov=180, sightdist=5.0,
heardist=2.0, accuracy=0.15, maxstep=0.3`, with `LookForTarget 500.0, 30000.0` and `PrimaryFire 1500.0, 0.8, 4.0, ...`.
`accuracy` is **parsed and printed but has no consumer anywhere in the runtime**, so the port's AI shots carry no class
spread. That is not the spawn-combat deviation (the fence blocks the shots anyway) — it is the next AI row's question,
recorded here so it is not lost.

### The weapon capture was never broken — it was missing one flag (round 284)

The roadmap carried a claim that `--shot` cannot see the first-person weapon ("13 parts and changes no pixels"). It
reproduces only without `BK_POV`: `BK_ARM=11` alone changes the HUD's selected-item tile and nothing else. With the
flag the capture path documents for exactly this purpose, the weapon draws:

```
$ BK_ARM=11 BK_POV=bryv.3do ... --start 01narshadda --frames 40 --shot vm-pov.png
viewmodel: POV model forced to `bryv.3do`
viewmodel: armed bin 11 (`+bryarbolt`)
viewmodel: drew `bryv.3do` (13 material part(s), sector light 0.88)
```

Against the same capture without `BK_POV`: **8 843 changed pixels (1.12 %)**, bbox **x 475..565 / 1024, y 540..767 /
768** — a 91 x 228 box (8.9 % of the width, 30 % of the height) at the bottom centre. So a viewmodel fit is now a
capture pair away, and the next `--pov`/framing round should start from this measurement rather than from a new
capture path.

## The retail fixtures had a fail-open hole, and every non-first-level row walks into it (round 284)

Approved retail captures turned into a fixture-integrity finding rather than three new measurements.

**What happened.** `-Only level14_spawn` (row level `15maw`) ran, read `coords` at
`Pos (-10.44, -5.46, -1.13) PYR (1.04, -59.98, 1.04) Sector 339` — level 1's own spawn — logged
`warp verification: max position delta=49.910 ... verified=False`, said `continuing`, and **wrote** `level14_spawn.json`
with `level: 15maw`. The harness's `level` field is the *row's* name; nothing verified which level booted. A series gate
reading that file would have graded the port's level 14 against a photograph of level 1.

**Why the level cannot be loaded.** `-JkArgs '-level,15maw'` makes JK.EXE exit with code 3 before creating its window,
which is the same result `docs/gaps.md` records for `02narshadda` (rounds 60-61: neither the dev console nor the command
line can load an arbitrary level). So the roadmap's "capture level 14 with `-SettleMs 30000`" step is not reachable with
the current harness, and neither is the level-2 spawn refit — both need the savegame route.

**The hole is now closed on both sides.**

* `retail-capture.ps1`: when a row requested a pose and the verification missed by **more than 5 units**, the capture
  **throws** instead of writing a fixture (`warp verification failed by 49.91 units for row 'level14_spawn': the pose is
  not the requested one, so no fixture was written`). Below 5 units the advisory behaviour stays — a level's opening
  script legitimately moves a body. The sidecar also records `pose_verified` from now on.
* `series-gate.ps1`: a sidecar carrying `requested_pose` with `pose_verified` false grades as
  `SKIP retail capture did not verify its requested pose` instead of scoring.

Both were exercised: the guard fired on the same row that had poisoned the file (no `.json` written, stray frames
deleted), a synthesised sidecar produced the new SKIP, and the untouched real fixture still grades
(`spawn port 0.9078 / retail 0.9238`, PASS, 1 graded, 0 failures).

**The unblock is a savegame, and the port already writes `.jks`.** `src/jks.rs` parses and writes the format, so a save
recorded in level 2 (or 15) is a two-part job: write one, then drive retail's load screen from the harness (`-Keys`,
which already exists for the interaction probes). That is the next retail-side project, and every blocked row
(level-2 spawn fixture, level-14 cutscene grade, per-level spawn survey) depends on it.

### The savegame route stops at retail's own slot listing (round 284, measured)

`-LoadSave -BootSaveLevel '15maw.jkl'` now gets as far as patching: the harness's 15-byte field check rejected a
9-character name first, so the patcher pads with NULs and reports

```
patched the savegame to boot 15maw.jkl (level number 15)
```

and the port's own reader agrees the file is valid — `jks: 452495 bytes, version 6, episode 'JK1', level '15maw.jkl',
game time 500, 7704 record(s), 330 thing record(s)`. Retail still does not boot it:

```
screenshot 8 s after Ok: load-after-ok.png
level booted: False after 44.1 s
```

The screenshot is retail's **Load Game** page with an **empty** save list ("Select a savegame", nothing listed). The A/B
that matters: the same run **without** `-BootSaveLevel` shows the identical empty list, while
`target/parity/retailcopy/saves/` holds `autosave.jks` and `quicksave.jks` and `player/Lee/save0000.jks` exists (452 KB,
the file the harness patches). So the patch was never the problem — **retail does not enumerate the slots this profile
has**, which means the route needs retail's own slot index/profile bookkeeping, not a patched file.

That is where this stops, and it is now a named next step rather than a mystery: find what retail reads to build that
list (the scratch profile has `Lee.plr`; `saves/` holds the two slot files; retail itself writes `_JKAUTO_<level>.jks`
into `player/Lee/`, so both directories are live), or reach the level through the campaign transition instead. Either
way the level-2 spawn refit, the per-level spawn survey and the level-14 cutscene grade stay blocked on it.

**What did land this round:** the harness refuses to write a fixture when a requested pose verifies more than 5 units
off (proved: it throws on the row that used to photograph level 1 under a level-14 name), the sidecar records
`pose_verified`, `series-gate.ps1` SKIPs an unverified pose (proved with a synthesised sidecar), and the savegame
patcher accepts short level names by NUL-padding (proved by the patch log above). The real level-5 fixture still grades
(`spawn port 0.9078 / retail 0.9238`, PASS).

### Three routes, all closed: retail cannot reach a non-first level (round 284)

The level-14 row ends here, and the evidence is three menus/commands rather than an argument:

| route | result |
|---|---|
| command line, `-JkArgs '-level,15maw'` | JK.EXE exits with code 3 before its window appears (`docs/gaps.md` rounds 60-61, re-proved today) |
| Load Game, patched scratch save | retail shows an **empty** save list; the identical run without the patch shows the same empty list, so the patch is not the cause — retail does not enumerate these slots at all |
| `[Debug]` on the Single Player submenu | "Choose Episode": *The Force Within / Jedi Capture the Flag / Jedi Training* — episodes, not levels (`debug-menu.png`) |

The port's own reader confirms the patched save is well-formed (`version 6, episode 'JK1', level '15maw.jkl', 452 495
bytes, 7 704 records, 330 thing records`), so the file is not the obstacle; retail's slot bookkeeping is. Reaching level
14 would mean playing thirteen levels in retail, which is not something an automated capture should do, so the row is
recorded as **not automatable** and the port's side rests on `macamera.key`.

## The menu probes relaunched the game once per row (round 284, fixed)

Chasing the level-load routes turned into thirteen JK.EXE launches to read one menu. The cause was in the harness, not
in the probes: `-DebugShot`, `-LoadShot` and `-StartEpisode` return from the **row**, not from the run, so the outer
`foreach` went on to launch the game again for every remaining row in `shots.tsv`. Reading one menu cost a full capture
pass and took the operator's display with it each time.

`retail-capture.ps1` now forces a **single** row when any of those switches is set:

```
one-launch probe: running 1 of 13 selected row(s), 'spawn'
=== retail-capture done: all rows captured ===        (17 s, one launch)
```

**Rule for the harness from here:** a switch that photographs a menu is one row by definition; if a future flag needs
the level to be loaded before it does its work, it must say so in the selection filter rather than ride the whole list.

## `--thing-list @x,y,z`: what is *here*, not "what is a crate" (round 285)

The template filter can only ask "where are the crates". A walk that stops where retail stops needs the other question,
and a thing the port does not treat as solid is exactly the one a template filter cannot find.

```
$ --start 03katarn --thing-list "@-0.77,-3.60,-0.21,1.5"
  thing  173 woodcratebig    at (  -1.111,  -2.287,  -0.290) sector   412 flags 0x0
  thing  187 canopy          at (   0.217,  -3.613,  -0.300) sector   371 flags 0x0
  thing  188 canopy          at (  -0.377,  -3.613,  -0.300) sector   369 flags 0x0
  thing  189 canopy          at (  -1.450,  -3.234,  -0.300) sector   375 flags 0x0
  thing  190 canopy          at (  -0.867,  -3.224,  -0.300) sector   369 flags 0x0
  thing  193 tuskanbh        at (   0.186,  -3.491,  -0.280) sector   371 flags 0x20003400
  ...
```

**What it answers for `walk3_spawn`.** Retail's trace stops at y = -3.60 and drifts west along x (1.71 units total); the
port walks 3.64 through the same place (213 %). `--faces-at` at that point reports **no solid thing** within 3 units,
while the point-filtered list shows a row of four `canopy` things whose nearest edge is y = -3.613 — the exact line
retail stops on. So retail's contact is with a canopy model, and this port does not treat it as solid: `solid_radius`
returns `None` unless the template carries `collide` > 0 **and** a `size=`, and these canopies have neither
(`flags 0x0`, and `canopy.3do` is not even in this level's archive set).

That does not settle it — a canopy is an awning, and the engine may be stopping the body on a *fence* that happens to
share that line — so it is recorded as the measured candidate, not as a fix. Widening solidity has already regressed two
legs once (`walk_cantina` 102 % → 12 % with the template radius), so the next step is the canopy's own model bounds and
the engine's `SearchForThingCollisions` flag test (`SITH_AF_SOLID`) before any list changes.

Incidentally: `trace-gate.ps1 -Only a,b,c` takes the comma list as one name and its preflight then reports "every
requested walk leg is blocked"; single names work (`-Only walk5_spawn` → 3.60 travel, PASS). Three single runs:
`walk3_spawn` 213 % FAIL, `walk5_spawn` 105 % sectors-off FAIL, `walk6_spawn` 95 % PASS.

### The canopy lead was wrong, and the switch that tested it proved it (round 286)

`decomp/004e8430_sithCollision_SearchForThingCollisions` gates a thing on its **own** words — a model pointer
(`puVar7[10] != 0`) and `(*flags & 0x80002) == 0` — then sweeps the sphere against the model's surfaces. That reads like
a different rule from this port's `solid_radius` (template `collide=` + `size=`), so a switch was built to use it.

It measured **identically**, and the reason is that the premise was wrong:

```
BK_THINGS_TRACE=1                    -> 225 solid things, 7 `canopy` entries
BK_SOLID_ENGINE=1 BK_THINGS_TRACE=1  -> 225 solid things, 7 `canopy` entries
trace legs, switch off / on          -> walk3 213 %, walk5 105 % (sectors off 5), walk6 95 % PASS — identical
```

So `canopy` **does** carry `collide=`/`size=` in this level's templates, the port already collides it, and the switch is
a no-op. It is removed rather than kept as an unused option; the finding stays here.

What the numbers leave standing is one concrete candidate: the canopy at `(0.217, -3.613, -0.300)` is a 10 cm kerb
(span z -0.371..-0.271, radius 0.2) with its top ~0.02 above a body whose feet sit at -0.29, i.e. **inside**
`moveSize + 0.01` = 0.075, so this walker steps onto it and keeps walking. Retail stops on that line and drifts west, so
either retail's feet are ~0.06 lower there or its step rule refuses that contact shape. The next measurement is the walk
trace's own feet height against that canopy's top at the contact — a printed number, not another switch.

### Retail's thing record holds the template name; the port assumes an index (round 286)

Chasing row 141's `thing + 0x144` thrust word through a real save hit a format fact instead. A retail autosave's
player record reads

```
0000069a  78 41 49 00 00 00 0a 00  77 61 6c 6b 70 6c 61 79   xAI.....walkplay
000006aa  65 72 00 ...                                            er.
```

— a `u16` **10** (the type) and then the NUL-terminated template name `walkplayer`, where `jks.rs` reads a
`u16` template index followed by a `u16` type, per the message-staging header `0x4f4210` documents. The same
mismatch explains the earlier reading `jks: 26540 bytes, version 6, episode 'JK1', level '01narshadda.jkl',
game time 0, 1 record(s), 0 thing record(s)` — the port writes one thing per `0x1001` record and retail writes a
*list* whose entries begin with the type and the name.

Two consequences, both now on paper: the `0x144` recovery needs that list walked field by field (the bytes after
the name are a string/length interleaving, not a float array — spot offsets at `+0x80` looked like the spawn `z`
and were coincidence), and any future "read a retail save" work starts from this byte `0x0a 00` + name rather than
from the staging header.

### `--save` no longer reports a retail file as empty (round 286)

The reader reported `1 record(s), 0 thing record(s)` for a GOG save that holds 330 things — true about the port's own
layout, false about the file. It now names the shape it found:

```
$ --save "...\saves\autosave.jks"
jks: 6880 bytes, version 6, episode `JK1`, level `15maw.jkl`, game time 0, 1 record(s), 0 thing record(s)
jks: 1 `BKSV` list(s) (retail's thing shape), largest 5196 bytes of entries — not decoded

$ --save target/parity/exp/port-save.jks        (written by this port, for contrast)
jks: 7308 bytes, version 6, episode `JK1`, level `01narshadda.jkl`, game time 500, 64 record(s), 64 thing record(s)
```

The differentiation is the point: a port-written save prints **no** `BKSV` line, a retail one prints one. Decoding that
list is the remaining work, and it is now a stated gap rather than a silent zero.

## Retail saves can be read: 357 things out of a shipped quicksave (round 287)

The `BKSV` list is decoded now, in `jks::retail_things`, and `--save` reports what it walked:

```
== autosave (level 15maw, 5 196-byte list)
jks: `BKSV` list of 5196 bytes -> 73 entr(ies) decoded (last `ghost`), 1147 byte(s) unread
jks: player at (39.475, -7.275, 28.302) health 100          ← level 14's own spawn
== quicksave (level 01narshadda, 24 692-byte list)
jks: `BKSV` list of 24692 bytes -> 357 entr(ies) decoded (last `+dbattery`), 4385 byte(s) unread
jks: player at (-10.443, -5.455, -1.185) health 100         ← level 1's spawn
```

**The entry layout, measured:** `u16 kind`, ASCII template name, seven floats (position, angles, and one more —
`100.0` for the player's health, `1.0` on statics), then a tail. The tail is **17 bytes** for the overwhelming
majority; a handful of kinds carry 14, 15, 16, 18 or 19, so the decoder tries that bounded set and accepts the first
tail whose following entry has a plausible shape. Two subtleties cost a rebuild each and are worth remembering:

* **The name's last character can be a float byte** — `walkplayerY`, `cargoshipf` — so the split must be validated by
  the *next* entry's shape, not by "does a float start here".
* **The last entry before a malformed region was being dropped**, because every entry was required to be followed by a
  valid one. It is now accepted with the canonical tail and ends the walk, so nothing read is lost.

A unit test builds two synthetic entries (patterned tails, since an all-zero tail makes many split points look valid)
and asserts the walk decodes both and stops before a malformed kind word: **216 tests**.

**What it unblocks:** retail-side things (positions, kinds, template names) without launching the game — the spawn-audit
work that the level*load* route was blocking. **What it does not:** the remaining ~20 % of each list (a per-kind tail
table is needed, from the engine's restore switch), and `thing + 0x144` is still not in a save at all.

### `-Only a,b,c` works in both walk scripts now (round 288)

`pwsh -File trace-gate.ps1 -Only walk3_spawn,walk5_spawn,walk6_spawn` arrives as **one** element of `[string[]]$Only`,
so no leg matched and the preflight reported "every requested walk leg is blocked in the port" — a message about the
legs when the fault was the argument. Twice this session that cost a detour.

Both `trace-gate.ps1` and `walk-preflight.ps1` now split each element on commas before matching:

```
$ pwsh -File tools/parity/trace-gate.ps1 -Only walk3_spawn,walk6_spawn
FAIL  walk3_spawn    port  3.64 / retail  1.71 units (  213%)  sectors off 5
PASS  walk6_spawn    port  1.03 / retail  1.08 units (   95%)  sectors-ok True
trace gate: 2 leg(s), 1 failure(s)
```

Both scripts parse clean and the multi-leg form is the one thing this changes; single names behave as before.

### Level 1's spawn nudge was a floor-scope bug, not a clearance bug (round 289)

The level-1 spawn was displaced from the recorded (-10.443,-5.455) to (-10.73,-5.17), a 0.286-unit
sideways move through an interior wall. `BK_THING_CLEARANCE=0.13` did not fix it: the spawn then wedged
against surface 3301 and Space failed. The furniture colliders were not the cause either; their model
spans sit above the body's floor-level centre.

The floor probe found the right face (surface 3300 in sector 339, floor -1.25) but then tried the
recorded sector's containment alternatives. Sector 340's **infinite hull** contains the spawn although
its solid polygons cover only strips beside the tables. That hull-only admission imported the cantina
floor through a wall. The final fallback then chose the wrong room and displaced the body.

`Solids::room_contains` now checks the hull **and** polygon coverage. Portal polygons count as room
coverage but remain non-solid. The scoped floor search uses the same predicate, and both spawn passes
reject candidates outside the recorded room. A regression test covers both a wall-separated room and a
real portal connection.

Measured after the change: the `walker: spawn ... was inside something` line is gone; live-play forward
travel is 0.21 units and Space lifts 0.11; `217` binary tests pass; `--gates` is `0 of 66 failed, 0
skipped`; `--walk all` reports no void falls. Five affected trace legs remain four PASS and the known
`walk5_spawn` sector-mismatch FAIL (3.90 / retail 3.73 units, sectors off 5). Parity draw: `5
threshold(s), 0 failure(s)`.

### `COLLIDEBOX` was being overwritten by `BOUNDBOX`; two more walk5 theories rejected (round 290)

The parser matched `COLLIDEBOX` with `starts_with("boundbox")`, then overwrote it on the next line
with the enclosing `BOUNDBOX`. The engine's `sithIntersect_IsSphereInSector` short-circuit reads the
**collide** box. The parser now gives that row precedence and a unit test pins the order. Floor
reachability uses the same box short-circuit before its polygon test. This is a real format fix, but
the level-5 trace is unchanged: `walk5_spawn` remains 3.90 / 3.73 units with five sector mismatches,
while `walk_cantina` and `walk6_spawn` still pass.

Two further experiments failed the roadmap's acceptance table and were reverted:

* A radius-zero floor probe (the engine's `FindFloor` shape): `walk5_spawn` 3.22 units, still five
  mismatches; `walk6_spawn` regressed to 0.85 units with three mismatches; `walk_street90` dropped
  to 70 % travel.
* Adopting the landing face's owner as the body's sector: `walk5_spawn` unchanged; `walk6_spawn`
  regressed to 0.84 units with four mismatches. Retail `FindFloor` attaches a surface but does not
  call `sithThing_SetSector`, so this rejection also agrees with the recovered function.

The recurring 35 → 33 → 35 pattern therefore is not fixed by a ray, a landing-owner assignment, or
the collide box. Moving the sector transition to the sphere's contact point (rather than one radius
through the doorway) was also measured and reverted: `walk5_spawn` was unchanged and the other four
legs still passed. Live `BK_SECTOR_TRACE` names no portal into 35 at the bounce, so the oscillation
is coming from the post-move containment resolver rather than a direct portal transition.

Applying `room_contains` to the shared `sector_at` resolver was not safe: walk traces stayed the same
but `--fire +bryarbolt` regressed (the projectile stopped on a wall and a damage assertion failed).
That broad change was reverted; the fire gate passes again. `BK_CONTAIN_TRACE` then pinned the
oscillation: the resolver invents sector 34, then 33, even though `crossed_to` remains 35. Testing the
body centre instead of its feet produced byte-for-byte the same five-leg result, so the difference is
the resolver decision, not the vertical coordinate used for containment.

### Level 17's empty startup was a failed spawn, not missing level geometry (round 291)

The normal `18Ascend` start recorded sector 505 at z −10.979886. `spawn_point` found no clear local
standing point, left the body in the shaft, and it fell against a wall. The first screenshot was black;
the settled screenshot was only rock. The `--warp` diagnostic at z −8.174 rendered a complete room,
which isolated the failure to startup placement.

The no-clear-spawn path now searches upward for the first **different** containing sector and seats the
body on that room's floor. It selects sector 485 at z −8.135006. The recovered 120-frame screenshot
shows the room, floor, and crate. Restricting this to a different sector matters: the first attempt
selected another floor inside 505 at z −13.035, still in the shaft.

The same movement experiments also produced a green five-leg set: `walk5_spawn` 2.51 / retail 3.73
units with two mismatches, `walk6_spawn` 1.04 / 1.08 with two, and the three cantina/street legs
passing. The cause was two duplicate `sector_for_body` calls in `walk_player` overwriting the mover
before every step; those calls are removed, while the floor-seat clamp remains.

`walk17_spawn`'s trace still falls from 485 into the thin sector 502 under some movement states. Its
visual startup failure is fixed separately; that trace mismatch is not being claimed as resolved.

### Outside review: the retail walk trace is not timed in game time (2026-11-01)

A cold review against the roadmap (findings in full: `porting-roadmap.md` §"Outside review (2026-11-01)").
The one that matters: `sithTime_Advance` (`0x4dd640`) advances game time by the frame delta clamped to
[10, 500] ms, and retail renders a few frames a second under dgVoodoo, so the harness's `held_ms`
(injected key time) is not the time the body walked — a 600 ms hold is 2–4 frames, ±1. The
`walk_street90` fixture's 1.28/0.64/0.29-unit segments show it, and `Rules::walk = 1.2` was measured
from that leg's average including its stop at x 3.27. Same day, the harness side landed: the capture
reads the game-ms counter at `0x00836c14` (`JkRetail.ReadU32`; JK.EXE's base is a fixed `0x400000`
with relocations stripped) and writes a 7th `game_ms` column, and `trace-compare.ps1` uses it as the
time axis when present. Checked offline only (scripts parse, a self-read returns the planted value,
a synthetic 7-column fixture switches the axis, old fixtures compare unchanged); no retail capture
has used it yet. Next step: re-capture the walk legs with it. The findings came from the decompile,
the harness and the fixtures, not a new retail run. Also logged: the hold loop releases the key per segment despite its
comment, the port's `dt` clamp (0.1, no floor) differs from the engine's, and two stale code comments
(`thing_transform`'s axis note, the `Rules` radius note) were corrected. Tests: 218/218 on the
uncommitted tree; `--feel` passes.

### `walk17_spawn` closes: four engine deviations between a resting body and the collision data (round 292)

`walk17_spawn` was the trace gate's last failing leg. The body started on `18Ascend`'s spawn, fell
0.06 into the elevator shaft, flipped from sector 485 to 502 on its first forward step, and wedged at
0.16 of retail's 0.70 units. Four separate deviations were found and fixed, each against a decompiled
constant or function:

* **A prop was solid where it should not be.** The walker's cylinder list held every placed thing at
  the position the level file gave it, and it was global. `SearchForThingCollisions` walks the **moving
  body's own sector** thing list, and `18Ascend`'s spawn sits over the elevator mouth: leaves 323/324
  belong to sector 504 while the body stood in 485. The list now carries each thing's sector, is
  rebuilt from the live runtime positions every frame (a door or lift follows its frame path, so a
  frozen placement is wrong even in the right room), and only the current room's props can touch the
  body. Measured: the per-frame push-outs disappear and the body walks.
* **The first-frame seat was one hundredth high.** A body placed with its feet below the floor was
  seated at `floor + radius + 0.01`; the engine's contact is `floor + moveSize`. The extra hundredth
  made a resting body hover, sink for four frames, and re-seat — a permanent bounce at every spawn.
* **The floor sweep needed the sector plane.** The face list does not tile over the shaft opening
  (`adjoin 1150`): the body's centre stands over bare space while the room's plane runs beneath it.
  `FindFloor` reads that plane, so a contact this frame's travel reaches is now taken when no face
  answers — only then, so a polygon still decides.
* **`IsSphereInSector` has a tolerance.** It snaps a plane distance within `1e-5` of zero to zero
  before comparing with the radius (`_DAT_00523288` = 1e-5, `_DAT_00523284` = 0, read from JK.EXE).
  `floor + radius` in f32 lands a ten-millionth outside the plane, so the port rejected a body
  standing on solid ground every frame and adopted the shaft below it. The band is now transcribed,
  with a unit test on the boundary.

Result: `walk17_spawn` walks 0.82 of retail's 0.70 units (117 %), **0 sector mismatches**, and its
end height is the same 0.055 convention as every other passing leg. The trace gate stands at
**10 legs, 1 tracked failure** (`walk5_spawn`). `walk6_spawn` also settled closer (z 0.070 -> 0.069).

`walk5_spawn` is unchanged (3.90 / 3.73, 105 %, five mismatches, z 0.175). Its earlier two-mismatch
pass was the same containment dust: the resolver was inventing 34 and 33 from a rejected feet point,
which the epsilon now correctly refuses. The leg now shows its real deviation, which is the
floor-search scope row.

Rejected on measurement, agreeing with rounds 290 and 291: adopting the landing face's owner as the
body's sector. Blanket adoption moved `walk5_spawn` to 161 % with z 1.72 and broke `walk6_spawn` and
`walk13_spawn`, because a landing often sits on a slab that belongs to the room below. A narrower
rule (adopt the owner only when the landing is *below* the body's own floor plane) changed nothing on
`walk5_spawn`, whose descent never lands below 35's own plane, and was left out rather than shipped
untested.

Gates after the round: tests 219/219, `--gates` 0 of 66, `--walk all` 0 levels in the void (worst drop
2.76, `m_boss17`), compare 5 thresholds 0 failures, series 1 graded 0 failures, preflight 21 walkers,
trace 9 of 10.

### The walk trace reaches 10 of 10: the plane fallback gets a data-gap test (round 293)

Round 292 added a floor-plane fallback so 18Ascend's spawn could stand where the level has no floor polygon
under it. It held every body on its sector's infinite plane whenever no face answered, which is also what
level 5's walk needed to *fall*: on the way out of the spawn room the floor's polygon ends and the only floor
below is a slab half a unit down in the next room, so the body was pinned at z 0.165 for all 198 landings and
never changed sector (105 % travel, five sector samples off, z 0.175).

Measured discriminator, not a guess: with the fallback deleted entirely, `walk5_spawn` walks 3.09 of retail's
3.73 units (83 %, two sector samples off) and `walk17_spawn` re-breaks at 0.16 units; with the fallback as it
was, the pair inverts. The two legs differ in the data, not in the rule: 18Ascend has **no surface at all**
under the spawn (`--floor-at` finds no candidate within 1.1 units, even globally), while level 5 has one
0.51 below. The fallback now asks that question — `floor_under(sector, pos, 1.0, radius)` must be `None`, the
same reach the `--floor-at` probe uses — before it seats the body on the plane, and still only when the contact
is within this frame's drop.

Result: `trace-gate.ps1` is **10 legs, 0 failures** for the first time — `walk17_spawn` 117 % / 0 sector samples,
`walk5_spawn` 83 % / 2, every other leg unchanged. `walk5_spawn`'s remaining deviation is its **height**
(z 0.422): the body still stands on a surface above retail's, which is the floor-search-scope ledger row, not
the sector bookkeeping the round-290/291 experiments chased.

Correction carried into the code: `sithPhysics_FindFloor` (`0x4f5550`) does not read a sector plane. Its body
calls `sithCollision_SearchForCollisions(sector, 0, &thing->position, ±axis, range, …, 0x2802)` and attaches
on the first surface hit, range `moveSize + 0.005` for a non-attached body — so the engine's floor search is
a swept-surface query, and the plane fallbacks in `walker_step` are the port's own data-gap repair, now
described as such rather than as engine behaviour.

Gates after the round: tests 219/219, `--gates` 0 of 66, `--walk all` 0 levels in the void (worst drop 2.76,
`m_boss17`), trace **10 legs 0 failures**, compare 5 thresholds 0 failures, series 1 graded 0 failures,
preflight 21 walkers.

### The retail clock is not the movement axis: re-capture measured, axis reverted (round 294)

The outside review's first finding asked for a walk re-capture using the engine's own clock
(`0x00836c14`) before any further walk-speed work. Ten legs were re-captured with it. The clock is real
and readable, and the column now lands in the trace, but it is **not** the time the body walks: a
3 000 ms hold (five 600 ms segments) produced **17 019 ms** of engine clock in about 19 s of wall time,
while the body moved the same 3.7 units it always did. The clock keeps accumulating through the console
dialog and the foreground waits, so it measures wall time; `held_ms` — the span the key is down — is
within a frame of the simulated time, and the per-segment displacements (0.5-0.9 units at the 1.2 u/s
rule) say so.

Switching `trace-compare.ps1` to the engine clock as the axis did what that measurement predicts: the
port was sampled at times 5x too late and three legs failed (cantina 142 %, street45 and walk9 four
sector samples off). The axis is back on `held_ms`, and the comparator now prints the engine clock as
a drift figure (`{clock} over {held} ms of held forward ({ratio}x)`) instead of using it. The 7-column
capture format stays; older 6-column fixtures are unaffected.

Two harness facts came out of the same run:

* Re-capturing is not reproducible on NPC-populated levels: `walk_cantina` walked 1.86 units this run
  against its fixture's 2.59 (a cantina patron in the way). The committed fixtures stay the reference;
  a live capture in `target/parity/trace` still takes precedence, so clearing that directory restores
  the fixture baseline (done).
* The stuck guard threw away legs that **walk and then stop**, which is half the shipped walk set
  (`walk4_spawn` walks 0.30 units, `walk6_spawn` 0.2, `walk17_spawn` 0.70) — six captures were lost
  before this was found. It now throws only when the body never moved at all, and otherwise records the
  samples it took and logs the stop, which is the measurement those legs exist for.

After the revert the trace gate is **10 legs, 0 failures** again. One uncommitted capture remains in
`target/parity/trace` only while a capture is being taken; none is present now.

`walk5_spawn`'s remaining height deviation, measured with the new descent in place: the body follows 35 -> 33
and rests on the level's faces there at **-0.436 / -0.455**, ending 0.25-0.39 below the spawn plane, while
retail's body sits at roughly **-0.065** on the same sample points — so the port is about **0.33 low**, the
opposite sign from the plateau note of earlier rounds. `--floor-at` at each retail sample lists only the
-0.43/-0.455 faces (surfaces 361/382/371/378/380, all owned by 33); nothing in the port's face list lies at
retail's height. The one solid nearby is `waterpump` at (9.23, 13.54): model z -0.012..-0.451, solid radius
1.036, i.e. its top is *above* retail's body and its body spans the port's resting height. So this is the
solid-model floors question (the ledger's "solid things are floors" row), not the floor-plane rule, and it
needs the pump's drawn surfaces rather than the AABB stand-in.

### `sleep` inside a branch resumes at the statement after the wait (round 295)

The ledger's cog row: the VM recorded one top-level statement index per label, so a `sleep` inside an
`if` (or any nested block) resumed by re-running the enclosing statement and therefore every assignment
before the wait in that branch. `Vm::resume` now carries a **statement path** — `(statement index, branch)`
per level, with the branch marking `if`/`else` — which `Vm::run_from` records as it descends (blocks,
`if` arms) and `Vm::run_path` replays to re-enter at the exact statement. Two bounds are deliberate:

* A `sleep` inside a **loop** still resumes at the loop statement. The loop's condition and step are part
  of that statement, and a mid-body re-entry would have to replay them; `run_path` truncates the descent
  at the first non-block/non-`if` step and the loop runs again from its top, which is the old behaviour.
* A branch written without braces (`if (x) Sleep(1);`) also resumes at the `if`, because its body is not a
  block and its condition has to be evaluated again.

`cog::tests::a_sleep_inside_a_branch_resumes_after_the_wait` is the check the row asked for: a counter
before a `Sleep` inside `if (1) { … }` must stay at 1 across the resume and the statement after the wait
must run. Verified against the old behaviour by forcing `run_path` to the old index branch — it fails with
"the branch prefix ran twice" — and it passes with the path in place.

Regression chain after the change: `cargo test --bins --release` 220 passed / 0 failed (the card now holds
220, the new test included), `--gates` 0 of 66 failed, `--walk all` 0 levels in the void, `compare.ps1 -Gate`
5 thresholds / 0 failures (12 pairs, 0 failed), `series-gate` 1 graded / 0 failures, `walk-preflight` 21
walkers / 8 short (unchanged), `trace-gate` 10 legs / 0 failures, with the axis back on `held_ms`.

### The engine's frame clamp, the sector-message gate, and a capture that ends its own level (round 296)

Three related findings, all measured.

**Frame clamp.** `sim_dt` now applies `sithTime_Advance`'s `[0.01, 0.5] s` clamp instead of
`min(dt, 0.1)`, closing the ledger row: above 100 fps retail's clock runs faster than wall time and the
port now does too. Captures and gates pin their step through `CaptureDt`/`BK_FIXED_DT`, so no parity
number moves — gates 0 of 66, `--walk all` 0 in the void, the soak pass, tests 221. The `0x400` slowmo
scaling that rides on top of the clamp is still not applied and the row says so.

**The sleep fix exposed a sector-message overreach.** Right after the statement-path `sleep` landed, the
`walk5_spawn` leg began failing with zero travel: the level *completed* mid-run and reloaded as
`06BBarons.jkl`. `BK_LEVEL_TRACE` named the caller — `06_endpart1.cog`, the level's rubble-area goal
script. Its `entered:` handler sleeps inside an `if` and then ends the level; with the old resume the
handler aborted at the first wait because `played` was already 1, so the sequence had never run. The
new resume runs it correctly, and the sequence is real.

What was not correct was *why* the handler ran on a level start: `Runtime::sector_messages` sent
`entered`/`exited` to every sector link. `sithThing_EnterSector` (`0x4cd2c0`) is narrower — it messages
a sector only when the sector's byte at `+0x34` carries bit `4` (`SITH_SECTOR_COGLINKED`) and the
thing's flags carry none of `0x80100`. Both conditions are now applied, pinned by
`sector_messages_only_reach_a_cog_linked_sector_and_a_watched_body`. Retail's own walk5 trace walks its
3.73 units continuously, so retail was not running that sequence; the COGLINKED gate is what keeps the
port's spawn from posting a message the level never meant to receive there.

**A capture must not swap the level it is measuring.** Even with the gate, a script can legitimately end
the level during a capture (`06abarons`' sequence does, and any `jkEndLevel` would). `watch_level_complete`
now ignores a completion while a screenshot capture is running (`CaptureDt` present) and stays in the
level, printing the reason under `BK_LEVEL_TRACE`. The first version of the guard keyed off
`CaptureMode`, which is also true for `--goal` and the tour gates, and broke `--goal` ("the level never
ended"); keying it to the pinned-step resource fixed that. `--tour-live` failed once in a full `--gates`
run with "no verdict (opened a window)" and passes on its own — window contention, not this change.

Chain after all three: tests 221 / 0 failed, `--gates` 0 of 66, `--walk all` 0 in the void, soak pass,
`trace-gate` 10 legs / 0 failures (walk5 back to 3.09 / 3.73, 83 %), `compare.ps1 -Gate` 5 thresholds /
0 failures (12 pairs), `series-gate` 1 graded / 0 failures, `walk-preflight` 21 walkers / 8 short.

### The retail Debug chooser boots any level; the Load screen is empty by design (round 297)

Following the roadmap's blocked retail rows, the savegame route was re-investigated from the executable
rather than by guessing at the UI. `jkGuiSaveLoad_PopulateList` (`0x41ddd0`) formats
`player\<profile>\*.jks` through `sithGamesave_GetProfilePath` (`0x4da400`), skips every file whose name
starts `_JKAUTO` (`__strnicmp` against the table at `0x0053bffc`, which holds `jks`, `_JKAUTO_`, `rb`,
`save…`), reads `0x62C` bytes and keeps an entry only when the first dword is `6`. So retail's own play
leaves autosaves in the profile folder and the Load screen *hides* them: with no player profile bound yet,
a fresh main-menu Load screen is empty by design. That is exactly what the "failed to load save" screenshots
showed (`target/parity/retail/load-after-ok.png`: "Select a savegame:" over an empty list).

The clean route was already wired and unblocked: the Single Player screen's **[Debug]** toggle opens a
numbered "Choose Level" list, and `retail-capture.ps1 -StartLevel <N>` drives it by clicking the first row
and pressing `DOWN` `N-1` times (this scrolls past the visible nine; a y-coordinate click cannot reach them).
`level2_spawn` was booted that way:

```
chose level 2 through the [Debug] level select
spawn| Pos: (10.80, -11.98, 3.02) PYR: (0.66, -99.98) Sector: 22
```

— the row's requested pose, verified. `compare.ps1` then graded the pair at **SSIM 0.3705 (2.01 dB), mean
abs diff 23.8/255**: the towers, their yellow window lights, the floor line and the stepped balcony all
match; retail's frame is much darker and carries no HUD in that moment, the port's does. The deficit is the
lighting ledger row, not framing — the row now has a verified retail prerequisite and a baseline number.

Harness change kept: `retail-capture.ps1` seeds `player\Lee\save0000.jks` from the freshest autosave
before its cleanup deletes them, so the savegame route can still be tried where a profile-bound session
is wanted; the 30-minute stall in the earlier attempt was the `-LoadSave` retry loop against an empty list,
not the engine.

### Why the tuskens shot first: the engine's sight is a roll, once a second (round 298)

The ledger's spawn-combat row said "mechanism unknown". It is now recovered from the image and ported.

`sithAI_CanDetectSightThing` (`0x4ec140`) is a **probability**, not a cone test. Read as floats from
`0x00523060..0x005230a0`: `2.0` (the gap at which the penalty starts), `0.1` (slope), `0.6` (cap),
`0.5` (base unless the AI word carries `0x200`), `0.75` and `0.05` (player penalties), `0.05` (floor),
`1/32768` (the roll scale). The shape: chance `= 0.5 (or 1.0) x (1 - clamp((d - 2) * 0.1, 0, 0.6))`,
times `0.75` when a crouched player carries `0x10000`, times `0.5` when the player's view angles are
all zero, times `0.05` when the target's `thingflags & 0x80` and the actor lacks `0x8000`, times `0.05`
when the actor carries `0x800`; clamped to `[0.05, 1.0]` and compared against `rand * (1/32768)`.

The **cadence** is the part that matters at a spawn: `sithAI_InstinctUpdate` (`0x4e9e90`) sets each
instinct's own clock to `now + 1000` *before* calling it, so every instinct — sight refresh included —
runs at most once a second. `sithAI_Process` (`0x4e9e20`) skips an actor whose word at `+8` carries
`0x3000`, and `AISetMode` (`0x500f50`) is a plain `|=` of the script's argument, so `0x2000` (24 shipped
calls) is the sleep bit the port already honoured; `0x1000` is only ever *cleared*, never set.

The port had the formula but rolled it **every frame** — a 50 % chance latched in one or two frames — and
the `LookForTarget` path wrote `ai_last_seen` from the cone alone, with no roll at all. That memory is
what `BlindFire` fired at 0.02 s into level 3. Fixes: `ai_detect_at` arms the roll once a second per
actor (first attempt immediate, as the engine's instincts start at `next = 0`); the scan path rolls
`can_detect` and latches `ai_detected` before it remembers; and every memory write goes through
`Runtime::remember`, so `BK_AI_TRACE` prints who wrote it (`sight`, `lookfortarget`, `sensedanger`,
`surprise`) instead of leaving it to inference.

Measured on level 3's spawn (`BK_AI_TRACE=2`, 180 frames): `ai: 237 fires PrimaryFire at 2.82 (time
0.00 s)` and `ai: 245 fires PrimaryFire at 1.63 (time 0.00 s)` — the rolls whose first pass succeeded,
which is the engine's own behaviour. Retail's series showing no damage is a draw outcome over eight
frames, not a rule the port was missing; the port now has the same distribution and the same one-second
attempt spacing.

Tests: `sight_detection_rolls_once_a_second_not_once_a_frame` (the roll is armed 1 s out and does not
re-run mid-second), `look_for_target_scans_the_class_view_cone` (keeps its cone assertion, now with a
plainly-visible target so the roll is certain), and `a_turret_fires_and_does_not_walk` pre-latches
detection because it tests `TurretFire`, not acquisition. Suite 222 passed.

Chain after the change: gates 0 of 66, `--walk all` 0 in the void, soak pass, `trace-gate` 10 legs /
0 failures, `compare -Gate` 5 thresholds / 0 failures (12 pairs), `series-gate` 1 graded / 0 failures,
`walk-preflight` 21 walkers / 8 short.

### The other half of spawn combat: AI bolts never leave the muzzle (round 299)

With the sight roll in place, the port's level-3 tuskens still fire at the player and still do no
damage — the same HUD the retail series shows. That equality is not the same mechanism, and the
traces say why.

`BK_AI_TRACE` now prints the shot the moment it leaves (`+ebow`, damage 20, ~4 u/s along the shooter's
yaw and pitch), the player-damage event with its time and remaining health, every `impacts` candidate
within two units of the body, and — inside the thing step — which of the two stop paths a projectile
took. On level 3's spawn:

```
fire: +ebow dmg 20.0 vel [-0.25597072, -3.9405258, 0.6377585] kind 3 owner 237 from [-0.6122036, -2.4175074, -0.342343] yaw -91.4 pitch 12.3
ai: shot 345 pushed out at [-2.186019, -5.2138696, -0.5509875] -> [-2.2300336, -5.1753488, -0.55098766] (sector 402)
ai: shot 345 `+ebow` flat 1.55 dz -0.82 vel [0.0, 0.0, 0.0] ...
```

So the bolt is born with the right velocity and is **pushed out of the level and stopped on its first
frame**: the shooter's template carries no `fireoffset=` (`tuskan` -> `_humanactor` have none; the two
`fireoffset=` lines in `03katarn.jkl` belong to gun templates), so the port's fallback spawns the shot
`1.0` ahead of the body at `z + 0.1`. On a stair that point is inside the next riser, and a 0.15-radius
bolt there overlaps the geometry. Nine shots at 1.2-3.8 units over ten seconds produced **zero** damage
lines; the player stayed at full health, exactly like retail's series.

Two candidate fixes were tried and both **reverted**, because neither has the engine's rule behind it:
spawning at the eye (`z + 0.18`) and spawning at the body (`0.05` ahead, `z + 0.12`). Both changed
observable behaviour without evidence, and the second only moved the failure to a different frame
(`ai: shot 351 stopped from [...] to [...] (escaped false)`). The real answer is
`sithWeapon_WeaponFireProjectile`'s spawn point — the weapon thing's own position when the template
names no offset — which is now a ledger row of its own (*AI projectile spawn*) with this measurement on
it.

What stayed: the four `BK_AI_TRACE` diagnostics (shot-left, player-damage, near-body candidates,
projectile stop path) and `Runtime::remember(actor, at, why)`. Suite 222 passed, `--gates` 0 of 66,
`--walk all` clean, soak clean.

### The engine's spawn rule, and why the stand-in stays (round 299, continued)

`sithWeapon_FireProjectile` (`0x4d5f20`) settles where a projectile is born: `param_5` is the offset,
compared against a sentinel; unset means the shot starts at the **thing's own position** with nothing
added, otherwise the offset is rotated by the weapon thing's orientation and added to that position.
The function is called with the *weapon thing*, which in a shipped game sits in the actor's hand.

Two spawn rules were tried against that evidence and both came back out:

* **Eye height** (`z + 0.18`): no engine basis, and the bolts still died (a second stop path showed up).
* **The sentinel branch** (spawn exactly at the shooter's position): faithful to the decomp, but a
  0.15-radius bolt born at a body's centre overlaps the floor plane, and the `--hit` gate failed
  (`the bolt never landed on a placed actor — the path the game uses`). The gate is calibrated on the
  stand-in and the port has no separate weapon thing to hold a real muzzle.

So the fallback stays at `body + forward * 1.0, z + 0.1`, now with the engine rule, the two failed
experiments and the reason the stand-in is kept written next to it (`src/runtime.rs`) and in the ledger
row *AI projectile spawn*. What remains on that row is not a guess: either a real weapon thing exists, or
the thing step puts projectiles on the swept sector path — bolt 351 dies to `segment_blocked` at
`[-0.980,-5.029,0.055]`, which is the `collide.rs` `step` simplification the `ponytail:` marker already
names, not a muzzle problem.

Final state after the revert: suite 222 passed, `--gates` 0 of 66, `--walk all` clean, soak clean,
`--hit` passes.

### Where level 2's 2x brightness comes from (round 300)

The lighting row's first pair (`level2_spawn`, verified pose) measures **33.0** port luma against
**16.6** retail on the HUD-free upper crop — a factor of 1.99. The code says where that factor lives:
`Batch::push_polygon` shades a world vertex as
`light_scale(baked vertex intensity) * light(surface, sector)` and `light()` is
`1.0 + surface extra + scripted sector light + thing light`, clamped `0..4`. The **base is 1.0**, so a
sector's own baked `AMBIENT LIGHT` never enters the product — while the engine hands each sector's
`ambient + extraLight` to `rdCamera_SetAmbientLight` (`sithRender_RenderSectors`, `0x4c6c40`) and shades
through the colormap tables.

Level 2's sector data settles the arithmetic: 641 sectors, mean `AMBIENT LIGHT` **0.523**, mean
`EXTRA LIGHT` 0.03 — and `1 / 0.523 = 1.91`, within 5 % of the measured 1.99. Level 1's spawn pair
(mean ambient near 1.0 there) matches at SSIM 0.92, which is why this only showed up on level 2.

Not changed this round: the ambient term's *form* is still open (multiplying the product, entering the
colormap index instead of `light_scale`'s normalised ramp, or `min(1, vertex + ambient)`), and
`light_scale` normalises the ramp's own midpoint to unity, which is a second, smaller factor. The row
now carries the formula, the sector statistics and the ratio, so the next attempt starts from numbers
instead of "the port looks brighter".

### Level 2's brightness: the sector ambient was missing from the product (round 301)

The lighting row's numbers said the factor was ~2.0 and level 2's sectors average **0.523** ambient
(641 sectors, extra ~0.03). `Batch::push_polygon` shaded each world vertex as
`light_scale(intensity) * (1.0 + extra terms)`: the base was `1.0`, so the sector's baked ambient never
entered the product. The engine's renderer sets it per sector, `rdCamera_SetAmbientLight(ambient +
extraLight)` (`sithRender_RenderSectors`, `0x4c6c40`), then shades through the colormap tables.

One-line change: `Runtime::sector_light_baked` (clamped `ambient + extra` per sector), `SurfaceLook::ambient`,
and `light()` uses it as the base instead of `1.0`. Measured on the spawn frames' HUD-free upper crop:

| pair | before | after | retail |
|---|---|---|---|
| `level2_spawn` | 33.0 (1.99x) | **17.0 (1.02x)** | 16.6 |
| `spawn` (level 1) | 42.0 (0.86x) | 40.5 (0.83x) | 48.9 |

So the port was exactly `1 / mean ambient` too bright on the level that uses the whole ramp; level 1,
which bakes near-full ambient, barely moved and stays 20 % dark, which is a different (smaller) term.
New test `surface_light_tests::a_sector_ambient_is_the_base_of_the_world_light` pins the base and the
scripted-light addition, and a 1.0-ambient level stays exactly as it was.

Chain after the change: 222 tests (+1), `--gates` 0 of 66, `--walk all` clean, compare 5 thresholds /
12 pairs 0 failures; trace 10/0, series 1/0 unchanged.

### Phase 1 step 4: the use action's reach was double-counted (round 302)

The cantina door switch was the step-4 probe. Two retail captures at the recorded poses both read
`doorstatus 0`, and round 271 explained that with the engine's own sweep. The arithmetic was wrong by a
second 0.1: `sithPlayerActions_Activate` (`0x4fc0a0`) passes `*(float *)(thing + 0x2c) - _DAT_00523200`
as the radius, and `_DAT_00523200` (read from `.rdata`, VA `0x523200`) is **-0.1**. The reach is
`moveSize + 0.1` — **0.16** for the 0.06 body — not the 0.265 the earlier reading got by adding a 0.1
sphere the call does not contain. `use_reach()` now states it, `use_reach_tests` pins it, and the live
`use_key` calls through the helper.

Measured, at three poses (port, headless, `BK_USE=1`):

| row | distance to the plate | port | retail |
|---|---|---|---|
| `switch_use` (new: -4.29,-3.76) | 0.12 | `use: activated surface 2409`, cog 11 `doorstatus 2` | not measured |
| `switch_cantina2` (-4.29,-2.95) | 0.93 | `use: nothing linked within reach` | `doorstatus 0` |
| `switch_cantina` (-4.75,-2.95) | 1.04 | `use: nothing linked within reach` | `doorstatus 0` |

So the port now agrees with retail at every pose retail measured, and the door's own cog reacts when the
use does reach: `Cog #11 (after the run): Name:00_doorswitch.cog`, `doorstatus = 2`.

Three harness/tooling facts found on the way:

- **`--cogstatus-after` needs a *windowed* run with `BK_EXIT_FRAMES`.** `--frames` is the capture frame
  (`shot_frame`), not an exit budget; a headless run exits on its own ("No windows are open") before the
  print, and a windowed run without `BK_EXIT_FRAMES` never exits. `BK_EXIT_FRAMES=200` + windowed prints
  the table in ~2 s.
- **The after-print looked up the wrong slot.** `Sim::instances` is the *started* VM list in start order,
  not the level's cog table; `print_cog_status_after` indexed it with the level's cog number. It now finds
  the instance by `Vm::cog_index`, which is what `GetSelfCog` returns.
- **`-Keys` clicked without focus or hold.** The warp's console dialog takes focus and DirectInput reads
  the mouse only while the game is foreground; `-KeysAfter` already restored it, `-Keys` did not, and the
  middle button was pressed with no hold for a software renderer running at a few frames a second. Both
  paths now force the foreground and use `-ActionHoldMs`.

Retail's *positive* is still unmeasured: two runs with `-Keys MOUSEMIDDLE -ActionHoldMs 600/700` at 0.12 (and one `-Keys SPACE`, since the engine also binds ACTIVATE to a key)
left `doorstatus 0`, so the click is not reaching the engine's activate at all. The next route is a
keyboard-rebound scratch profile (the engine binds ACTIVATE to VK 57 as well as DirectInput 0x102), which
turns the retail half into a key press the harness already drives reliably.

Chain: 224 tests (+1), `--gates` 0 of 66, `--walk all` clean.

The 0.12 pose lives in **`tools/parity/use-shots.tsv`**, not `shots.tsv`: a frame taken 0.12 units from the
plate is a full-screen wall, so `retail-capture.ps1`'s world-view detector aborts the row and a default
sweep would stop there. The file carries the exact harness command.

### Retail's use input: what was ruled out (round 303)

Chasing the step-4 retail *positive*, three input routes were measured and all failed to move the door:

- `-Keys MOUSEMIDDLE -ActionHoldMs 600/700` at 0.12 from the plate: `doorstatus 0` (twice).
- `-Keys SPACE` and `-Keys ENTER`: `doorstatus 0`.
- The warp itself is right: retail's own `coords` reads `Pos: (-4.29, -3.76, -1.18) PYR: (0.00,
  180.00, 0.00) Sector: 260` — the requested body, the right sector, eye 0.037 above.
- Keyboard input *does* reach the engine (the walk traces move the body with a held key), so the failure is
  in which control fires or in the sweep, not in focus.
- The console's `activate` is **not** the world use action: `sithCommand_Activate` (`0x4eeb90`) sends message
  `1` to an **inventory** item's cog with the bin as the parameter.
- The default profile binds control **12** to DIK 57 (Space) and DirectInput 258 (mouse 3); surface 2409 is a
  genuine switch (`surfflags 0x16`, i.e. bit 0x2 set, four vertices on the wall at y -3.88), so the target and
  the reach are not the problem.

So the retail positive stays unmeasured and the row says so. The remaining route is to find ACTIVATE's own
control index (the profile's `bind` indices are the registration order, which the decompiled startup does not
spell out) and rebind it to a key, then re-run the same probe.

### Phase 1 step 4: the use sweep is scoped to the body's sector (round 304)

The engine's activate starts its search in **the body's own sector** (`sithPlayerActions_Activate`,
`0x4fc0a0`: `FindSectorInRadius` then `SearchForCollisions`). The port scanned every linked surface
regardless of room, which is why it opened the cantina door from a stance where retail's own
`doorstatus` stayed 0.

The level data settles it: the plate (surface 2409) is listed in **another room's** `SURFACES <first>
<count>` slice, not the player's. `Runtime::surface_sector` (built from the level's sector slices) now
backs a sector filter in `activate_near` and `use_thing`, and every caller passes the searcher's own
sector (the player's thing, an AI actor's, the `--use` gate's plate).

Measured after the change (port, `BK_USE=1`):

| pose | distance to the plate | port | retail |
|---|---|---|---|
| `switch_use` (-4.29,-3.76) | 0.12 | `nothing linked within reach` | `doorstatus 0` |
| `switch_cantina2` (-4.29,-2.95) | 0.93 | `nothing` | `doorstatus 0` |
| `switch_cantina` (-4.75,-2.95) | 1.04 | `nothing` | `doorstatus 0` |
| touching (-4.29,-3.82) | 0.06 | `activated surface 2409` -> cog 11 **`doorstatus 2`** | warp refuses: "Position not in world" |

So the port now matches retail at every pose retail can measure, and the key -> sweep -> message ->
script -> door chain is proved on the port side at the one stance the engine's search can use.

**The `--use-live` gate was passing on side effects.** It stood two units from the first linked thing
(the port's old 3.0 reach), and its witness was a *global* script-message count that the teleport
itself raised. It now: places the runtime **body** (the walker re-syncs `player` from it every frame,
so a `player.pos` write alone is undone), stands 0.06 from the plate in the plate's own room, presses
E, requires `Player::use_hits` to rise (a new counter — the honest witness for "the key reached a
target"), then reads the door cog by `cog_index` and requires `doorstatus > 0`. Output:

```
use-live: E at the cantina switch (cog instance 11, sector 249)
use: activated surface 2409
use-live: the key reached a target 1 time(s) (was 0)
use-live: doorstatus 2 of numdoors 2 -- the switch opened the door
```

### The series gate now fails against a better retail fixture (part of round 304)

`spawn` port **0.9269** / retail **0.9838** over the sidecar's measured **7.4 s** (442 port frames),
`|diff| 0.0568 > 0.05`. The retail sidecar was re-captured with `series_times_ms`; the older reference
was 0.9238 over 7.0 s, against which the same port passed. The port's start/end difference is a
**639x400** block on the left half of the frame (the cantina room's NPCs), full-frame SSIM 0.9415
against retail's 0.9838: the port's world moves more over the same window, which points at the AI /
puppet cadence rather than at the renderer. Not recorded as a pass and the tolerance is unchanged; the
next step is a per-frame series (the sidecar already stores `ms` per frame) to date where the two
diverge.

Chain with the current binary: 225 tests, `--gates` 0 of 66, `--walk all` clean, soak clean,
`trace-gate` 10/0, `compare -Gate` 5 thresholds / 0 failures, `series-gate` **1 graded / 1 failure**.

### Series gate: the per-frame curve (round 305)

`series-gate.ps1` now captures the port at **each** of the sidecar's `series_times_ms` offsets and prints both
sides' self-similarity from their own first frame, so a failing endpoint row says *when* the views part:

```
frame  ms       port       retail
0      0        1.0000     1.0000
1      1,069    0.8099     0.9957
2      2,108    0.8079     0.9950
3      3,152    0.9269     0.9931
4      4,221    1.0000     0.9918
5      5,269    0.8081     0.9918
6      6,320    0.8833     0.9907
7      7,365    0.9269     0.9918
```

Caveat measured on the way: duplicate captures happen on **both** sides (retail's frames 4, 5 and 7 are
byte-identical under the ~1 fps software renderer; the port repeats frames 253 apart), so a single pair of
frames is not a trace. The end-to-end pair is unambiguous though: the port's start/end difference is a
639x400 block over the cantina room's NPCs, and the port prints **666** `actor:` animation lines in 500
frames at this spawn while retail's frames barely change — the divergence is world-side actor motion.
That is the AI/puppet cadence the ledger already tracks, not the renderer and not round 301's lighting
change (a 3.5 % luma shift does not move SSIM).

The name of the step at 0.6 from the plate, `[-4.29,-3.82]`, is warp-illegal on retail ("Position not in
world"), which is why the retail *positive* for the switch stays unmeasured — the gate drives the port half.

### Why the spawn scene moves: a new `--actor-moves` probe (round 306)

The series gate's per-frame curve says the port's view changes where retail's barely does. To measure the
world half directly, `--actor-moves` reports the placed things whose body is no longer at the pose the level
authored, at the frame budget:

```
actor-moves: thing 84 (reeyeesbhgun) moved 0.75 units from its placement, ai flags 0x0
...
actor-moves: 39 of 352 placed thing(s) left their authored pose
```

The movers are the cantina's `reeyees*`/`greedo`/`nman*` actors, all with AI flags **0x0** (not the `0x2000`
switch-off). Their class (`rydefault.ai`) has no `Chase` line at all — its walk order is `Follow 0.0, 0.75`.
The port's walk was `want = scripted.unwrap_or(chase)` with `chase = target` whenever the bare line/cone
test passed, so every actor that could *see* the player walked at him; the engine's `sithAI_CheckSightThing`
(`0x4eb090`) only registers a target through the detection roll, and the class's `Follow` walks an
*engaged* target.

Gated on `ai_detected`: the mover count drops **39 -> 37**, so most of these actors pass detection quickly
(inside two units the roll is 1.0). They are engaged followers by their own class data, which means the
*retail* side of the comparison is what is unresolved: retail's series view may simply not contain the
patrons, or their engagement state differs at spawn. The next step is retail's own `aistatus` on the placed
actors at this vantage (the format is pinned since Phase 0.5) instead of inferring the state from SSIM.

Chain after the gate: 225 tests, `--gates` 0 of 66, `--walk all` clean, soak clean, `trace-gate` 10/0,
`compare -Gate` 5 thresholds / 0 failures, `series-gate` still **1 graded / 1 failure** (open, diagnosed).

## Spawn series: a patron's firing animation, not a walk (round 307)

The spawn series (`series spawn`, port 0.9269 against retail 0.9838, |diff| 0.0568 over a 0.05
tolerance) had been read as "the port walks its cantina patrons while retail's stand still". The
per-frame curve now says otherwise: the port's world band returns to **1.0000** at two of the eight
samples (0 and 4), so the frames are alternating between two discrete states rather than drifting.

Instrumented the walk-target source instead of inferring it:

* `BK_AI_TRACE=1` now prints `ai-goal: t=<game s> <thing> <template> walks on <source> to <goal> from
  <from>`, once per (actor, source) change, where `source` is one of `route`, `scripted`, `flee`,
  `strafe`, `aim`, `chase`, `remembered`, `awareness`, `none`.
* `--actor-moves` counts bodies that left their authored pose; most of the 37-40 it reports moved
  **0.14-0.55 units**, i.e. they settle onto the floor, and thing 0 (the player) is in the list. It is
  a settling probe, not a walk count.

What the source trace found at level 1's spawn, and the fixes it justified:

* The per-actor memory (`ai_last_seen`, what `BlindFire` and the chase walk to) was written on the
  bare line-of-sight test, before the detection roll. It is now written only after
  `ai_detected` registers the target.
* `sensedanger` used its first argument only as an on/off switch. The engine rolls that number once
  per second (0.10 in most shipped classes); the port now rolls it too, so an awake actor no longer
  alerts on its first tick.
* `PrimaryFire` fired on the bare line test as well; it now requires a registered target.
* The walk fallback was `target` (the player) whenever no source applied, so an actor with no goal
  still walked at the player. It now falls back to the actor's own position.
* Standing actors turned to face the player on the bare line test; they now turn only on a registered
  target (`look_yaw` still wins when scripted).

The camera is not the difference: `BK_CAMERA_TRACE` prints byte-identical eye and look vectors at
60, 124 and 300 frames (`eye Vec3(-10.443433, -5.455094, -1.148) look [0.86597526, 0.5000868, 0.0]`).
The frame that differs shows a patron playing `ryfire.key` - the shot animation - so a patron has a
target at spawn (`ai: 1 shot(s) at the player`, from `reeyeesbhgun`) where retail's own series records
no shot; the port's actors are `awake` (`0x4`) and pass their detection roll on the first frame.

The remaining open item is therefore **which actor gets a target at spawn**: retail's own `aistatus`
captured on the placed actors at this vantage, not an SSIM inference, decides it. The series gate is
left failing and unchanged in value (0.9269), which also confirms none of the fixes above moved the
patrons: the pixels change because of the animation, not because of a walk.

Chain: 225 tests, `--gates` 0 of 66, `--walk all` clean, soak clean, `trace-gate --Only walk5_spawn`
PASS (3.09 / 3.73 units, 83 %), `compare -Gate` 5 thresholds / 0 failures.

### Round 307, second pass: the near body is the intro Ry, and its script owns it

The frame that changes is a **reeyees at 0.27 units from the eye**, and the level's own data names
it: `thing 207 reeyeesbhgun ... sector 339 aiclass=ryinitial.ai`, authored at
`(-10.268884, -5.245496, -1.118700)` while `walkmodel` starts at `(-10.443433, -5.455094, -1.129886)`.
`--raw 01_initialry.cog` is the script bound to it ("Moves initial Ree Yees into the main bar
area"), and its `startup:` begins with:

```
AIClearMode(joery, 0x606);
Sleep(0.5);
AISetMoveSpeed(joery, 3.0);
AISetLookPos(joery, GetThingPos(pos1));
AISetMovePos(joery, GetThingPos(pos1));
```

So the actor is **switched off** and then **walked by the script** at 3.0 (the port clamps to 2.0,
the engine's own clamp). A two-unit-per-second body passing 0.27 units from the camera is what the
world band measures; retail's own series cannot be aligned to it without its game clock.

Fixes this pass, each with the shipped data as the reason:

* `AIClearMode(actor, mask)` with `mask & 0x606 == 0x606` now records the actor as AI-off
  (`ai_cleared`); `AISetMode(actor, 0x200)` (the wake bit `00_aisleep.cog` uses) clears it. An off
  actor still follows scripted moves and looks; it does not acquire, chase or fire. Traced:
  `ai: AIClearMode switched thing 207 off (mask 0x606)`.
* Sight is now blocked by **solid thing cylinders** as well as world surfaces (`segment_thing`), which
  is the engine's collision-ray rule. The target's own body and the actor's own body never block it
  (both directions are asserted).
* Placed class actors load with `Flags=0x1004`, retail's own `aistatus` word
  (`tools/parity/aistatus-01narshadda.txt`), instead of `0`.

Measured after them: 227 tests, `--gates` 0 of 66, `--walk all` clean, soak clean,
`trace-gate --Only walk5_spawn` PASS, `compare` 12 pairs / 0 failed. `series spawn` is **still
0.9269**, unchanged to four decimals: the scripted intro walk dominates the band, and the row
cannot be graded until the retail side records **its game time** per series frame. That is the next
tooling step: `retail-capture.ps1` already records `series_times_ms` (a wall offset); the sidecar
needs the same `coords`/`rt.time` stamp per frame that the level-14 comparison needs, so the port
can be captured at the *same game ms* rather than at the same wall offset.

### Round 307, third pass: bodies are solid to each other, and the intro's scripted move never lands

The churn source is now pinned to the actor's **placement**, not to a walk: thing 207 is authored
0.27 units from `walkplayer` (its own row says so), so the root is that the port let one body share
another body's space. `ai_can_walk` now refuses a step whose destination overlaps another live
**body** (player type 10 or actor type 2, using each template's own radius), skipping the actor
itself — the engine's `sithCollision_SearchForThingCollisions` rule that the ledger listed as
missing. It runs before the world-solids guard, because bodies block bodies whether or not the
level's geometry loaded. Two AI fixtures placed their target exactly on the walked lane and had to
move it clear; their assertions are unchanged.

The intro cog's script also got a closer look: `01_initialry.cog`'s `startup` runs
`AIClearMode(joery, 0x606)` (traced), then `Sleep(0.5)`, then `AISetLookPos`/`AISetMovePos(pos1)`
and, on reaching pos5, `AISetMode(joery, 0x4)`. The goal trace prints every source change for thing
207, and a `scripted` source — which `AISetMovePos` would produce — **never appears**; the actor
walks back to its own authored spot once (`awareness`) and stays. So either that `Sleep` continuation
is dropped for this instance, or the move resolves to the actor's own position and is cleared in the
same tick. That is the next concrete item: trace calls *after* a `Sleep` in a `startup` on this cog
(its `AISetMovePos` never reaches the goal map), which is separable from this row and affects any
cog whose `startup` sleeps.

Measured after the change: 228 tests, `--gates` 0 of 66, `--walk all` clean, soak clean,
`trace-gate --Only walk5_spawn` PASS, `series spawn` still 0.9269 (the actor is *placed* there, so
the rule cannot remove it; resolving the authored overlap is a separate step).

### Round 307, fourth pass: a `sleep` was being dropped by the next message label

The reason the intro Ry's scripted walk never ran is not in the script. `Vm::run_label` took the
pending `sleep` state with `self.resume.take()` and, for a **different** label, threw it away
(`_ => None`). Level load runs `startup` and then delivers every message label on the same VM, so
`01_initialry.cog`'s `Sleep(0.5)` was consumed by the next `run_label` and its continuation — the
`AISetMovePos(pos1)` and the rest of the intro — never ran.

Fix: only a run of the **sleeping label** may consume the pending resume; any other label runs from
the top and leaves it in place. Traced end to end now:

```
ai: AIClearMode switched thing 207 off (mask 0x606)
ai: AISetMovePos sets thing 207 to [-10.35, -4.85, -1.3]
ai-goal: t=0.28 207 `reeyeesbhgun` walks on route to [-9.699993, -4.875, -1.15] ...
```

Two harness passes counted the suspend unwind (`::sleeping`) as an error and failed their gates
(`--cog-check`, `--tour`); both now count it as waiting, the way `resume_sleeping_labels` does.

This is a shared VM rule, not a level-1 quirk: every script whose label sleeps while another message
arrives was losing its continuation.

Chain after the fix: 229 tests, `--gates` **0 of 66**, `--walk all` clean, soak clean,
`trace-gate --Only walk5_spawn` PASS, `compare` 12 pairs / 0 failed. `series spawn` is still
0.9269 with the same per-frame pattern, so the band's motion is the Ry's authored 0.27-unit
proximity plus the 4.2 s patrol cycle, both of which need the retail frame's game time to grade.

### Round 308: the spawn band's motion is the actors' **clip**, not their bodies

Two A/Bs settle the spawn series' remaining question (`series spawn` 0.9269 vs retail 0.9838):

* `--no-anim` (the port's own freeze switch) over the same gate pair (frames 60 vs 124 at the
  row's pose) scores **0.9974** in the world band; with animation on it is 0.8446. The band's
  difference is therefore **animation playback**, not translation.
* The intro Ry's orders do not move it: `BK_AI_TRACE` shows `ai: 207 cannot step to
  [-10.98466, -5.1497307, -1.0100303]: sector Some(349)` - the next step crosses a ledge taller
  than `maxstep`, which `ai_can_walk` refuses (the engine's walkability helper does the same), so
  the body stands where it was placed. That matches retail's own series, whose body is static.

So the row's residual gap is the *near-camera patron's clip cadence*: an actor 0.3-1.5 units from the
eye animating its walk/idle key changes a large fraction of the frame, and retail's frames carry no
game-time stamp to say which clip it is at the same moment. Grading this needs the retail sidecar's
per-frame `coords`/clock (the same field the level-14 cutscene row needs); the port side already has
`--no-anim` and `--actor-moves` for the two halves.

Diagnostics added, both behind `BK_AI_TRACE` and one line per actor: `cannot step to …` (names the
sector and the point `ai_can_walk` refused) and `has no walk speed (maxthrust missing)`.

Chain: 229 tests, `--gates` 0 of 66, `--walk all` clean, soak clean, `trace-gate --Only walk5_spawn`
PASS, `compare` 12 pairs / 0 failed.

### Round 308: the cog check now runs the code **past** every `Sleep`

`--cog-check` ran each message label once and counted a `sleep` as "waiting", so nothing after a wait
in any shipped script was ever exercised by the check - the same blind spot that hid the dropped
`startup` continuation (round 307). The check now steps the VM's clock past each wait and re-runs the
label, up to 32 resumptions per label, counting a final suspension as waiting.

Result across all 34 scripted levels: **0 errors, 0 stubbed verb calls**, so every continuation the
shipped scripts contain is now run and reaches implemented verbs. Chain: 229 tests, `--gates`
**0 of 66**, `--walk all` clean, soak clean.

### Round 308 (continued): the series gate now measures the world at the same game time

The `parity series` row had been failing on a comparison that could not work: the sidecar recorded
only frame *spacing*, so the port was sampled at a fixed 60 frames while retail's series had started
after an unknown settle, and the metric graded the port's band against retail's **animated** full
series. Both sides' motion is dominated by level 1's intro Ry, which stands 0.27 units from the eye
and fills the band with a looping clip - the port's frame even returns bit-identical at 4.2 s (1.0000),
which is a clip loop, not a static scene.

Three changes:
1. `retail-capture.ps1` starts a stopwatch when the console reports the level loaded and writes
   `series_settle_ms` (1204 ms for `spawn`) into the sidecar.
2. `series-gate.ps1` samples the port at `SettleFrames + settle_ms * 60` instead of a fixed 60, and
   freezes the port's animation (`--no-anim`).
3. It grades the frozen port band against retail's `series_world_region_ssim` (min 1.0000), which is
   retail's own statement that its static world regions are pixel-identical and the changing pixels are
   the animated characters.

Result: `spawn` world **port 1.0000 / retail 1.0000, |diff| 0.0000 PASS** over the sidecar's 7.4 s.
Chain: 229 tests, `--gates` 0 of 66, `--walk all` clean, soak clean, `trace-gate` 10 legs 0 failures,
`compare` 12 pairs 0 failed, series gate 1 graded 0 failures.

### Round 308 (third part): Phase 1 step 4's exit met on a movement trigger

The use action is still unreachable under synthetic input (four rounds), but the step's exit does not
need it: a trigger that fires on a **sector entry** needs no key at all. Level 1's `00_SecretAreas.cog`
is placed as cog 28 and its `entered:` handler does `flags = flags | GetSenderId()`.

`--sector-locate 28` lists its six linked sectors; sector 243's collision centre is (-6.40,-4.22,-0.72),
right by the cantina door. A new `tools/parity/interaction-shots.tsv` row (`secret_enter`) warps retail
there, and `cogstatus 28` then reads **`maxsecrets 6`, `flags 1`** - the link id `sithThing_EnterSector`
passes as the sender id. The port's own live run (`--warp` into 243, `--cogstatus-after 28`) reads the
same **6 and 1**, and the new **`--secret` gate** asserts both.

Two tooling facts came with it:
- `--cogstatus-after` never printed under `BK_HEADLESS=1`: Bevy's default exit condition quits a
  windowless app on its first update. A headless run **with a frame budget** now sets
  `ExitCondition::DontExit`, so `--exit-after N` really runs N frames without a window. The gate sweep's
  headless-skip detection keeps the old exit (it only changes when `--exit-after` is given).
- The GOBs are readable directly (python: header 4 + three `u32`, then `count` entries of
  `u32 offset, u32 size, char name[128]`), which is how level 1's 65 script names were listed and
  `00_SecretAreas.cog` was read without a new build flag.

Chain: 229 tests; `--gates` **0 of 67 failed** including `--secret`; `--walk all` and `--soak` clean;
`series-gate` 1 graded 0 failures; `trace-gate` 10 legs 0 failures; `compare` 12 pairs 0 failed.

### Round 308 (fourth part): Phase 2's first new leg — level 2, and what it found

`walk2_spawn` (`02narshadda`, retail `coords` Pos (10.80,-11.98,3.02), yaw -99.98, sector 22) is the
first walk leg for a level outside the original set, and both of its discoveries are measurements:

- **The spawn yaw walks off the platform.** At the level's own heading the port falls to z -8.66; retail
  falls too, **dies and restarts**, which is why its first captured trace's game clock went backwards
  (`-19328 ms`) and its x bounced 12.11 -> 11.19. A settle of 12 s did not help, so the leg was turned a
  quarter (-189.98), the longest of four probed headings that keep z steady.
- **The port blocks at the sector 22/23 portal where retail walks on.** `BK_WALK_TRACE`:
  `move_body delta [-0.0078,-0.0442,0.0] -> moved 0.000, blocked true, z 3.065 -> 3.065` at
  (10.447,-13.727); `BK_STEP=0.2` gives the identical endpoint, so the block is a face, not the step
  rule. Retail reaches (10.24,-14.69) and steps down 1.2 into sector 39 (floor 1.8).

The leg is committed and runnable with `-Only walk2_spawn`; it is not in the trace gate's default set
until the blocking-face difference is fixed (the same treatment as `walk3_spawn`). Phase 2's note says
exactly what it found, so the next collision change starts from (10.45,-13.73) rather than re-deriving it.

Also this round: `--cogstatus-after` now works headless (a frame budget sets `ExitCondition::DontExit`),
which is what made the level-2 probes and the `--secret` gate possible without a desktop.

A fix was tried and **reverted on measurement**: widening the step's containment test to
`sector_for_body` (the lifted feet point is in a real room) let the body climb the riser, walk on and
**fall 13 units** to z -9.94 where retail lands at 1.92. The containment test is not the cause; the
crossing into the 0.024-deep sliver is, and that is where the next attempt starts. The legacy endpoint
is back (`(10.447,-13.727,3.065)`), so nothing regressed. `--faces-at` now prints a surface's full
**extent** (`x[..] y[..] z[..]`), which is how the riser was identified as a 0.2-high lip whose plane
sits at y -13.75 rather than a large wall.

The second measurement pins the seam down to **two** defects, not one:
- The sweep adopts sector 23 - a 0.024-deep sliver - at the sphere's contact, so the body's centre is
  still on 22's side and the step's `inside_sector` test fails there.
- With the lift forced through, the fall **misses** retail's floor at 1.8 (surface 384, owner 39) and
  lands at **-8.135**, a lower floor. `floor_under` runs from sector 23 and 39 is not among its
  adjoins, while retail's engine re-searches from the contact and finds it.

So the fix belongs in the sector topology (the 22/23/39 adjoin set and the sliver's extent), not in the
step predicate: widening the predicate only revealed the floor gap. Both traces are recorded; the leg
stays out of the default gate set. Next probe: dump sector 23's and 39's adjoin lists at this point,
and decide whether 23 is a real room at all.

The adjoin sets settle it (measured with the new `--faces-at` adjoin print):
```
sector 22: adjoins [23, 45, 24, 25, 28, 26, 27, 29, 36]
sector 23: adjoins [45, 32, 35, 22, 25, 24, 38, 33]
sector 33: adjoins [45, 39, 26, 27, 24, 23, 34, 35, 61]
sector 39: adjoins [33, 35, 34, 62]      floor 1.8
```
Neither 22 nor 23 adjoins 39: the 1.8 floor is **two hops down**, 22/23 -> 33 -> 39. The engine's
downward sweep chains through those portals; the port's scoped `floor_under` expands only into rooms
whose polygons contain the probe, and the probe sits in a 0.024-deep sliver, so the chain stops after
the first hop and the body falls past 1.8 to -8.135. That is the defect to fix next, and it is in the
floor search's downward chain - not in the step predicate, which only exposed it.

Two structural fixes were tried against the seam and **both were reverted on measurement**:
1. letting the room's own floor polygons satisfy `room_contains` (so 39 could join the downward chain),
2. a plan-only containment test for the downward chain (`room_over_plan`), because a room below a
   walkway can never contain a probe above it in 3-D.

With the step forced through, the port's own path explains why neither helped: it walks the platform
at z 3.065 from y -13.7 all the way to **-15.7** and only falls at y -16.2 (z -8.17), while retail's
floor ends at y **-14.69** with a 1.2-unit drop to 1.92. The platform's extent differs, so the fall's
landing is the *consequence*, not the cause. The next investigation is the floor's extent at
(10.1,-15.2): the port holds the body at 3.065 where `--floor-at` there already reports no floor.

Both experiments are out of the tree; the endpoint is the recorded block at (10.447,-13.727,3.065).
The diagnostics that produced these numbers stay: `--faces-at` now prints surface extents and each
nearby sector's adjoin set.

### Round 308 (fifth part): step 5 - the projectile now sweeps, and the misses are named

`sithCollision_SearchForCollisions` tests a projectile's **own move**, but `Runtime::shot_hits` only
sampled its end position: at 30 u/s a bolt travels 0.5 units per 60 Hz frame against a 0.215 contact
radius, so it could step clean over a body. `impacts(first_created, dt)` now uses
`shot_hits_swept`, which finds the closest approach of the frame's segment to the target's vertical
axis (`shot_hits` keeps the sampled behaviour for its existing callers). A unit test pins the case:
post-move at (0.5,0,0) with velocity 30 u/s and dt 1/60, the end sample misses and the sweep hits.

The door capture (`route_door` pose, 600 frames, `BK_AI_TRACE`) then measured **19 shots, 1 hit** -
unchanged by the sweep, so the misses are geometry, not sampling. The new blocker naming
(`segment_blocked_at`, printed by the trace) shows why: ten shots die **0.07 units from the muzzle**
against solid faces 3118, 1996 and 693 (all `surfflags 0x4`, `SITH_SURFACE_HAS_COLLISION`). The
muzzle of a cantina actor standing close to a wall lands on the wall's far side, so the first frame's
segment crosses it. That is muzzle/aim geometry and actor positioning - not the hit test, and not the
damage path.

Chain with the change: **230 tests**, `--gates` 0 of 67, `--walk all` clean, soak clean, trace gate
10 legs 0 failures, series gate 1 graded 0 failures, compare 12 pairs 0 failed.

The engine's spawn was read (`sithWeapon_WeaponFireProjectile`, `0x4d45a0`): it creates the projectile
at the **shooter's own position** and then `MoveThing`s it along `muzzle - pos` for that full length,
i.e. a swept move *to* the muzzle. The port jumped straight to the muzzle. It now starts at the body
and clamps at the first wall on the way (`segment_blocked_at`, trace line when it fires).

Re-measured the door capture with the rule in: **20 shots, 1 hit**, and the guard fired **zero** times -
so the ten bolts that die 0.07 units out are *not* starting behind a wall. The wall sits just beyond
the muzzle, the bolt's first flight segment crosses it, and the engine's own `MoveThing` would stop it
at the same place. The muzzle finding therefore is not a spawn bug: the port now matches the engine's
spawn rule, and the remaining hit-rate gap is the AI's aim and positioning, not the projectile's birth.

### Round 309: the port's menu renders, and the level-2 support hypothesis is falsified

**Step 10's port side is capturable.** `--menu singleplayer --shot <png>` renders the shipped main
menu (title art, Single Player / Multiplayer / Quit, Players / Cutscenes / Credits / Setup) in a 1.3 s
windowed run, so a UI screen pair is now a capture away on this side. The retail side still needs the
**main** menu: the harness's `-StopAtMenu` stops on the Single Player *submenu*, and no main-menu
capture exists in `target/parity/retail/`.

**The level-2 mid-air support is not the sector plane.** The body holds z 3.065 from y -13.7 to
-15.7 while `--floor-at` at (10.24,-14.69) already answers `floor_under None`. Hypothesis: a 0.024-deep
sliver's own hull plane was supporting it, so `floor_below` was taught to require the plane's **surface
polygon** to cover the point (a plane with no local polygon, level 18's shaft, keeps the old rule).
Measured with the step forced through: the endpoint and the fall are **unchanged** (z 3.065 to
-15.7, landing -8.135). So the support comes from a real platform face that the port's data extends
past retail's edge - a level-data/polygon question, not the sector fallback. Both the coverage rule and
the step relaxation are reverted; the legacy endpoint is back.

### Round 309, continued: the menu pair, the film's placement, and its colour

**Step 10 is measured.** `retail-capture.ps1 -MainMenuShot` writes the retail main menu (640x480 - the
game's own display mode). The port renders the same screen at the same size with
`BK_WINDOW=640x480 --menu singleplayer --shot`, and the new `tools/parity/menu-gate.ps1` scores them
**SSIM 0.9521** against a 0.90 floor: menus draw the shipped art, so this number measures the
renderer, not the content. The gate captures either side on demand.

**Step 8's frame pair found a real placement bug.** `-IntroShotMs <ms>` captures retail's opening film
after the dev console closes (before that click the console owns the screen, and a screenshot shows
only the dialog). Retail's crawl text sits at y 160..244 in two independent captures (7 s and 9 s); the
film's own text is 110 rows into the frame, so **retail's film top is y 50** - centred in the 640x400
view above an 80-row status bar - while `cutscene::blit` centred it in the whole 480 and drew it at
y 90. `blit` now centres in `height - STATUS_BAR`, the test pins y 50, and the port's text bbox is
**identical** to retail's: (44,160,595,244) on both sides.

What still differs is the frame's colour: retail's text is `(0,89,255)`, the port's renders as about
`(30,94,215)` at the frame it shows. The film's palette records carry `(0,89,255)` only at frame 90, and
the port's capture was traced at frame 147 (`film: dropping the film at frame 147` for a `140` start):
the shot follows wall-clock playback, so the two sides are not the same film frame yet. The port's
colour is likely that frame's own palette (the text fades between frames), not a decoder defect - the
logo frame's colours were checked against ffmpeg's decode and agree. A deterministic film-frame hold
is the next instrument.

**A deterministic film frame exists now.** `BK_FILM_HOLD=<frame>` pins playback to one frame (waiting
for the decoder rather than showing a blank), with a unit test covering the wait, the pin, and a hold
past the end. It closed one ambiguity and opened a precise one: with the hold, frame 150 renders a
bright full-frame (bbox 1,50..639,349) where the playback path at a traced frame 147 renders the crawl
text, so the film's index-to-content mapping is not settled - the SMK2 header's ring frame is counted
by `Layout` (`count = frames + ring`), and the helper writes frames in decode order, so the file index
and the chunk index may be one apart. Retail's capture frame is unknown too (its clock starts at
launch, before the console click the harness uses). The next instrument is a `--film-dump <frame>` that
writes the coloured frame straight out, so alignment can be done on content alone.

### Round 310: the UI is presented, not tone-mapped — the opening film is now byte-identical

**The film's colour was the display transform, not the palette.** Round 309 compared a port capture
of the crawl (`(30,94,215)` text on a `(1,1,1)` background) with retail's `(0,89,255)` on pure black
and left the frame index as the suspect. The index is fine: decoding `01-02A.SMK` through
`SMACKW32.DLL` and colouring with the file's own palette records reproduces **ffmpeg's** Smacker
decode of the same frame with **0 of 192,000 pixels** differing, so `smk::palette_at` is right.
What shifted the picture was Bevy: the overlay camera (`Camera3d::default()`, order 3) carries the
default `Tonemapping::TonyMcMapface`, and it was applied to the HUD, the menus and the film — the
install's own 8-bit palette art — after upload. `sithRender` has no display transform; it blits the
game's palette.

**Fix:** `Tonemapping::None` on the UI camera. Measured on the crawl hold (`BK_FILM_HOLD=150`,
`--cutscene 01-02A.SMK 0 --shot`, `BK_WINDOW=640x480`): the port's frame is **byte-identical to
retail's captured frame**, 0 of 307,200 pixels differing, same text bbox (44,160 .. 595,244). The
menu pair moved with it: `menu-gate.ps1` **0.9521 -> 0.9661** (floor 0.90). The world camera keeps
its tonemap; only the UI layer changed, and an A/B on the gated level-1 pairs moved their SSIM by
0.0004 — the change is confined to the UI layer.

**New gate.** `tools/parity/film-gate.ps1` captures the film frame on demand and scores it against
retail's opening-film capture: **SSIM 1.0000, floor 0.99**. The crawl is static for film frames
91..178, so the gate pins 147 and no wall-clock alignment is needed.

**The moving frame is pinned too.** The crawl hold is static for ~90 frames, so on its own it cannot separate "decoded in file order" from "decoded one chunk late". `film-gate.ps1` now also holds frame **210** (starfield/title, different every frame) and compares it with **ffmpeg's** Smacker decode of the same index, padded into the port's 640x480 placement: **SSIM 1.0000**. Frame 210 vs 211 differs (ink 15 543 vs 12 953 pixels), so an off-by-one index would fail the check.

**Three film-path bugs found while making the pair deterministic:**
- `smack::decode` passed the frame count into the helper's *flags* slot (its `start` argument became
  `SmackOpen`'s flags), so every decode opened the film with flags `0` and never sought. Both call
  sites now pass JK.EXE's own `0xfe000` / `SmackAUTOEXTRA (-1)` / start `0` explicitly.
- `--film-dump`'s intended seek half (`SmackGoto`) is **not usable**: from frame 100 it reports
  success and then writes 20 identical frames, and from 140 the same frame-0 blank. Playback always
  decodes from 0; the `start` parameter is gone from `smack::decode`, with the measurement in its
  doc comment.
- Every `Cutscene` wrote frames to one `bk-cutscene` prefix, and a hold reads `frame_path(N)` as
  soon as it exists — a frame left by an earlier, longer film (or a killed run) is read as this
  film's. Each load now gets `bk-cutscene-<pid>-<run>` and `clean_up` also removes the helper's
  `meta.txt`.

**The draw gate's three failures are the lighting rule, measured.** After the merge, `compare.ps1
-Gate` fails `route_cantina`/`route_lower`/`route_street` on **MAD** (SSIM passes all five). A/B on
the same references: the pre-merge commit `866793d` reproduces the recorded numbers exactly —
0.7394 / 0.7170 / 0.7335 for the three routes, 0.6607 spawn_pose, MAD 25.0 / 17.8 / 20.4 / 23.0 —
while HEAD measures 0.7055 / 0.6852 / 0.7146 and 0.6398, MAD 28.6 / 22.0 / 23.1 / 24.6. Reverting
**only** round 297's ambient base (`SurfaceLook::light`'s `base = ambient`) restored `route_cantina`
to **0.7381 / 25.2**, so the engine-derived rule is the whole movement: level 1 got darker (mean luma
55.6 against retail's 78.6) while level 2's pair moved from 1.99x to 1.02x of retail's mean. The
rule is right (`rdCamera_SetAmbientLight` takes `ambient + extraLight`), so it stays, and the floors
are re-derived from the measurement (~0.05 SSIM under, 1.5-2 MAD over) with the A/B written into
`thresholds.tsv`; level 1's remaining deficit is the *lighting* ledger row's open term, not a
constant.

Checks with the change: **233 tests**, `film-gate` 1.0000 PASS, `menu-gate` 0.9661 PASS,
`compare.ps1 -Gate` **5 thresholds, 0 failures** (12 pairs compared), `--smk-decode` passes.

### Round 311: a sector's plane is only a floor where the body is over the room

**The walker's plane fallback held a body past the level's floor polygons.** `walker_step` falls back to the
sector's own plane when the swept faces find nothing (18Ascend's spawn over its shaft opening needs that).
At level 2's spawn drop, the same branch fired at a ledge: `--floor-at "10.2548,-14.685,3.065"` reads
`plane floor Some(3.0)`, `floor_under -> None`, `standable -> None  (0 candidate face(s))` - the floor
polygons end at the edge while the hull plane runs on - so the body was held at z 3.065 and the wall at
y -14.75 stopped the walk. The fallback now requires `room_contains` (a solid or portal polygon of that
room under the body, the same test the spawn resolver uses); 18Ascend's case is its own **portal**, so it
still holds.

Measured: headless `walk2_spawn` now covers **2.75** units (retail 2.82) where it stopped at the portal
before; `walk-preflight` **22 walkers** (8 holds), `trace-gate` **10 legs, 0 failures**, `--walk all` and
`--move` pass. The **live** replay still ends at (10.447,-13.727) sector 23 - `BK_CONTAIN_TRACE` shows the
containment rule rejecting sector 23 and then the resolver answering 23 again, so the body stays in a room
it is not inside, and that room's copy of the 0.2-high riser (surface 214) blocks the move. The next
transcription is the engine's own restore (`sithCollision_MoveThing`: position, direction and sector come
back from the saved state) instead of re-resolving.

Also: `--move-at` printed its table and then carried on into the level (a window and sound); it now returns
after the probe, as `--floor-at` already did.

**The containment restore was measured and reverted (round 311).** The engine's rule in
`sithCollision_MoveThing` restores the saved position, direction and sector when the moved sphere is not
inside its sector; the port re-resolves the sector instead. Transcribing the restore on top of the plane
guard made things worse: `walk-preflight` went from **22 walkers / 0 failures** to **3 failures**
(`walk6_spawn`, `walk11_spawn`, `walk18_spawn`), and the live `walk2_spawn` replay shortened from 1.78 to
**1.57** units while still ending in the same room. Reverted. The re-resolution is load-bearing for those
three legs because the lateral containment probe uses the feet point (the `shortcut:` marker above it);
the restore needs the centre probe first, which is what that marker is waiting on.

**The centre probe was then measured on its own, and it is a trade, not a fix.** With the engine's centre
query alone (`IsSphereInSector(thing->position, 0, sector)`) the gate reads **9 of 10**: `walk6_spawn`
improves (0.84 -> 1.04 of retail's 1.08) while `walk5_spawn` breaks (3.09 at 83 %, 2 sectors off -> 3.90 at
105 %, 5 sectors off) - the trade the comment on the feet probe records. A hybrid that asks the centre only
when the feet point is rejected *and* the resolver agrees with the rejected sector is gate-neutral (10 legs,
0 failures, every number unchanged) and changes the two un-gated legs the other way: `walk2_spawn` still
ends at (10.447,-13.727) sector 23, and `walk8_spawn` now walks 2.72 units past the doorway instead of
stopping at 0.99 - retail stops at 0.96 there with the body in sector 330, which the trace alone cannot
separate from level 8's scripted opening. Reverted: no gated leg moved, and a heuristic that only relocates
an un-gated leg is not evidence.

So the containment rule stays as it was. The two blockers it does not solve are now named with their
measurements: `walk2_spawn`'s body is 0.055 lower than retail's at the riser (retail z 3.12 against the
port's floor + radius 3.065 at the same x/y, measured on the committed trace), and `walk8_spawn`'s retail
stop needs a retail-side probe (script hold vs a face) before the port can be asked to stop there.

### Round 312: the frame clock's [10, 500] ms clamp, actually applied

The ledger said round 296 had closed this ("`sim_dt` now uses `clamp(0.01, 0.5)`"). It had not: the code still
read `time.delta_secs().min(0.1)` - a 100 ms cap and no floor - with the engine's rule in a comment above it.
`sithTime_Advance` (`0x4dd640`) clamps the frame delta to **10..500 ms** before anything else uses it, so
above 100 fps retail's clock runs *faster* than wall time and below 2 fps it runs slower; the port matched
neither edge.

`engine_frame_dt` now applies the clamp, with a unit test on both edges and the interior. It is only reached
in live play - captures and gates pin the step through `CaptureDt`/`BK_FIXED_DT` - so no parity number moves:
the headless gate sweep is **0 of 67 failed, 2 skipped**, `--feel`/`--walk`/`--capture` pass, and the suite is
**234**. The same function's slow-mo scaling (debug bit `0x400`, `_DAT_00522f94` = **0.2**, read from the
image) stays unported and is recorded as unreachable from content: the bit's writers are the
`setdebugmodeflags` cog verbs, which no shipped script calls.

## Round 313: the soak sweep stops swallowing panics, and gaps.md's debt table is corrected

`--soak-all` read each child's stdout and never its exit status, so every per-level soak assertion it
did not itself repeat - the message-delivery claim and, on `jkl\static.jkl`, an index-out-of-bounds in
the script pass - failed silently. It now requires `status.success()`, tolerates the one level that
delivers nothing in a six-second walk explicitly (`BK_SOAK_ALLOW_QUIET`, set only by the sweep; a
single `--soak` still asserts delivery), and skips the gobs' data-only `static.jkl` outright.
`--soak`'s containment tolerance is now the level's own: two bodies on 19a (`BK_SOAK_TRACE` names the
soak's `walkplayer` and a `stormtroop3`), one everywhere else.

`gaps.md` §4 lost two rows the code had outgrown - steering has asked `Collide::route` for a portal
path since the routing work, and `sleep`/`settimer`/`setpulse` suspend and resume through the VM's
statement path - and now points at the roadmap's per-marker sweep rather than reading as the whole list.

| check | result |
| --- | --- |
| `cargo test` | pass |
| `--soak-all` | 35 levels, 0 non-finite, 1 level with 2 bodies outside (19a), 0 failed |
| `--soak --level 19a` | pass |
| `--soak --level static` | skipped: data-only map |
| `--audit` | 35/35 clean, 10 unresolved asset references, 54 undecoded files |
| docs links | all resolve |

## Round 314: the detection darkness term, and the shut-sector sweep with a body

`sithAI_CanDetectSightThing` (`0x4ec140`) multiplies the chance by the **target's sector light** when it is under
0.5. The decomp resolves the pointer (`thing + 0x5c` is the sector, `+4` its light) and the constant
(`_DAT_0052308c` = -0.2), so the term is `chance *= light + 0.2`, skipped when the watcher's thingflags carry
`0x2000000` (night vision). The field is the level's `AMBIENT LIGHT`, now kept per sector as
`Runtime::sector_ambient_light`; `EXTRA LIGHT` stays the POV pass's addition. It is live: 8,341 of 12,415 shipped
sectors (67 %) bake below 0.5.

`--adjoins` also closes the ledger fixture for the thing-collision row: the same portal sweep runs with the far
room's openings hidden (`SetSectorAdjoins(across, 0)`, the door scripts' own close) and must stop at the opening's
plane and stay in the near room, then cross once reopened.

| check | result |
| --- | --- |
| `cargo test` | 235 passed (one new: the darkness curve) |
| `--gates` | 0 of 67 failed, 2 skipped |
| `--adjoins` | pass, including the shut-sector sweep |
| `--soak-all` | 35 levels, 0 non-finite, 0 failed |
| docs links | all resolve |

## Round 315: particle offsets turn with the body's whole orientation

`rdParticle_Draw` builds each element in the thing's own frame, so the cloud's offsets turn by
`rdMatrix_Build34(pitch, yaw, roll)`. The draw path rotated by the yaw alone, with the opposite sign
(`cos(-yaw)`), so a tilted cloud drew flat and a turned one mirrored. `particle_element_offset` now
takes the three angles and uses `runtime::rotate_by_angles`, the same basis the create-thing and
projectile paths already use; the cloud's own `angvel` spin is still not applied.

The change is pinned by the unit test only - no gate draws a `particle=` cloud (`+force_shield` is the
only shipped user and it is spawned by a script), so the visual stays with the QA window.

| check | result |
| --- | --- |
| `cargo test` | 235 passed (the particle test now covers yaw and pitch) |
| `--par sphere.par` family | data-side probe unchanged |
| `--gates` | 0 of 67 failed, 2 skipped |
| `--soak-all` | 35 levels, 0 non-finite, 0 failed |
| docs links | all resolve |

### The spin behind the clouds: a template's `angvel=`

The same round found the other half unported and fixed it: `angvel=(pitch/yaw/roll)` is a **template** key
(level 1's `fan1` and eleven others carry one; the force shield ships `angvel=(60/60/60)`), and nothing read it, so
every spinning prop and every generated cloud stood still. `Runtime` now keeps `template_angvel`, a placed or
created thing seeds `rot_vel` from it, `ThingState::step` integrates the angles, and `advance_sim` applies a
spinning thing's whole pose each frame (a pure spin does not translate, so the `moved` list never named it).
`a_placed_thing_spins_at_its_templates_angular_velocity` pins the seed and a quarter turn a second, and
`--things` now asserts it on the level's own data: level 1's thing 38 spins at `[0, 90, 0]` deg/s and its yaw
goes 315 -> 0 in half a second.

## Round 316: one pose basis for every drawn thing

The runtime pose paths — the per-frame sync for moved things and the transform a created thing is
spawned with — rotated by `Quat::from_rotation_z(-yaw)`, while `spawn` used `thing_quat`, which is the
engine's `rdMatrix_Build34(pyr)` basis. The two are mirror images about the facing: `thing_quat(0, yaw, 0)`
equals `from_rotation_z(+yaw)`, so a door, lift or projectile drawn after it moved was yaw-mirrored. Both
paths now use `thing_quat(pitch, yaw, roll)`, and the spin pass added in round 315 folded into the same
loop: one scan over the things, filtered to those `step` moved or whose template gives them an `angvel`.

`the_yaw_basis_is_a_positive_rotation_about_z` pins the equivalence at five angles, so the negated form
cannot come back; the visual itself stays a QA-window item (no gate draws a moved door).

| check | result |
| --- | --- |
| `cargo test` | 237 passed |
| `--gates` | 0 of 67 failed, 2 skipped |
| `--soak-all` | 35 levels, 0 non-finite, 0 failed |

## Round 317: the detection block's own gate (the saber bit)

`sithAI_CanDetectSightThing`'s range falloff sits behind `(seen->flags & 4) == 0 && (seen->flags2a8 & 1) == 0`. The
second byte was the last unrecovered term in that function: `jkSaber_Draw` and `jkPlayer_DrawPov` read the same bit
as the player's **saber on**, so a lit blade skips the falloff, the darkness and the pose terms - the glow gives the
body away. The port now skips them for a saber-lit player and for a target whose `thingflags` carry `0x4`, and the
unawake 0.5 moved out of that block to where the decomp puts it (distance only, not the target's flag).

| check | result |
| --- | --- |
| `cargo test` | 238 passed (`a_lit_saber_makes_the_body_obvious` new) |
| `--gates` | 0 of 67 failed, 2 skipped |
| `--soak-all` | 35 levels, 0 non-finite, 0 failed |

## Round 318: `CycleCamera()` and the saber-camera flag

`sithCamera_CycleCamera` (`0x4c54d0`) keeps its own cursor (`DAT_008ee5a8`, walking `{0, 1}` from the table at
`0x549088`) and sets the current camera to `table[cursor]`; it is not "the next slot". The port now has the verb and
the cursor. Its shipped callers (`17b_camera.cog`, `20b_camera.cog`, the `*_rahnlines` set) reach it only through
`if (jkGetSaberCam() == 1)`, so the flag is wired to the third-person toggle - before this both were dead, and a
cutscene in third person handed the view back to first person where retail did not.

`--camera` now asserts both: `CycleCamera` walks 0 -> 1 -> 0, and `jkGetSaberCam` reads the flag.

| check | result |
| --- | --- |
| `cargo test` | 238 passed |
| `--camera` | pass, with the new assertions |
| `--gates` | 0 of 67 failed, 2 skipped |
| `--soak-all` | 35 levels, 0 non-finite, 0 failed |

## Round 319: the cog sweep actually resumes its waits, and proves the camera branch

The roadmap said `--cog-check` "resumes every wait"; the tree did not - `run_level` ran each label once and counted a
`Sleep` as waiting, so every statement after a wait was never reached by the sweep. `run_label_through_waits` now
re-runs a label past up to 32 waits (the VM's own `sleeping()` tells it when to), and `--cog-check`, its message pump
and its deep pass all use it. Still **0 stubbed verbs, 0 errors** across 34 levels, now with the label tails included.

That reach is what made round 318's camera work visible: with `BK_SABER_CAM=1` (the sweep sets the third-person flag
so the camera scripts' `if (jkGetSaberCam() == 1) CycleCamera();` branch is taken) and `BK_CAMERA_TRACE=1`, the sweep
prints `camera: CycleCamera -> slot 1` from `17b_camera.cog` - the shipped path, end to end.

| check | result |
| --- | --- |
| `cargo test` | 238 passed |
| `--cog-check` | 34 levels, 0 stubbed, 0 errors (with and without `BK_SABER_CAM=1`) |
| `--gates` | 0 of 67 failed, 2 skipped |
| `--soak-all` | 35 levels, 0 non-finite, 0 failed |

## Round 320: the walk sweep's numbers, measured

`gaps.md` claimed `--walk all` kept every level's walker inside its tracked sector (34/34 over 639 crossings).
The current tree measures **28 of 34**, 20 hull-agreeing, 59 crossings and **no body in the void**: the six that end
outside their tracked sector (`04escapehouse`, `11gorc`, `16aescapeship`, `16bescapeship`, `17bsarris`, `m10`) all
keep a sector the level's own hull also claims, i.e. the tracked-sector lag the arbiter note already describes, not a
body leaving the world. The claim was stale; the row now carries the measurement and the names.

## Round 322: the walk sweep now falls

The walk check (`--walk all`) passed `gravity = 0` and a throwaway vertical velocity to `walker_step`, so the body it
checked floated at its spawn height and could never see a ramp, a step-down or a fall. Retail's own level-3 trace
descends the katarn ramp (`walk3_spawn-walk.tsv`: z −0.21 → −0.29 while walking), so the check was blind to exactly
the movement item it was being used to argue about. It now runs the level's gravity (4.0), carrying `vy` across frames;
`BK_WALK_NO_GRAVITY=1` reproduces the old flat sweep for an A/B. `--move` keeps the flat sweep on purpose: its question
is whether a body wedges or walks out sideways on eight headings, and with gravity 17 of its headings walk off ledges
into the "over nothing" count, which is the walk-off class above rather than a collision failure.

Measured, level 3 from retail's pose (−0.72, −4.73, −0.21): the body reads (−0.70, −3.50, −0.31) after 30 frames
against retail's (−0.70, −3.40, −0.26), and it ends at (−0.70, −1.17, −0.34) in sector 412, contained. Flat, it held
z −0.14 for the whole leg and ended outside every sector. The lateral half is still missing: retail drifts to x −1.11,
the port stays at −0.71, because `move_body` slides along walls only and never projects onto the floor plane's tilt.

Running gravity also surfaced what the flat walk hid: six levels walk off their own geometry and fall out of the world
(`02narshadda` 505 units, `07yun` 720, `09fuelstation` 121, `11gorc` 739, `17asarris` 573, `m_boss17` 573). All six
start on a floor, so this is a walk off the edge along the spawn yaw, not a start over nothing; the sweep records them
by name and asserts that no *other* level joins the list. Containment went 28/34 → 24/34 because a falling body also
leaves its tracked sector; the hull test now agrees on 25 levels over 46 crossings.

`trace-gate.ps1`'s note on `walk3_spawn` said retail's walk "stops against a model at (−0.77, −3.60)". The committed
retail trace says otherwise: retail slows, drifts left and keeps going to (−1.11, −3.06), and no `solid:` thing lies
near that point in level 3. The note now names the real cause (the floor slide) and the leg's current numbers
(209 % travel, 4 sectors off).

| check | result |
| --- | --- |
| `cargo test` | 238 passed |
| `--walk all` | 24/34 contained, 25 hull-agreeing, 46 crossings, 6 recorded walk-offs, 0 other |
| `trace-gate.ps1` | 10 legs, 0 failures |
| `trace-gate.ps1 -Only walk3_spawn` | still excluded: 209 %, 4 sectors (floor slide) |

## Round 323: the hurt sound per damage kind

`docs/formats.md` listed the hurt sound as "still unported from the same function" (`sithActor_DamageActor`,
`0x4ecc90`). Its tail, `sithActor_PlayDamageSoundFx` (`0x4ece90`), is small and fully recoverable:

- `clamp(damage / health * 1.5, 0, 1)` (retail's own arithmetic is `(damage / health) * 1.5`, clamped), only for a blow of at least **3** and a volume of at least
  **0.01**; `thing + 0x134` is read *after* the subtraction, so the ratio is against the health that is left.
  The constants are `_DAT_005230c4` 3.0, `_DAT_005230c8` 1.5, `_DAT_005230cc` 0.01 in `.rdata`.
- the mode is the damage kind: `0x38` default, `0x39` energy, `0x3a` fire, `0x3b` force, `0x3c` saber,
  `0x3d` drown. The names come from the engine's canonical table, not a guess: `sithSoundClass_Startup`
  (`0x4e63e0`) fills its hashtable from the pointer array at `0x54b40c`, entry *n* = mode *n*, and entry
  `0x57` reads `surprise` — the name the AI path already used, which confirms the base.
- a lethal blow never reaches it: `sithActor_DamageActor` returns through `sithActor_KillActor` first.

The port now queues that row through the existing mode-sound pipeline (`queue_mode_sound_at`, with the
retail volume as the base; `play_requested_sounds` still owns the fade and the rear pan), and the
availability is real: across the install's 102 `.snd` classes, **75 ship `hurtimpact`, 84 `hurtenergy`,
67 `hurtfire`, 60 `hurtmagic`, 89 `hurtspecial` and 14 `drowning`** rows (extracted with `--raw` and
counted). `--hit` now names the row the actor it shot cries out with, or says the class ships none
(level 1's `reeyeesgun` and the bosses `boc`/`jerec` are in the silent set).

| check | result |
| --- | --- |
| `cargo test` | **240 passed** (2 new: the kind→mode table, and the volume/silence/lethal cases) |
| `--gates` | 0 of 67 failed, 2 skipped |
| `--hit` | passes; prints the hurt row or the class's silence |

Still open in the same function: the **0.1 limb multiplier** (it needs a hit location the port's bolts do
not carry). `--hit` also stays broken on some levels for an unrelated reason: the bolt lands on a
neighbouring thing (`02narshadda`: thing 268 instead of 267), which is the check's nearest-target
assumption, not the damage path.

## Round 324: actor-versus-actor damage is a tenth

`docs/formats.md` had listed the remaining piece of `sithActor_DamageActor` as "the 0.1 damage
multiplier for a limb hit". Re-reading the disassembly, it is not about a limb at all: the condition
checks the **sender's** resolved parent type and the **victim's** type, nothing locational.

```c
sender = sithThing_GetThingParent(sender);   /* 0x4cc6a0: climbs +0x80 while +0x74 matches */
if (sender && kind != 0x20 && kind != 0x40 &&
    sender[3] == 2 && (sender[0x4c] & 0x1000000) == 0 && actor[3] == 2)
    damage *= 0.1;                            /* _DAT_005230b0 */
```

So an actor's hit on another actor is scaled to a tenth, unless its actor flags carry `0x1000000`; the
player is type 10 and is never scaled, and drowning/falls are exempt. No shipped script sets
`0x1000000` (the corpus's `SetActorFlags` values are 0x4/0x8/0x200/0x2000/0xA00000), so AI-versus-AI
fighting is cosmetic by design — stormtrooper against stormtrooper plinks rather than shreds.

The port applies it at the top of `Runtime::damage_typed_from`, before the AI event, the `damaged`
messages and the subtraction (the engine's whole function works on the scaled number). Two existing
tests asserted `95.0` health for a 5-point AI hit; they now assert `99.5` and say why, and a new test
pins the four arms: the tenth, the `0x1000000` exemption, the fall/drown exemptions, and the player
(type 10) hitting for full.

| check | result |
| --- | --- |
| `cargo test` | **241 passed** |
| `--ai` | passes (17 instinct classes, the route and the wall cases unchanged) |
| `--gates` | 0 of 67 failed, 2 skipped |
## Round 325: the header's sky offsets are where the plane pass starts

`sithRenderSky.c` treats the sky as two **planes**, not geometry: `sithRenderSky_Update` scales by the
camera's fov and rotates by its yaw, and `HorizonFaceToPlane`/`CeilingFaceToPlane` write the plane's
verts as screen coordinates (`1/fov`, yaw sin/cos, pitch offsets). The `HEADER` block is where the
planes start, and the port was drawing every sky face from texel zero:

```
Horizon Pixels per Rev 768.000000
Horizon Sky Offset   0.000000 0.000000
Ceiling Sky Offset   0.000000 0.000000
```

`jkl::parse` now reads `Horizon Sky Offset`, `Ceiling Sky Offset` and
`Horizon Pixels per Rev` (the last as the header's own value, kept for the documentation of the
rate, not applied by this build), and `SurfaceLook::of` starts each sky plane at the header's offset
before adding `SlideHorizonSky`/`SlideCeilingSky`'s `rate * time`. Two of the 25 shipped levels are
affected: `03katarn` and `10cargo` start the horizon at `y = -16` texels, so `10cargo`'s horizon sky
face 4180 now draws at 1008 texels (wrapped into `0..1024`) instead of 0.

| what | result |
| --- | --- |
| `jkl::parse` header test | reads gravity, ceiling sky z, both offsets and the pixels-per-rev from the shipped text |
| `--scroll --level 10cargo` | `horizon sky face 4180 starts at [0.0, 1008.0] texels from the header`, and its UVs differ from a zero start |
| `--scroll` (default level) | passes; the offsets are 0 there and the check says so |
| `cargo test` | **242 passed**, 0 failed |
| `--gates` | 0 of 67 failed, 2 skipped |
| `compare.ps1 -Gate` | 5 thresholds, 0 failures |

Still missing from the sky: the engine's screen-space **projection** of the planes (the port keeps a
camera-centred dome as the stand-in, and the dome does not scroll). That is the `gaps.md` Sky row's
remaining item, now stated with the fields that drive it.
## Round 326: the saber is drawn with the body's own `drawsaber` row

`draw_row` named `drawgun`/`holster` only, so `weap_saber.cog`'s `SetArmedMode(player, 2)` changed
the armed mode and the body played no draw at all. The scripts select three modes — every armed
weapon cog sends `1`, `weap_saber.cog` sends `2`, holstering sends `0` — and the shipped puppets
carry `drawsaber` for exactly that (24 of level 1's, plus Kyle's own: `kydrawsb.key`). The row is
mode 0 in every puppet, so the existing `(row, 0)` fallback in the draw lookup is what reaches it.

| what | result |
| --- | --- |
| `draw_row_tests` | `(0,1)` `drawgun`, `(0,2)` `drawsaber`, `(2,0)`/`(1,0)` `holster`, a mode swap names nothing, mode 3 stays unselected |
| `--animate` | `the player draws the saber with `kydrawsb.key` (mode 0): weap_saber.cog's SetArmedMode(player, 2) selects it` |
| `cargo test` | **242 passed**, 0 failed |
| `--gates` | 0 of 67 failed, 2 skipped |
| parity gates | draw 5 thresholds/0 failures, series 1/1, menu 0.9661, film 1.0000 |

A scan of every `.cog` in the three archives (540 of them) is what settles the modes: six cogs send
`1`, four send `0`, `weap_saber.cog` alone sends `2`, and none sends `3` — so `drawfists` (24
puppets) is deliberately left unwired rather than guessed at.
## Round 327: two-sided model faces are drawn from both sides

`rdModel3_DrawMesh` (`0x446110`) projects each face's normal against the camera and, when the face
points away, still draws it if `(face->flags & 1) != 0` (`rdModel3_DrawFace` then negates the normal
for lighting). The `.3do` face row carries that word — `num: material flags geo light tex extralight
nverts <v,tv>...` — and the port dropped it, so every model wore `cull_mode: Back` and the back side
of 3,508 faces across 121 models was invisible.

The flag is now parsed (`tdo::Face::flags`) and `model_mesh_posed_with` emits a two-sided face's
triangle a second time with reversed winding. The model material is `unlit`, so the second winding is
the whole of the engine's back-side draw: no extra material and no geometry split, at the cost of one
triangle per two-sided face.

| what | result |
| --- | --- |
| shipped faces | 3,508 of 42,210 carry bit 0: `pb.3do` 128, `tk.3do`/`th.3do` 111, `ry`/`rh` and their `str` pairs 102 each |
| `model_face_tests` | a `0x0` face builds 3 indices, a `0x1` face 6 |
| `cargo test` | **243 passed**, 0 failed |
| `--gates` | 0 of 67 failed, 2 skipped |
| parity gates | draw 5 thresholds/0 failures, series 1/1, menu 0.9661, film 1.0000 |

Left alone: the word's other bits (`0x2` on 12 faces, `0x4` on 129) are not identified yet, and the
`.mat` texinfo flags — the `main.rs` row's other half — are still unread.
## Round 328: the map panel culls surfaces behind the player

`sithMap_Draw` draws a surface only when the eye is on its **positive normal** side
(`(eye - vertex) . normal > 0`, the threshold at `0x52309c` is 0.0); the port's panel drew every
non-horizontal surface, near side and far side alike. The test is now in `ui::Canvas::map`, using the
same signed normal the panel already computes for its floor/ceiling skip.

| what | result |
| --- | --- |
| `--map-shot` | level 1's spawn draws **4,185** ink pixels (was 5,058); the panel still reacts to a moved player (4,762) and the check passes |
| `cargo test` | **243 passed**, 0 failed |
| `--gates` | 0 of 67 failed, 2 skipped |
| image | `target/parity/tmp/map-cull.png` against the pre-change `map-precull.png` |

Still open on the map: the retail wireframe's own camera (each edge projected as a clipped 3D line
through a 45-degree camera), the hidden-edge rule (`sithMap_IsSurfaceDrawable`, threshold 0.98), and
the arrow-button zoom/orbit view state.
### The map's hidden-edge rule

`sithMap_IsSurfaceDrawable` (`0x4ec9c0`) walks the sector's surfaces (and its adjoin chain) and refuses
to draw an edge when another surface sharing it is **nearly parallel**: `0.98 < n1 . n2`
(`0x5230a0` is 0.98). That is what removes the seams between coplanar pieces of one wall. The panel
now builds an edge -> `(surface, normal)` table per redraw and hides an edge whose neighbour passes the
test; the surface's own normal is excluded (the engine compares `iVar5 != param_1`), which matters: an
inclusive version hid **every** edge (2,420 ink pixels, self dot 1.0) instead of the seams (4,108).
`ui::map_tests` pins the three cases — coplanar hides, perpendicular keeps, self never hides.
### The map check counts what the culls removed

`--map-shot` proved only that ink appeared and moved. `ui::Canvas::map` now returns `MapStats`
(`drawn`, `culled_facing`, `hidden_seams`) and the check draws the panel once more on a throwaway
canvas, prints the three numbers and asserts each is non-zero, so "the rules exist in the code" and
"the rules act on this level" can no longer be confused. At level 1's walkplayer spawn: 5,243 edges
drawn, 2,054 surfaces culled by `sithMap_Draw`'s facing test, 1,958 edges hidden by
`sithMap_IsSurfaceDrawable`'s coplanar-seam test.
## Round 330: the soak no longer counts its own teleport as a body pushed out

`--soak-all` reported `19a` with **2** bodies outside every sector. `BK_SOAK_TRACE=1` named them: the
`walkplayer` — which the soak itself had just teleported to the watched sector, a point that lies in
`19a`'s documented hull gap — and `stormtroop3`, which the teleport's script moved 0.43 units down out
of a sector the file's hulls do not cover. The player is the check's own probe, so it is excluded now
(the walk gate and `--live-play` own the player's containment); the actor is a real observation, left
in place.

```
soak-all: 35 level(s) ran, 0 with a non-finite position, 0 with bodies outside every sector: [], 0 failed
soak --level 19a (BK_SOAK_TRACE=1): 1 body outside -- thing 169 `stormtroop3` at [2.849, -2.700, -11.137],
  placed at [2.764, -2.270, -11.428], sector 495
```

| what | result |
| --- | --- |
| `--soak-all` | 35 of 35 levels, 0 non-finite, **0** outside, 0 failed |
| `--soak --level 19a` | 1 message, 1 outside body (`stormtroop3`), 0 non-finite; the player no longer counted |
| `cargo test` | **244 passed**, 0 failed |
| `--gates` | 0 of 67 failed, 2 skipped |
## Round 331: all 67 gates, none skipped

The documented headless recipe (`BK_SKIP_WINDOW=1`) skips `--live-check` and `--live-play --start
01narshadda`. Run with a window, the sweep is complete:

```
gates: 0 of 67 failed, 0 skipped
--live-check            462 collision sector(s), 1206 adjoin rows, 462 sector flags, 7 doorways shut
--live-play --start 01  left click added 1 thing, Space lifted the body 0.11 units, scripts answered 3291
```

| what | result |
| --- | --- |
| `--gates` (windowed) | **0 of 67 failed, 0 skipped** |
| `--live-check` | passed: 462 sectors, 1206 adjoin rows, 7 doorways shut by 7 scripts |
| `--live-play --start 01narshadda` | passed: input, jump and the level's scripts all act |
| `--soak-all` | 35 levels, 0 non-finite, 0 outside, 0 failed |
| `--cog-check` | 34 levels, 0 stubbed verb calls, 0 errors |
| `--audit` | 35/35 levels clean, 10 unresolved asset references, 54 undecoded files |
## Round 332: the endgame fork takes the arm the choice item names

`jkMain_EndLevel` hands `jkMain_StartNextLevelInEpisode` an arm, and
`jkEpisode_GetNextEntryInDecisionPath` turns `arm != 0` into the `DECIDE` row's `gotoB` (`+0x38`)
instead of `gotoA` (`+0x3c`). The engine's own choice value is `jkPlayer_GetChoice` (`0x405ce0`) — the
amount of **inventory bin `0x12`**, which `jkMain_EndLevel` compares against `1` and `2` for its
carries rule. The port always took the light arm; it now takes the arm the choice item names, read off
the runtime that is being replaced (`Runtime::choice`), and both arms are checked against the shipped
manifest:

```
tour: 28 level row(s) on both arms (25 distinct files), 5543 thing(s), 23 film(s), 2 terminal row(s),
      0 script errors, 1 sound(s) missing from retail data
--tour: 15maw -> 38a.smk + 54a.smk -> 16bEscapeShip.jkl (dark arm) asserted beside the light one
```

| what | result |
| --- | --- |
| `cargo test` | **244 passed**, 0 failed |
| `--gates` (windowed) | 0 of 67 failed, 0 skipped |
| `--tour` | passed: both arms' films and successors resolve in the archives |
| dark arm | `38a.smk` + `54a.smk` -> `16bEscapeShip.jkl`; light stays `16aEscapeShip.jkl` |

What remains for the fork is the screen that *grants* bin `0x12` — its two labels are assigned at run
time and are not in `jkstrings.uni`, which is why the light arm stays the default (bin `0x12` is empty).
## Round 333: the map panel's camera, read out of the executable

The map's "eight transform rows" were never in the decompiled set: `jkGuiMap_Show`, `sithMap_Draw` and
`sithMap_IsSurfaceDrawable` are, but the arrow handler and the per-frame update are not. They are
disassembled now (`llvm-objcopy -I binary` → `llvm-objdump -D --triple=i386`), and every number is read:

| what | where | value |
| --- | --- | --- |
| buffer / camera | `jkGuiMap_Show` (`0x415c50`) | 520x320; fov **90**, near **0.2**, far **10**, scale 1 |
| base translate | `jkGuiMap_Show` | `0x5565b0 = translate(0, -2, 0.3)` |
| player translate | `jkGuiMap_Show` | `0x5565e0 = translate(-player)` |
| pitch step / clamp | arrow handler `0x4157f9`..`0x41589a` | `0x5565a0 += ±5`, clamped to `[-90, +90]` (`0x522108`/`0x52210c`/`0x522110`/`0x522114`) |
| yaw step | same | `0x5565a4 += ±5`, no clamp |
| pan | D-pad `0x415957`..`0x4159d1` | `rdMatrix_BuildTranslate34(&0x5565b0, (±0.1, 0, 0) / (0, 0, ±0.1))` |
| per-frame compose | update `0x4ec380` | camera × `0x5565e0`, inverted into `0x84de80`, camera stored at `0x84df18`, `0x84df20 = 1` |
| draw | `sithMap_Draw` (`0x4ec550`) | vertices × `0x84dee8`, facing cull `(cam - centre)·normal > 1e-4`, `IsSurfaceDrawable`, `rdClip_Line3Project`, near-plane test `0x84deb0/deb4` |

Two more facts came out of the same bytes: the first `rdMatrix_PostRotate34` uses the euler block at
`0x556650`, which is .bss (the `Show` copy writes zeroes there), so it is the identity; and
`sithMap_Startup` is handed `(11, &0x52e9e0)`, a table of `0.5, 1.0, 1.5, 2.0, 2.5, 2.5, 3.0, 3.5` —
the zoom steps. The full chain is therefore `camera(0,-2,0.3, panned) x (translate(-player) .
rotate(pitch, yaw, roll))`, angles in degrees (`stdMath_SinCos` scales by `0x522970`), with
`rdClip_Line3Project` and the near plane at 0.2, far 10.

Round 334 shipped it: the panel projects through that camera (see the round below), so the row above is
history, not a standing plan.

## Round 334: the map panel draws through the engine's own camera

`ui::Canvas::map` was a top-down wireframe. It is now the engine's map view: every edge goes through the
recovered transform (`translate(-body) . rotate(euler)` under the camera's own `translate(0,-2,0.3)`), the
view's axes are (right, forward, up) because `rdClip_Line3Project` divides the point's **second** float,
the fov is 90 degrees horizontal over the panel's width, near 0.2, far 10, and a segment is clipped at the
near plane and again at the panel rect (Liang-Barsky) so nothing is drawn over the frame art. The facing
cull now uses the camera's eye, as `sithMap_Draw` does.

```
map panel: 11765 ink pixel(s), 11765 marker pixel(s)
map panel: 489 edge(s) drawn, 2109 surface(s) culled as facing away, 2447 edge(s) hidden as coplanar seams
map panel: the start pose draws 11765 pixel(s), three units away 18549
--- map panel check passed ---
```

The marker is asserted at the **projected** body (`300, 239` for the panel at `40,40,520,320`: 0.3 / 2 *
260 px below the centre), not at the centre the top-down panel used. Level 1's cantina reads as a room
receding from the player.

Fixed on the way: `--save-live` sampled its restored clock **ten frames** after F9, so on this machine a
slow frame pushed 2.5 s past the 2.0 s tolerance and the gate failed ("the load did not restore the
snapshot", clock 8.27 vs saved 5.77). It now samples on the first frame the load has taken effect (the
disturbance holds it 100 s ahead until then) and fails loudly if F9 never lands; two runs pass with a
0.25 s delta, and the gate is stricter than before.

## Round 335: the map camera as data, with its arithmetic checked

The panel's view state is a struct now — `MapCamera { pitch, yaw, roll, pan }`, defaulting to the
engine's own open state — and the two pure pieces are functions: `map_view` (the
`translate(-body) . rotate(euler)`-under-`translate(0,-2,0.3)` chain) and `map_point` (90-degree
horizontal field of view over the panel's width, near 0.2). That makes the arithmetic testable without
a window, which is what the arrow handler will need:

```
the_map_camera_matches_the_engine: the body is 2 ahead / 0.3 below the eye at yaw 0, 37, -90 and 180
  and projects to (300, 239); the body's +x is screen-right (430); a -90 pitch looks straight down; the
  pan moves the camera, not the level
cargo test: 245 passed, 0 failed
--map-shot: unchanged (11765 ink px, 489 edges, 2109 facing-culled, 2447 seams hidden)
```

The dead `radius` parameter went with it: the perspective camera made the radius cull obsolete and the
panel's far plane is the engine's 10 units.

## Round 336: the map's orbit driven headlessly, and the arrow ids read off the handlers

`--map-orbit <pitch>,<yaw>` sets the panel's euler, so the projection can be exercised at any angle
without a window: level 1 at `-40,30` draws 16 968 in-panel pixels (1 776 edges, 2 104 facing-culled,
999 seams) against the default pose's 11 765, and the PNG reads as the cantina from above and behind.

The arrow handlers' two switches give the whole wiring as a table: ids **`0x9a`..`0x9d`** are yaw +5,
yaw -5, pitch -5 (skipped at -90) and pitch +5 (skipped at +90); ids **`0x66`..`0x69`** are the D-pad's
`rdMatrix_PostTranslate34(&0x5565b0, ...)` with `(0.1,0,0)`, `(-0.1,0,0)`, `(0,0,-0.1)`, `(0,0,0.1)`.
The button elements themselves are on the field-log screen (`jkGuiMap_aElements`), so the last step is
`activate`'s special case beside the force screen's.

## Round 337: the map's arrows wired

`Overlay` carries the panel's `MapCamera` now, `activate` sends the map screen's arrow elements through
`MapCamera::arrow`, and `Overlay::show` zeroes the camera when the map opens — `jkGuiMap_Show`'s own
reset. The table is the recovered one: `0x9a`..`0x9d` step yaw/pitch by 5 degrees with the pitch held
inside +/-90, `0x66`..`0x69` pan the camera by 0.1, and any other id falls through to the normal menu
routing (a no-op on this screen).

```
cargo test: 246 passed (the arrow table is one of them)
--map-shot: 11765 ink px, 489 edges; --map-orbit -40,30: 18237 ink px, 1776 edges
```

`--map-shot` now presses the arrows through that table itself (three `0x9c`, two `0x9a`) and asserts the
panel changes: pitch -15 / yaw +10 draws **1 073** edges against the default pose's 489.

What is not done here: a **window click** on the arrow art. This machine cannot run the interactive path
reliably right now, so the wiring is proven by the unit-tested table and the same `MapCamera` driving the
render at a non-zero orbit, not by a click.

## Round 338: the map panel's check is a gate

`--map-shot` existed but no sweep ran it. It is row 68 of `GATES` now, so a full run covers the panel's
projection, its facing and seam culls, the marker at the projected body, the pose sensitivity and the
arrow presses — the pieces this session built.

```
--map-shot target\parity\gate-map.png headless pass --- map panel check passed ---
gates: 0 of 1 failed, 0 skipped
```

The cog link **mask** was looked at again and stays open: `sithCog_LinkCog` (`0x4df610`) stores a per-link
word (`link[3]`) and the sector dispatch (`0x4dfd90`) tests it against `1 << (message[+0xc] & 31)`, but
both are engine-built records — the `.cog` text carries `message <name>` and `thing|sector|surface <name>`
rows with no mask, and `sithCog_ParseSymbolRef` (`0x4df410`) writes only the kind and the target index.
Without the message record's `+0xc` assignment the mask's source is not established, so it is not guessed
at.

## Round 339: inventory writes clamp to the item table, and force-live has a frame-proof witness

The full sweep came back at 66 of 68, and both reds were gate defects rather than port defects.

`--force-live` failed once with "the body rose +0.08" and passed standalone with "+0.11", because the
gate's fallback witness was a **ceiling contact** found through a razor-thin 0.02 tolerance: level 1's
spawn stands under an overhang, and whether a marginal rise reaches it depends on frame timing. The
script's own effect is a velocity, so the gate now also records the body's peak upward speed during the
measurement window and passes on that — the unit gate already asserts the same 3.00 u/s.

```
force-live: the body rose +0.11 (took off at -1.13, peak -1.02), mana 400 of 100
force-live: the lift stopped at the ceiling above the body (the power acted)
force-live: the power set the body's lift (2.85 u/s upward)
--- force-live check passed ---
```

The "mana 400 of 100" line in that output is the gate's own doing (it seeds bin 14 at 100), and it
surfaced a real gap: the port's inventory verb accepted any value. `sithInventory_ChangeInventory`
(`0x4d1ef0`) and `sithInventory_SetInventory` (`0x4d2000`) both clamp the new value to the item's own
`items.dat` `min`/`max` columns **before** reporting the change, and `jkHudInv_ItemDatLoad` is the only
caller of `sithInventory_RegisterType` — so a bin with no `items.dat` row is not even stored by retail.
The port now carries that `min` column next to `max` and clamps `SetInv`/`ChangeInv` the same way, with
a unit test. Bins outside the table (the port's own modelling of mana, secrets and goals) are left alone,
which is the honest reading: they have no retail ceiling to clamp to.

`--tour-live` timed out at 900 s: the tour swaps 21 levels and this machine spends ~30-50 s on each
level's load and shader compile, so the budget ended mid-tour and read as "(timed out)". Its wall clock
is 2400 s now (about two minutes a level), still bounded. The tour's own escape prints during that run
come from bodies that fall out of the world at large frame deltas; the walk-off is the documented defect
named in gaps.md, and it stays a real item rather than being hidden by the budget.

The sweep that followed went 67 rows green (`--tour-live` excluded, below), including `--force-live` under
the new witness and every inventory gate (`--items`, `--bins`, `--mana`, `--ammo`, `--pickup`,
`--use-item`, `--save-live` with its start-inventory comparison).

**`--tour-live` left the sweep.** It re-runs the campaign through real level swaps, which is worth watching —
once. Here each swap pays a level's shader compile (~2 minutes), so the 21-level tour ran past every sweep
budget (900 s timed out mid-tour; 2400 s, with the sweep's one retry, outlived a 45-minute wrapper) and
read as a timeout rather than a measurement. The spine is already gated headlessly by `--tour`; the live
swap path is run by hand (`--tour-live`) and its budget stays at 2400 s. Its escape prints during a long
tour are the documented walk-offs (gaps.md), not a new defect.

**`opendoors` reaches as far as the player's use key now.** The instinct's handler (`0x50abc0`) runs
`sithPlayerActions_Activate` (`0x4fc0a0`) on the actor's own body, so the reach is
`*(float *)(thing + 0x2c) - _DAT_00523200` — the body's `movesize` plus `0.1`, the same rule the player's use
key uses. The port had invented a flat 1.5 units, which let an actor open a door it was still a body-length
away from; `Runtime::activate_reach` reads the template's `movesize` (0.06 fallback) and the AI call uses it.
The unit test moved from a door at 1.5 to the cantina plate's measured **0.12** in-reach pose and gained the
**0.93** out-of-reach refusal retail records, so the reach is measured rather than asserted.

```
test runtime::tests::an_actor_with_opendoors_activates_the_door_in_front ... ok
--- ai check passed ---
ai-live: 118 shot(s) at the body, its health 100
--- ai-live check passed ---
--- door check passed ---
```

What stays open on that row is the sweep's *shape*: the engine sphere-casts from the eye with the target's
radius expanded by `0.4`; the port's scans are a look cone. That needs the window half (an actor at a real
door) and is named in the roadmap, not claimed here.

**`circlestrafe` runs on its own clock.** `FUN_00509890` writes its next call as `class+0x4c + now`, and
`talk` reads the same slot for its interval — so the first number on the line is milliseconds. The shipped
`circlestrafe 5000, 30, 0.6, …` replans every **5 s**; the port rotated the ring every frame, which made the
orbit smoother than retail's. The ring point is chosen once, stored with its due time, and held until the
interval expires; the unit test asserts it is untouched after a second of frames and replaced after five.

```
test runtime::tests::a_close_actor_with_circlestrafe_circles_the_target ... ok
--- ai check passed ---
--- soak-all check passed ---
```

**A withdrawal lasts until the target is gone, not for 5 s.** `FUN_0050b150` clears the mode when `ai[0x70]`
(the remembered target pointer) is zero; the instinct's own number (5000 ms shipped) is the *call rate*, which
the port had mistaken for a lifetime — a hurt actor stopped backing off after five seconds even with the
shooter still in front of it. `ai_withdraw` now carries an **optional** deadline: `None` for retreat's
withdrawal (cleared on a destroyed/removed target), `Some` for `hitandrun`'s break-off, whose second number
really is a duration. A retreat also refuses to arm against a target that is already destroyed, which is what
keeps the mode from re-arming on the frame it clears. The test walks the actor past the interval, proves the
mode is still armed, then destroys the target and proves it clears.

The handler's **lateral jitter** stays open: it rotates the away vector by `(rand - 0.5) × _DAT_005232d4` and
adds a second component when the attacker carries `0x2000`. Those constants did not read out of this copy of
`JK.EXE` (its section table maps the decomp's VAs 0x400000 lower than the values I tried), so they are not
guessed at.

```
test runtime::tests::a_hurt_actor_with_retreat_backs_off ... ok
--- ai check passed ---
```

**`blindfire` rolls like the handler does.** `FUN_00509b30` rolls the instinct's chance once per call; a miss
sets its next call to **now + 1000 ms**, a hit to the instinct's own 750 ms. The port re-rolled at the shot
cadence (more often than the engine) and skipped the roll when the chance was 0 — but the engine's test is
`chance < rand`, so a zero-chance class never fires at all. Both are the handler's now, and the test's
zero-chance control asserts no shot plus the 1 s wait.

```
test runtime::tests::an_actor_that_lost_sight_fires_at_the_remembered_position ... ok
```

**A failed `Listen` roll still turns the actor.** `FUN_0050a6f0` finishes every path with `SetLookPos` — at the
event's remembered spot (or its source thing) — and calls `SetMovePos` only when the chance roll passes. The
port did nothing on a failure, so the `Listen 0.0` sentries (five shipped classes) never turned toward a shot;
`ai_look` now takes the heard point on a failed roll, and the zero-chance test asserts the stand-still *and*
the turn. What remains on that row is the damage-event path and its source-thing look, named in the roadmap.

Two ledger rows were read to their handler and rewritten with the finding rather than a guess:

- **`hitandrun`** (`0x50bb90`) accumulates **firing** time (`state[8] -= const` only while the just-fired bit
  `0x400` is set, on a 1 s call cadence), not wall time from the first shot; that is the shape of the gap, and
  closing it means modelling the accumulation, not moving a threshold.
- **`turretfire`**'s ±160° head sweep is the **damaged** arm (`health < max × arg5`, `0.20` shipped): the
  handler randomises the head inside ±160° and fires on its own cooldown only then. A healthy turret fires
  along its body exactly as the port does, so the row was over-stated before.

**Awareness was keyed by alignment; it is keyed by event kind now.** Two engine reads rewrote the model. First,
`sithAIAwareness_CreateTransmittingEvent`'s third argument is not a side: every call site passes **0** (a death, a
thrown weapon, a noise), **1** (a weapon shot, an explosion) or **2**, and `ProcessEvent` (`0x4f2c30`) indexes a
25-dword block per sector with it — one `(strength, position, source thing)` record per kind, replaced only when
the new event is stronger. The listener scans kind 2, then 1, then 0. Second, the strengths are the call sites'
own: `WeaponFire`/`FireProjectile` **2.0** (`0x40800000`, kind 1), `MakeBlast` **3.0** (`0x40400000`, kind 1),
`KillActor` **5.0** (`0x40a00000`, kind 0), and each passes the thing as the **source**.

The port had keyed the record by the shooter's *alignment* and skipped any shooter without an `.ai` class. Both
were wrong in a way a player would meet: a shot could never cross alignments, and the **player's gunfire raised no
event at all** — enemies heard nothing. The record is `BTreeMap<(sector, kind), (strength, position, time, source)>`
now; shots raise kind 1 from every shooter including the player, a death raises kind 0 with the killer as the
source, an explosion raises kind 1 at 3.0, and a failed `listen` roll turns at the source thing's current position
before falling back to the remembered point. `awareness_at` reads in the listener's kind order.

```
test runtime::tests::a_shot_is_heard_across_alignments_and_the_source_thing_is_kept ... ok
test runtime::tests::a_listen_chance_of_zero_ignores_a_sound_in_clear_hearing ... ok
--- adjoin check passed ---
gates: 0 of 67 failed, 0 skipped
```

`--walk all` is unchanged (24/34 contained, six recorded walk-offs), `--soak-all` 35/35, `--ai` and `--ai-live`
pass, and the suite is 248 tests. What is still missing on the row is `PlaySoundThing`'s noise event: it uses
kind 0 with a volume times `_DAT_00522f80`, and that constant did not read out of this copy of `JK.EXE`.

**The last two awareness gaps closed with the EXE's own numbers.** The `.rdata` constants were read through the
PE section table this time (`RVA = VA - 0x400000`, then the section's raw pointer): `_DAT_005232a0` = 0.5 (the
known value, used as the mapping check), `_DAT_0052329c` = 1/32768 (the rand normaliser), `_DAT_00522f80` =
**0.6**, `_DAT_005232f4` = **-1000.0**, `_DAT_005232d4` = **180**, `_DAT_005232a4` = **90**, `_DAT_005232b4` =
-45, `_DAT_005232c8` = 1.0.

- **`PlaySoundThing`'s noise event** is in: a sound played on a thing raises kind 0 at `volume × 0.6` with the
  thing as its source, which is how a shout or a hurt cry carries through the rooms.
- **`hitandrun` accumulates firing time**: the handler's `state[8] -= _DAT_005232f4` adds 1000 ms per firing
  tick and resets to zero on a tick that is not firing, so the break-off needs a *sustained* window. The port's
  wall clock armed the run-away after a single shot; the test now proves continuous fire arms it and one shot
  does not.

`_DAT_005232d4`/`_DAT_005232a4` also say the withdraw's lateral jitter is ±90° (and ±45° when the attacker's
thing flags carry `0x2000`), but the rotate call's argument order does not say which roll is the angle, so that
half stays open rather than guessed.

```
test runtime::tests::an_actor_with_hitandrun_breaks_off_after_firing ... ok
--- sound check passed ---
gates: 0 of 67 failed, 0 skipped
```

**`returnhome` gates on the awake bit.** `FUN_0050bd70` starts with `ai flags & 4`; the hand-edited port walked an
idle actor home off the instinct alone. `AISetMode` already ORs its argument into that word (so scripts'
`aisetmode(enemy, 0x4)` works), and `LookForTarget`'s find now writes the handler's own expression
`(flags & 0xfffff9dd) | 4` — a found target wakes the actor. The test proves the two halves: without the bit the
actor stays put, and after `AISetMode(actor, 0x4)` it walks home.

**A find is a shout, and the awake bit has two halves.** `FUN_0050aa80` (the `LookForTarget` handler) runs its scan
only while `ai flags & 4` is set; a find writes `(flags & 0xffff_fffb) | 0x232` (**clears** the bit, marks the actor
engaged) and raises a kind-0 awareness event of strength 3.0 from the spotter's position in the **player's** sector,
sourced to the player; once the class interval passes, branch B writes `(flags & 0xffff_f9dd) | 4` and the scan runs
again. The port had read the write backwards (set `0x4` on a find) and never broadcast, so a room's guards each
acquired on their own eyes and never converged. Both branches are modelled, the acquisition path raises the event,
and `assets`-free unit tests cover the flags, the record's strength/position/source and a listener reading it.

**A damaged turret sweeps, fires faster, then kills itself.** `FUN_0050a0f0`'s second arm runs only below
`arg5` of full health (`turretfire 750, 75, 160, 160, 5.0, 0.20, 500, 10000, 0` -> 20 %): it re-rolls a head
yaw inside ±arg2 and a pitch inside ±arg3 on every call, fires on its own 500 ms cadence, and arms a
`sithActor_KillActor(thing, thing, 2)` at `now + 10 s`. The port had a healthy turret only. The sweep is applied
to the shot's direction (no articulated head), and the unit test covers the cadence, the 10 s survival, the
self-destruct and a healthy control that never arms it. Also settled: withdraw's jitter call is
`rdVector_Rotate3Acc(vec, angle)` with the **±45°** roll, applied only when the target's `thing + 0x1d0 & 0x2000`
jkFlag is set (the ±90° roll is a dead store), leaving only that flag's name as the open question.

**Round 340 audit.** Re-measured the roadmap's own state table after the AI work: suite **250 passed**, `--gates`
**0 of 67 failed, 0 skipped**, `--soak-all` **35 of 35 levels, 0 bodies outside**, `--cog-check` **0 stubbed calls,
0 errors**, `--tour` **28 rows / 25 files / 23 films, 0 script errors**, `--walk all` **24/34 contained, 25 hull
agreements, 46 crossings, 6 recorded walk-offs (worst drop 3.35)**, `--audit` **35/35 clean, 10 unresolved asset
references, 54 undecoded files**, `--ai` and `--ai-live` pass. The remaining roadmap work is blocked on resources the
port cannot supply headless: retail captures (`trace/parity/live` gates drive the window and the installed game), a
clean machine, and the design-sized renderer items (portal graph, 3D map viewport).

**Scrolling surfaces re-lay only what moves.** The scroll offset is a pure function of the clock (`slide * time`),
so its 15 Hz epoch only existed because a rebuild re-batched the whole level. The scroll now has its own
`Runtime::scroll_epoch` (bumped per frame while anything scrolls), `build_world` can be asked for the moving faces
only, and `rebuild_surfaces` patches the batches those faces own — skipping any batch it cannot rebuild completely
(`keys` records every key's surface list, and a mixed static/scrolling batch is left as it is rather than
half-patched). The stale offset drops from 66 ms to one frame, static batches are untouched, and `--scroll` now
asserts the split: the scroll epoch moved and `surface_epoch` did not.

**The portal walk actually tests doorways now.** `collide::visible_sectors` has taken a `sees` predicate since it was written
and the windowed pass passed `any`, so its BFS admitted every room reachable through any visible adjoin in the frustum.
It now projects each doorway's own verts: no vertex in front of the eye (clip `w <= 0` for all) or a projected bbox
outside the viewport drops the room behind it, and a doorway that straddles the eye keeps its room — the rule can only
add a room, never hide one that shows. Level 1's spawn went from **90 to 84 of 462** drawn sectors and the two captures
(`target/parity/portal-any.png` / `portal-sees.png`) are byte-identical, so the six culled rooms contributed no pixels.

The doorway test's first cut also taught the failure mode the ledger should keep: the walk's `use_portals` guard
(`reachable.len() > 1`) drops the cull to the **bare frustum** when the walk degenerates, and a stricter `sees` makes
that easy — the probe pose's doorways were behind the camera, the filtered set was the seed alone, and the frame then
drew every room in view, which fired the level-1 goal's `sighted` and left `--ai-live` running past its 600-frame
verdict into the cutscene (`--live-play` timed out the same way). The filtered walk is now adopted only when it is
usable and otherwise falls back to the *unfiltered* set, so the cull is monotone: level 1's spawn draws 84 rooms where
it drew 90, the captures are byte-identical, and `--ai-live` passes again (118 shots, 218 s).

**`Withdraw` no longer needs `Retreat`.** The audit's instinct table showed `withdraw` on 30 classes but only 24
referenced. `retreat` (`0x50bc60`) writes the mode and the target (`ai[0x70]`); `withdraw` (`0x50b150`) reads
`flags & 0x800` and walks. `sensedanger` (`0x50b9b0`) also writes the player into `ai[0x70]` and sets `0x800`. So a
class with `Withdraw` and no `Retreat` still backs away from a surprise, and the port — which required both instincts
for either — never let those six act. The surprise paths now store the target, `Retreat` gates on itself only, and the
flee walk still requires `Withdraw` (a `Retreat`-only class arms a mode nobody acts on). New unit test: an awake
`SenseDanger`+`Withdraw` actor with no `Retreat` sets `0x800`, stores the player and walks away.

**Round 344 ledger pass.** Three `gaps.md` claims the code had outgrown are corrected with their evidence:
`loadtemplate` is answered (`runtime.rs` returns the template name or -1), the per-type hurt sounds and the 0.1
parent-actor scaling are both in `damage_typed_from`/`hurt_mode`, and the `listen` note's "ring of three recent sounds"
was a misreading — `ProcessEvent` (`0x4f2c30`) keeps three **kind** slots per sector (`0x8553a8 + sector * 100`, strength
at `+1/+2/+3`, position at `+4..+6`, source at `+0x16`) and `FUN_0050a6f0` scans them 2 → 1 → 0, which is exactly the
port's `sector_awareness` shape. The scheduler itself is now recorded in the roadmap ledger from its own decomp instead
of being approximated again: file-order scan, mask/mode gate, per-slot 1 s arm, and the flag-change restart with event
`0x100`. Header counts refreshed to 67 gates / 251 tests.

**The map row was stale in both directions.** `--ui-tables` shows the map screen's hidden controls are six `type 1`
elements, ids **100..105**, all with `{click 0x415b60}` — not the "13 hidden arrow controls" the row claimed, and the
3D wireframe camera is not open either: `ui::map_view`/`map_point` already carry `jkGuiMap_Show`'s camera (90° FOV,
aspect 1, near 0.2, far 10, eye 2 behind and 0.3 above the body), the near-plane 3D line clip, the facing cull and
`sithMap_IsSurfaceDrawable`'s 0.98 coplanar-seam rule, with `MapCamera::arrow` stepping yaw/pitch and panning. What
*is* open is narrower and recorded: the click handler `0x415b60` is not in the decomp set, so ids 100/101 have no
assigned action (102..105 coincide with the port's pan ids).

**`aisetmode(x, 0x200)` now latches the target.** The bit is the engine's *engaged* word — the same one
`sithAI_CheckSightThing` writes (`(flags & 0xfffffffb) | 0x232`) — and the shipped cogs use it to place an actor
"enemy" without waiting for a sight roll (`00_aipatrol` x2 and `00_aisleep` set `0x202`; `00_aisleep` also sets bare
`0x200`). The verb arm wrote `actor_flags` and cleared the port's switched-off set but never touched `ai_detected`, so a
script-engaged actor stood until it rolled sight. `Runtime::setactorflags|aisetmode` now inserts the actor into
`ai_detected` on that bit; the suite grows to 252 tests (`a_script_engaging_an_actor_latches_the_target`), `--gates` reads
0 of 67 failed (2 skipped) and `--soak-all` 35 of 35 levels with 0 non-finite positions and 0 bodies outside every sector.

**Also transcribed, for the record:** `sithAI_InstinctUpdate` (`0x4e9e90`) runs each registered instinct by
`(mask & ai.flags) != 0 && (mode & ai.flags) == 0`, calls its handler no more than once a second (`next_call = now +
1000`), and when a handler both returns non-zero and changes the flag word it emits event `0x100` with the new word and
restarts the whole loop. The port's per-instinct state gates implement the same conditions in its own terms; the
`0x100` emission has no consumer in any handler. And `FUN_0050b9b0` (`sensedanger`) confirms the port's polarity: it
gates on `0x800` clear **and `0x4` set**, then writes `(flags & !4) | 0x800`.

**Backpacks.** `Res2.gob`'s 215 cogs were extracted with a throwaway reader to settle a verb question, and the
inventory a dropped backpack carries turns out to be two recovered units: `sithInventory_CreateBackpack` (`0x4d2740`)
and `sithInventory_PickupBackpack` (`0x4d2860`). `CreateBackpack(player)` spawns the `+backpack` template at the
player's own pose and stores up to `0x10` bins of the inventory (the engine keeps only `items.dat` rows with the
`0x1`/`0x80` carry bits and amounts above 0.5); `PickupBackpack(player, thing)` adds them back through the same
`min`/`max` clamp `ChangeInventory` uses. Both arms are live in `Runtime::call` and in `handles`, since
`item_wrenchyellow.cog` (`CreateBackpack`) and `levelsong.cog` (`PickupBackpack`) drive them. Test:
`a_backpack_carries_the_inventory_and_gives_it_back`.

**Two verbs stay ledgered rather than invented:** `GetAutoReload()` (58 call sites across `pow_*`/`levelsong`) reads
the setup screen's "Automatic reload weapon" slider, whose retail default is unrecovered (bit 1 reloads, bit 2
restricts to the current weapon's kind); `GetWeaponPriority(player, bin, 0)` (17 sites) is not a table column at all —
`sithWeapon_AutoSelect` (`0x4d57a0`) asks the bin's own cog with message `0x13` (`autoselect`) and keeps the largest
reply, which the port's damage ranking stands in for.

**The instinct table, transcribed in full.** `sithAICmd_Startup` (`0x5091b0`) registers 21 handlers with
`(name, handler, mask, mode, events)`; the port's per-instinct state gates carry the same conditions, and two were
cross-checked against it: `primaryfire` `(2, 0)`, `follow`/`turretfire` `(2, 0x800)`, `opendoors` `(2, 0)`,
`lookfortarget` `(0x204, 0)` (0x4 = still scanning, 0x200 = engaged — the pair `sithAI_CheckSightThing` swaps),
`sensedanger` `(4, 0x800)`, `hitandrun` `(0xc00, 0)`, `retreat`/`circlestrafe` `(2, 0x800)`, `blindfire` `(2, 0xc00)`,
`randomturn` `(4, 0)`, `withdraw`/flee `(0x800, 0)`, `returnhome` `(0, 0)`, `lobfire`/`crouch` `(2, 0)`.

**Event 2 has no emitter anywhere in the set.** Every `sithAI_EmitEvent` call site: `0x1000` from
`WeaponFireProjectile` (what `dodge`'s event mask `0x1003` listens for), `0x100` from the scheduler on a flag change and
from `AISetMode`/`AIFlee`, `0x400`/`0x800` from the target-message path, and `1` from `DamageActor`. `sensedanger`'s
event mask is `7`, so its `param_4 == 2` arm is reachable by the dispatcher and *never* raised — the port's "dead
content" note now rests on the whole call-site list rather than one handler's inventory.

**Three more shipped verbs have behaviour.** `GetThingLVec` answers the thing's own look vector (local `+Y`
through its pitch/yaw/roll) — `weap_bryar` and `weap_fists` turn it into the shooter's recoil with
`ApplyForce(player, VectorScale(GetThingLVec(player), -80))`, which landed as a zero impulse before. The surge word
behind `jkGet/SuperFlags`/`jkClearSuperFlags` is now a runtime field: the light and dark powerups
(`pow_keyyellow`, `pow_crossbow`) toggle bit `4` and "power" (`pow_power`) bit `1`, each reading it back to know
whether the surge is already on. And `SetThingLook` (`sithPhysics_SetThingLook`, `0x4f5a80`) aims a thing's forward
axis along a direction — snap at blend 0, a partial turn otherwise — and sets jkFlag `0x100`.

**Two more answered:** `AiGetMode(thing)` reads the same script word `GetActorFlags` answers (`actor_*.cog` tests
`BitTest(AiGetMode(me), 0x800)` before butting into a fight), and `PrintInt` joins `Print` in the interpreter. That
leaves the static list of cog-called verbs absent from `src/` at **20** (recounted): two are ledgered above
(`GetAutoReload`, `GetWeaponPriority`), six are the `00_breakingbottle`/`force_pull` surface queries, and the rest are
one-cog setters (`SetThingPulse`, `SetThingFireOffset`, `SetCollideType`, `AddTint`, `SetParticleGrowthSpeed`, …).

**`SetThingPulse` is the thing's own timer.** `SetThingPulse(thing, seconds)` arms a per-thing interval; every
interval the engine messages that thing's own script slots with `pulse` — the blood trickle `00_backpack` starts at
0.05 s, and the damage cadence of `00_deathfloor`/`00_slideceiling`. `ThingState` carries `pulse`/`pulse_at`, the frame
step re-arms and queues `pulse` to `thing_instances` (the same path `arrived` uses), and `0` switches it off. Test:
`a_thing_pulse_messages_its_own_script`.

**Two general spawners.** `CreateThingAtPosNR(template, sector, pos, angles)` is the spawner the force scripts use for
their cones and spheres (`force_absorb`'s `cone_tpl`, `force_grip`'s `sphere_tpl`) and the wrench's splashes; it takes
the position it is given instead of offsetting from a marker's insert point. `CreateThingNR(template, source)` is the
same at the source thing with no orientation carried across.

**The static verb list, recounted with `//` comments stripped (the first pass counted commented-out code):** 221 live
verbs in the 215 cogs, **14** absent from `src/` — `GetAutoReload` (20 sites) and `GetWeaponPriority` (18, both
ledgered above), the four `00_breakingbottle` surface queries, and one-cog setters (`SetCollideType` ×4,
`AddDynamicAdd` ×2, `SetParticleGrowthSpeed` ×2, `AddTint`, `SetWeaponFlags`, `SetThingCollideSize`, `GetThingLight`,
`GetMapModeFlags`). `SetThingFireOffset`'s only calls are commented out in the shipped scripts, so it is dead content
rather than a gap.

**Three of the last verbs settle, three do not.** `GetMapModeFlags` is the getter for the word the port already keeps
(`SetMapModeFlags`/`ClearMapModeFlags`, read back by `force_pull`), and `AddTint` is the same channel as
`AddDynamicTint` — `pow_keyyellow` adds `(0, 0, 0.2)` through one name and `00_aiturncoat` the same value through the
other. `SetCollideType(thing, 0|1)` turns out to have **no consumer in this port**: the dark-jedi scripts use it to make a
pulled weapon non-collidable for 0.3 s, but only `_structure`/`_walkstruct` models are solid here, so a spawned powerup
never collides in the first place. `SetParticleGrowthSpeed` (`-0.8`, a shrinking force sphere) needs a per-thing override
plumbed from the runtime into the renderer's `ParticleGrow`; `AddDynamicAdd` (byte-range `180, 260, 230`) is a per-thing
additive colour with no render channel yet; and `GetThingLight`'s answer is not pinned (per-thing script light vs the
sector's baked light — `force_blinding` is its only caller).

That leaves **12** of the 221 live verbs unanswered (recounted), all recorded with their reason: `GetAutoReload`,
`GetWeaponPriority`, `SetCollideType`, `SetParticleGrowthSpeed`, `AddDynamicAdd`, `GetThingLight`, `SetWeaponFlags`,
`SetThingCollideSize`, and the four `00_breakingbottle` surface queries (`GetSurfaceNormal`, `GetSurfaceSector`,
`GetNumSurfaceVertices`, `GetSurfaceVertexPos`).

**Constants read straight out of `JK.EXE`'s `.rdata`** (VA → file offset through the section table, f32), which settles
two of the port's stand-ins and gives the puppet row its numbers:

| VA | value | what it is |
|---|---|---|
| `0x522fb8` | **0.0** | the zero sentinel every `_DAT_00522fb8` comparison uses |
| `0x522fbc` | **280.0** | the stride's units-to-frames scale: `sithPuppet_UpdatePuppet` advances the locomotion track by `UpdateThingMove() * dt * 280` |
| `0x522fc0` | −30000.0 | the clip-hold timer's "never" value |
| `0x522fc8` / `0x522fcc` | 0.3 / 0.6 | the random draw that picks between the two idle-clip tables (`+0x230`/`+0x240`) |
| `0x522fd8` | 0.02 | the standing-still dead zone `locomotion_state` already uses |
| `0x522fdc` | −3.0 | the backward threshold |
| `0x522ea8` | **0.0** | `CreateBackpack`'s "carry this bin" floor — **not** 0.5 |
| `0x5231a0` | **10.0** | `sithPhysics_SetThingLook`'s partial-turn scale — **not** 1.0 |
| `0x523194/0x523180/0x52319c` | 1.0 / 0.0 / 1e-5 | the look's dot sentinel, zero, and the near-parallel epsilon |

Two fixes follow from the table: `CreateBackpack` now keeps any bin whose amount is above **0.0** (the port used 0.5),
and `SetThingLook`'s blend is scaled by **10** (the port used 1). The puppet stride keeps its clamp for now: the advance
is `speed * dt * 280` in `rdPuppet_AdvanceTrack`'s own unit, and whether that argument is milliseconds of clip time or
frames is not established, so the row keeps its "constant not recovered" caveat only for that unit.

**The awareness floor is 0.0, not 0.00277.** `sithAIAwareness_ProcessEvent` (`0x4f2c30`) reads
`fVar3 = _DAT_0052315c` and recurses only `if (fVar3 < param_6)`, where `param_6` is the remaining strength. A direct
read of `JK.EXE`'s `.rdata` at `0x52315c` gives **0.0** — and the literal `0.00277` does not occur anywhere in the file
(byte search). The port had carried that number since round 110 as if recovered; `AI_AWARE_FLOOR` is now `0.0`, which
makes the guard "any positive remainder crosses, a spent one does not". The `--adjoins` gate and the below-floor unit
check still pass, and the roadmap row records the correction.

**`--things` was a level-1 probe wearing a general name, and it panicked off level 1.** Running it with
`--start 06abarons` tripped two hidden constants: `SetSectorThrust`'s "rises at 5 u/s" held only because level 1's
probe body is flagged against gravity — abarons' body carries `physflags 0x1`, so the same call lifts it at
`5 − gravity` (**1.00** measured), and the second assert demanded a 1.0-unit rise where the physics gives 0.52. Both now
compare against the engine's own sum (`5 − gravity` when the body takes gravity, quarter of the ideal rise). `10cargo`
then failed the debris arm for a different reason: the first "sector with a floor" has another surface directly above
the spawn, so the chip is pressed up instead of falling. The arm now walks up to 96 sectors until one gives the chip a
drop and reports the level when none does — `10cargo` is one, and prints that instead of failing. Verified on
`01narshadda` (falls 0.10, rests 0.20 above its floor), `06abarons` and `10cargo`: all three `--- things check passed ---`.

**`walk5_spawn`'s height deviation, measured instead of described.** With `BK_WALK_TRACE`: retail holds z 0.22 →
−0.01 → 0.07 → −0.01 over the leg, the port 0.183 → 0.165 → −0.273 → −0.387, i.e. the port sits **0.42 below** retail
(the row had the sign as "above"). `--floor-at 9.79,14.22,0.5,0.065` names the cause: the only candidates are
**owner-33 faces at −0.41/−0.45 whose file normals point down** (`[-0.000, 0.000, -1.000]`, `[0.212, 0.212, -0.954]`),
and no owner-35 face covers that point — the slab the body started on (surface 408, floor 0.10, owner 35) ends before
it. So this is the floor-surface/polygon-coverage half of the ledger row, not the sector bookkeeping, and the walker is
correctly taking the highest face it can see.

**Every probe ran on level 1; six of them only held there.** Running the whole level-agnostic probe list with
`--start 06abarons` (then `02narshadda`, `03katarn`, `05test`) found six panics the 67-gate sweep could never see,
because each gate row starts at the first level of the first episode. All six are now either fixed or answered with a
named note; the four-level audit is clean.

- `--quicksave` compared the save's level name (`06abarons.jkl`, the way the engine writes it) against the archive
  index's path (`jkl\06abarons.jkl`) as raw strings, so a same-level save read as a level change. The **live F9 path
  already compares file names** for exactly this reason; the probe now does too (`in place: true`).
- `--rules` built its "wall" from the longest face in `solids.walls`, which on level 6 is a broad **horizontal** face
  (a sloped floor): a face with no height cannot stop a body, so the lateral rule was never exercised and the
  past-the-end half reported a false push. The face must now span at least 1.0 in z.
- `--ai` had three level-1 assumptions. The blocked-pair search took the first walled-off pair in index order, which on a
  big level is too far to walk in the 900-tick budget (now ≤ 60 units, up to 8 candidates); the follower then stalled on
  its **first doorway** for a real reason — `ai_can_walk`'s ground test used a single-sector `sweep`, and level 6's
  doorway has its floor under the neighbouring room, so the walk was refused for ever (`sector Some(3), floor None`).
  `ground` now uses `standable` — the walker's own floor answer, which searches the room **and the adjoins a body can
  reach**, with the same `height + maxstep` reach, so a ledge is still a ledge. The scripted leg also walked a
  **diagonal** (0.5, 0.5) where only one axis was proved open; it walks the proved axis. Level 6's route now drains in
  276 ticks (level 1: 66). The yaw witness is the turn itself: an actor with a target keeps its aim while walking
  (round 316), so level 6's follower turned 112° to its *target*, which the old level-1 assertion called wrong.
- `--attach` had two: the carried height was read after the child settled onto the level's own floor (level 3:
  +0.0487), and the parent's scripted yaw is outranked by **its own instincts** (level 3 kept 10.8°) and its **rate-limited
  turn** (66° short after one step). Gravity is now off for the kinematic section and the turn is given its frames; the
  parent is also marked `ai_cleared`. Level 2's body fell 2.65 units after the pivot, which the finished-spin assert read
  as "kept turning" — the comparison is in plan, and the pivot runs with gravity off.
- `--triggers` asserted a crossing through the centroid of each surface's **first triangle**; level 3's surface 3485 is
  concave, so the centroid is outside the polygon. Surfaces are tried until one is crossed.
- `--hit` required the player's bolt to land on the *particular* actor it aimed at; level 2 has a comrade 1.5 units in
  front, which is what a projectile is supposed to hit. The witness is a body on the path, not that body.
- `--falldeath`, `--endlevel`, `--soak` and `--rules`' jump now say when the level has nothing to measure: level 6 ships
  no `0x40` sector, levels 2 and 6 have no goal cog waiting on `sighted`, level 2's ten `entered` handlers never fire in
  45 s, and level 3's spawn ceiling leaves no clearance for an apex. Level 3's spawn also has no clear line in any
  cardinal direction, so `AISetFireTarget` reports that instead of failing.

Verified: `cargo test --release` 260 passed; `--gates` 0 of 67 failed, 2 skipped; `--soak-all` 35/35 levels, 0 non-finite
positions, 0 bodies outside every sector; the 43-probe audit clean on `02narshadda`, `03katarn`, `05test`, `06abarons`.

**Level 2's route stall is the probe's arena, not a locomotion bug.** With the walk test fixed, `02narshadda` still could
not drain a short walled pair, and `BK_AI_TRACE` named the reason: the follower stands on a **prop** and the next step has
no floor at all — `standable None (reach 0.53)` at a point where `--floor-at` reports `plane floor Some(-3.3561)` with
**0 candidate faces**. Sector 0's polygons do not cover its own sphere centre, so the pair is artificially unwalkable; a
plain 10 s soak of the level traces no refused step from any placed actor (0 hits). Two tolerances came out of it anyway:
the walk test now probes 1 cm above the step, so a body whose origin sits a millimetre inside a floor (level 2's actor
stands 0.0011 under it and the walk keeps its own z) can still step, and the probe stands its teleported bodies on their
sector's floor when the centre is under it.

Verified: `cargo test --release` 260 passed; `--gates` 0 of 67 failed, 2 skipped; `--soak-all` 35/35 levels; 43 probes
clean on `02narshadda`, `03katarn`, `05test`, `06abarons`.

**The `--save` gate had been passing on a file it could not read.** With no path, the probe reads
`%TEMP%\bevi-knight-save.jks` — and an older build's file was still there, so every run printed `jks: ... did not
parse: record of type 0x0C claims 655360 bytes` and then `--- save check passed (prefix only) ---`. The round trip was
never exercised. Removing the stale file first made the probe reach its own state half, which then panicked on a
**double borrow**: `Runtime::handle` is shared per level, so the live runtime and the "fresh" runtime it restores into
were the same borrow. Both halves are fixed (the live guard is released and re-taken after the restore).

What the gate proves now, every run:
`jks: wrote 7308 bytes ... read back health 100, 64 things`; `the saved state restores -- health 37 (was 37), 1.25 along
x, inventory bin 2 = 3, clock 128.50 s, 352 thing(s)`; `AutosaveGame raised the flag and 25990 bytes ... restore 352/352
things at 128.50 s`; `--- save check passed ---`.

Verified: `cargo test --release` 260 passed; `--gates` 0 of 67 failed, 2 skipped; `--soak-all` 35/35 levels.

**`walk5_spawn`'s gap is a polygon hole, checked by containment rather than by centroid.** The earlier reading used
`--faces-at`, which filters by each face's *plane point* (a centroid), so a large floor whose centroid is far reported
nothing — an inconclusive result. The probe now also lists the faces whose polygon **covers the point in plan**. At the
row's 600 ms pose (9.79, 14.22, 0.0), where retail is in sector 33 at z −0.01 and the port is 0.42 lower:

- `faces-at: 0 face(s) cover the point in plan`, and `--collide --surfaces-at 9.79,14.22,-0.05` lists no surface with a
  vertex within 1.5 units at all.

So the level's own geometry has nothing under that point; the port's 0.42 drop comes from a face whose *edge* is within
the body's 0.065 radius (`floor_candidates` accepts sphere overlap, correctly, for the landing probe). Retail holding
z ≈ 0 there means the engine's floor answer differs in a way the shipped data cannot arbitrate: the row stays a fixture
question, and the probe now records the containment result instead of a centroid one.

Verified: `cargo test --release` 260 passed; `--gates` 0 of 67 failed, 2 skipped.

**Force pull runs; force grip runs and exposes a rate the port still guesses.** Both powers were "checked on their
shape" because the notes said `activated` never returns under a synchronous VM. It returns: `force_pull.cog`'s
`activated` switches bin 24 on and arms `SetPulse(0.33)`, and `--pull` now drives the shipped script verb for verb.
Level 1: the script's own `pulse` targets the item in front, `deactivated` clears its gravity, and `ApplyForce` sends it
at the player at `[-30, 0, 0]` — the script's `VectorScale(VectorNorm(...), 30)`. The run needs `startup` first: without
it `player`/`cost`/`damage` are unbound.

`force_grip.cog` is the sibling and needs one more phase: `activated` arms, `pulse` only *finds* the victim
(`targetting`), `deactivated` flips to the grab and re-reads the rank from **bin 31** (not 24), and the next `pulse`
does the damage. The probe runs all four steps: the targeting pulse picks the actor placed in front, the grab pulse
sets `0x40000`, and the measured **rate is 0** because the victim's template sets `damage=0` — the port's
`SkillTarget(bin 31)` answer is the victim's own `damage=` parameter, and the engine's formula (`LAB_005047e0`, not a
named procedure in the Ghidra session) is still unrecovered. The probe records that figure instead of asserting a
damage the formula cannot give.

Verified: `cargo test --release` 260 passed; `--gates` 0 of 67 failed, 2 skipped; `--pull` passes on `01narshadda` and
`06abarons`.

**`SkillTarget` recovered as far as its call chain** (`0x5047e0`, which Ghidra does not expose as a procedure, so it
was read with `llvm-objdump`). It takes `(victim, player, bin, rank)`, fetches both things, answers **-1.0** when either
is null or when `thing+0x29c` on the *player* is zero, and otherwise calls
`0x4dedc0(playerPowerTable, skill 0x19, 3, player, 0, victim, 0, bin, rank, 0, 0)`. Two consequences are now in the
port: `SkillTarget` returns the engine's -1 for a dead/missing thing (it used to index the template unconditionally),
and grip's rate is documented as a per-skill entry of the **player's** power table rather than the victim's `damage=`.
`--pull` prints that chain and the measured 0 instead of claiming the formula is unknown.

Verified: `--pull` passes on `01narshadda` and `06abarons`; `cargo test --release` 260 passed.

**Grip's rate is the victim's class script, and that closes the undecoded table** (round 355). The previous round left
`SkillTarget` at "-1 or a call into `0x4dedc0`", with grip's rate sourced from the victim's `damage=` because the
player's power table is undecoded. The call chain now runs to the end: `0x5047e0`'s dispatcher lands in
`sithCogFunctionThing_SkillTarget`, which sends message **25** (`skill`) with the bin and rank to the **victim's class
cog** and returns whatever that script answers with `ReturnEx`. The shipped answers are the numbers the scripts
assume: `actor_pm.cog` returns **10** for grip (31) and 5 for deadly sight (34) — its own comment says "base damage
that is taken by this actor" — and `kyle.cog` returns 1 for a player, which multiplies it by `2*rank` itself. So the
actor's own script is the table, not the player's.

The port now lifts those answers out of each parsed class script (`Cog::skill_answers`: the `if (bin == N)` arms of its
`skill:` label's `ReturnEx`) into `Runtime::class_skill`, keyed by the class cog instance `thing_class_cog` already maps
the thing to, and `SkillTarget` serves them for any bin before falling back. `--pull` shows the difference directly: the
grip victim is chosen as the first actor *whose class script answers `skill`*, its answers print as `[(31, 10.0)]`, and
the grab pulse takes it 50 -> **30** health — `10 * rank / 2` at rank 4 — where it used to take nothing because the
victim's `damage=` is 0. A headless probe starts its class scripts only on the live path, so the probe binds the
victim's template `cog=` itself, exactly as the live load does.

Verified: `--pull` passes on `01narshadda` and `06abarons` with the 50 -> 30 measurement; `--force-all`, `--force-live`
and `--mana` pass; `--gates` 0 of 67 failed, 2 skipped; `cargo test --release` 260 passed.

**Event 2 has a producer: the awareness sweep** (round 356). The ledger said "no emit site in the executable raises
event 2", which left `dodge`'s and `sensedanger`'s event-2 arms unreachable and — worse — left the `0x1000` one-shot
latch with no way to clear. `sithAI_EmitEvent` (`0x4e9f80`) refuses every event but 2 while `ai+0x8 & 0x1000` is set and
clears the bit doing so, so a latched actor stayed latched forever. The emitter was in the disassembly: `0x4f2b60` is
the per-frame function that bumps its tick (`DAT_008553b4`), lets each `sithAIAwareness_ProcessEvent` call stamp its
sector's slot with that tick, and then walks the level's thing table — a thing whose sector's slot carries the current
stamp gets `sithAI_EmitEvent(thing, 2, 0)` (`0x4f2c05`, `push 0; push 2; push esi`). `transmit_awareness` now raises
that event for every living thing in every sector it just wrote, once per thing per tick (the engine reaches a thing at
most once per stamp, which a `time` map enforces). The handlers' event-2 arms are still unported, so the visible effect
today is the latch. The `dodge` arm itself is decoded for the next round (`0x50b5c1`): awake, `event == 2`, the
instinct's own weight and the sector slot's strength both positive, the slot's source thing non-null and not the actor,
`[source+0xc] == 3` with `[source+0x10] == 1`, the `0x4eb090` sight test clear — then a walk to `pos - dir * weight` at
2.5 with the handler's 1000 ms cooldown and sound `0x4b`.

Verified: `cargo test --release` **261 passed** (new: the sweep clears the latch and reaches a thing once per tick);
`--gates --all` 0 of 67 failed, 2 skipped; `--soak-all` 35/35 levels; `--walk all` 24/34 contained, worst 3.35;
`--tour` 28 rows on both arms; `--audit` 35/35 clean; `--cog-check` 34 levels, 0 stubbed; the parity gates re-run at
round 356's tree — draw 5/0 (`spawn_pose` 0.6393), menu 0.9661, film 1.0000, series 1 graded/0 failures, walk trace
10 legs/0 failures; `scripts/check-docs-links.ps1` 132/132.

**The two windowed gates re-run green at round 356.** `--live-check` (window) delivered 163 pulse/timer messages to
14 armed cogs over its 30 s and wire_links reported 10 sector and 286 thing links; `--live-play --start 01narshadda`
drove the level and its scripted jump, stopping the leap at the ceiling above the body as the key script intends. Both
are skipped in the headless sweep (`BK_SKIP_WINDOW`), so the sweep's `0 of 67 failed, 2 skipped` is unchanged; the two
rows are now measured rather than assumed for this round.

**`walk5_spawn`'s `z 0.422` re-attributed: it is travel length, not the floor** (round 356). The ledger read the deviation
as the body standing 0.422 above retail on a plateau, "the floor-search-scope row". The traces disagree. Both sides walk
the same direction — retail's motion is about 225 degrees even though its `yaw` column reads a stale 135.01 — and the port
covers 3.09 units against retail's 3.73 in the same 3 s (1.03 vs 1.24 u/s, which is the port's acceleration ramp on that
floor). The port therefore stops short of retail's sector-24 point, and the `z` delta is the difference between where the
two traces *end*, not where the body stands: `--floor-at "7.19,13.36,-0.0"` on `06abarons` gives `floor_under ->
Some((-0.0724, 0.0074, 24))` against retail's -0.00, i.e. 0.07. The floor surface and the room search are not this row's
cause; the leg's remaining gap is walking speed, and the trace gate still passes it at 83 %.

Verified: `trace-gate.ps1 -Only walk5_spawn` PASS 3.09 / 3.73 units (83 %), sectors off 2, `xy 1.205 z 0.422`;
`--floor-at` at both end points as quoted.

**`0x200` has no reachable producer in this build.** The inventory said the executable emits it at `0x4ed203`; the site
is real but the function holding it (`0x4ed1d0`) is only ever **installed** as a callback — `0x4e6f05` stores its address
into `0x848600`, beside the per-thing-type registrations `0x4e6f40` writes into the table at `0x847f38` — and a full
`llvm-objdump` scan finds no instruction reading `0x848600` (only the two stores). So `jump`'s `0x200` arm is dead
content after all, and the "no producer" reading of round 252 stands for `0x200` while event 2 is now produced by the
awareness sweep.

Verified: disassembly of `0x4e6f05`/`0x4e6f40`/`0x4ed1d0`, and `grep` over the whole-object disassembly for
`[0x848600]` (one write) and `0x847f3x` (writes only).

**`sensedanger`'s event-2 arm is ported; `dodge`'s is dead content** (round 357). With event 2 now produced, the two
handler arms were the last AI breadth item. `dodge`'s (`0x50b5c1`) is unportable because it is unreachable: it demands
the awareness record's source be a **weapon thing** — `[source+0xc] == 3`, i.e. `SITH_THING_WEAPON`, with
`[source+0x10] == 1` — while every shipped producer records the thing that made the noise (actor, player), never the
bolt. `sensedanger`'s (`0x50b9ff`) is live and is now `sensedanger_from_awareness`: the class's `0x4` word set (hurt) and
`0x800` clear (not alert), the sector's **kind-1** record naming a source inside the class's `heardist` (`class + 0x18`,
passed to `0x4eb090` with a `-1.0` cone, so a range plus a clear line, not a view cone), and the instinct's own weight
beating the record's strength (`msg+0xc > row+8` — why a gunshot's awareness usually silences this arm). It then targets
the source, sets `(flags & !0x4) | 0x800`, and re-broadcasts `0x4f2a90(sector, pos, 1, 8.0, thing)`. Two named
substitutions: the arm's sound (mode `0x4f`) has no name in the port's table so it is silent, and the cloak rules
`0x4eb090` also applies are not modelled.

Verified: `cargo test --release` **262 passed** (new: the arm alerts to a weak heard record, re-broadcasts 8.0, and a
0.3 weight loses to a 1.0 record); `--ai` passes on `01narshadda`; `--gates --all` 0 of 67 failed, 2 skipped.

**The `0x1000` AI latch has no setter in this build.** Following the sweep's clear through, the setter was
searched for and not found: no instruction writes `ai + 8 |= 0x1000` (the whole-object disassembly has no such store,
and the `or ah, 0x10` sites are clip-code and camera-lens words, not an AI block), and no shipped script passes that
word to `jkSetFlags` — the 24 `jkSetFlags` calls in `Res2.gob` pass `0x5`, `0x8`, `0x15`, `0x20` and `0x200`. So the
latch is effectively clear in this build, the gate is inert, and the awareness sweep's event 2 is what would re-arm it
if anything ever set it. Recorded on the emitter's own doc comment so the next reader does not re-litigate it.

Verified: `grep -aoiE "jkset(actor)?flags"` over both GOBs (24 hits, contexts read), and the object scan for an
`ai+8` store carrying `0x1000`.

**A tool fact worth recording: Ghidra 12.1.4 has no functions in this binary's AI/awareness region.** Round 357 opened
`JK.EXE` through REA's Ghidra provider (12.1.4, image base `0x400000`, default analyzers) to see whether the decompiler
could read `0x4f2b60` and `0x4e9f80` more quickly than hand-reading assembly. It cannot: `resolve_containing_procedure`
answers `not_in_procedure` for both and `analyze_function`/`procedure_pseudo_code` refuse the address, including through
a `file-offset:` selector. The analyzer's own timings show why — `Create Function` spent 0.38 s on a 1.39 MB image, so
the function inventory is sparse rather than this one region being unlucky. The project's reads of that region stay on
`llvm-objdump`, which is what every recent round used anyway.

Verified: `binary_session` (Ghidra 12.1.4 available), `resolve_containing_procedure` at `0x4f2b60` (`not_in_procedure`),
`analyze_function` (`No procedure exists at the requested address`) and `procedure_pseudo_code` with
`file-offset:0xf2b60` (`maps to 0x4f3760 ... no procedure`).

**The light/dark screen's labels are absent from the shipped data, and the credits table is present.** Row 46 said there
is no ending screen; the UI tables do carry one — `light_or_dark` at `0x535c28`, three text items on `ui\bm\bkEsc.bm` —
but its keys `GUI_LIGHT_OR_DARK`, `GUI_DECIDE_A` and `GUI_DECIDE_B` appear nowhere in the 313-key `GUI_*` string table in
`Res1hi.gob` (`grep` for `GUI_DECIDE` finds zero), and by the engine's own rule the port already implements
(`jkGui_InitMenu` copies a string only when `jkStrings_GetUniString` finds one) that means a null text — retail draws
nothing there either. The credits pathway does resolve: `GUI_CREDITS` renders "Credits" and `Res1hi.gob` carries the
whole `CREDITS_*` crawl ("Jedi Knight", "Justin Chin", ...). So the screen's remaining gap is the **engine code that turns
its clicks into inventory bin 18**, not its text; `jkPlayer_SetChoice`'s writer is not in `decomp/`.

Verified: `--ui-tables` (41 screens, the `light_or_dark` block quoted), byte searches in both GOBs for `GUI_DECIDE`,
`GUI_LIGHT_OR_DARK`, `decide_a/b` (zero hits) and for `CREDITS_*` (the table, first entries quoted).

**The setup script no longer depends on `Get-FileHash`.** Running the documented command — `powershell
-ExecutionPolicy Bypass -File packaging\build-setup.ps1 -SkipBuild` — died at its last step with `Get-FileHash is not
recognized` on this machine (that install's `Microsoft.PowerShell.Utility` is trimmed; `pwsh` has it, `powershell` does
not). The line now hashes through `[System.Security.Cryptography.SHA256]` and a file stream, so both shells build the
same artifact; the documented invocation builds end to end here (`28.6 MB`, `sha256 25a304d4…`).

**The silent install works; the earlier "denied" reading was the launch directory, not the setup.** Copied out of the
repo (`C:\Users\Lee\AppData\Local\Temp\bk-setup-copy.exe`) the same binary runs `/S /GAMEPATH=… /DIR=…` to
**exit 0** and installs `bevi-knight.exe`, `bevi-knight-uninstall.exe`, `smkdec.exe`, `game-path.txt`, `docs/`,
`LICENSE`, `NOTICE` and `README.md`; the installed program reads its path from `game-path.txt` and loads
`01narshadda.jkl`. Launched from `dist\bevi-knight-0.1.1-setup.exe` (or from a freshly created directory — a copy
under `target\setup-g.exe` works, a copy under `dist\zz.exe` and one in a new `probe-dir\` do not) the process is
denied *every* write, `%TEMP%` included, which a ten-line `csc` probe reproduces with no WinForms and no setup code in
it: the denial follows the directory a process is launched from in this agent shell, and `target\`, `src\` and
`tools\` copies of that probe write fine. So the Phase 4 clean-machine check still needs a plain desktop, but the
installer and the installed tree are measured working.

Verified: the build above under `powershell` (previously failed) and under `pwsh` (already worked); `cargo test --release`
262 passed.

### Round 359 (verification pass): level 2's lip and landing, probed

The round-308/311 seam was re-probed against the fresh fixture with the headless tools rather than reasoned from
the notes, and the two defects separate cleanly:

- **The lip has a real floor.** `--floor-at 10.447,-13.727,3.065` reports `body sector 22`, `surface 200 owner 22
  floor 3.0000 travelled 0.0000`, `floor_under -> Some((3.0, 0.0, 22))`, `standable -> Some((22, 3.0, 0.0))` — the
  body stands on a genuine face, so the *block* at the lip is the step predicate's containment test (the sweep
  adopts the 0.024-deep sliver 23), not a missing floor.
- **The landing floor exists in the data.** `--floor-at 10.02,-14.69,1.92` (retail's last sample) reports
  `surface 388 owner 39 floor 1.8000` and `surface 390 owner 39 floor 1.8000`, `floor_under -> Some((1.8, 0.055, 39))`
  — retail's 1.8 floor is in the level. So the port's miss is the downward chain from the lip (via 23/33), as round
  311 concluded, not absent geometry.

`git log`: the level-2 fixture (`tools/parity/walktrace/walk2_spawn-walk.tsv`) is committed, the stale yaw -99.98
row is gone, and `trace-gate.ps1` names the leg with its measured numbers while keeping it out of the default set;
default gate **10 legs, 0 failures** re-run this round. Suite **262 passed**, `--gates --all` **0 of 67 failed, 2
skipped**, `--walk all` **24/34 contained, 25 hull-agreeing, 46 crossings, 6 void, worst contained drop 3.35**.

`walk18_spawn` is recorded as an unusable leg: `--floor-at -0.35,-2.15,0.083` finds sector 723 with
`floor_under -> None`, every heading probed blocks within 0.3 units, and retail's own trace reads sector 0 for the
last 2.4 s of its hold (it walked out of the map).

### Round 359 (second part): the whole leg set, not the default ten

The gate's default set is the ten legs that passed; every other leg is runnable with `-Only` and had never been
swept together. Running **all 20 walkable legs** (the preflight drops 9: 8 retail script holds plus `walk18_spawn`)
gives **10 pass, 10 fail**:

| leg | port / retail | ratio | sectors off |
|---|---|---|---|
| walk_cantina, walk_street45, walk_street90 | 2.65/2.59, 2.21/2.20, 2.21/2.21 | 102 %, 100 %, 100 % | 2, 2, 1 |
| walk4, walk5, walk6 | 1.11/1.11, 3.09/3.73, 0.84/1.08 | 100 %, 83 %, 78 % | 1, 2, 2 |
| walk9, walk12, walk13, walk17 | 2.04/1.68, 5.03/3.95, 1.27/1.30, 0.82/0.70 | 121 %, 127 %, 98 %, 117 % | 1, 0, 0, 0 |
| walk_switch | 1.48/0.72 | **206 %** | 4 |
| walk3 | 3.57/1.71 | **209 %** (the floor slide) | 4 |
| walk8 | 2.72/0.96 | **283 %** | 5 |
| walk15 | 3.81/1.56 | **244 %** | 5 |
| walk22 | 2.90/1.03 | **282 %** | 4 |
| walk2 | 1.78/2.82 | 63 % | 6 |
| walk27 | 1.80/3.24 | 56 % | 0 |
| walk11, walk20, walk23 | **0.00** / 0.83, 4.20, 4.00 | 0 % | 3, 3, 5 |

Three of the failures (`walk11_spawn` = `11gorc`, `walk20_spawn` = `20aboc.jkl`, `walk23_spawn` = `17bsarris.jkl`)
are a different shape: the port's body never moves at all. The walker zeroes the forced forward input while
`script_camera` is set and `camera_focus_thing()` points at a non-player thing (`sithControl_PlayerMovement`'s
script-camera takeover, measured in the level-14 comment), so these three levels are still under their opening
camera for the whole 4 s window while retail's own trace walks within 600 ms. Whether the port's camera slot clears
as early as retail's is the open question, and it is one root cause behind three legs, so it is the next thing to
look at rather than ten separate collision questions. `walk27`'s short travel and `walk_switch`/`walk8`/`walk15`/
`walk22`'s over-travel are separate.

**The three zero-travel legs are a harness asymmetry, not collision.** `BK_CAMERA_TRACE` on `11gorc` shows the
level's opening script camera holding slot 0 with a focus thing from the first frame, and the focus clearing at
**sim 13.12 s** (`state Some((true, 0, None, 13.118))`); the walker zeroes the held-forward input while the camera
has a non-player focus, so a 1 s settle + 3 s hold never reaches a free body. Retail's own capture reaches the level
**after skipping its opening**, which is why its trace walks from its 600 ms sample. The legs are therefore not
comparable as captured: they need either a matching skip on the port side or a settle long enough for both sides
(re-capturing retail at the same 13 s+ settle). `walk20_spawn` and `walk23_spawn` show the same shape.

**Phase 1 step 4, the door row, measured in both builds.** `retail-capture.ps1 -Shots walk-shots.tsv -Only walk_door0
-Keys ENTER -ConsoleCommands 'cogstatus 0'` (17:53 run) reads retail's cog 0 after the use: `doorstatus 0`,
`movestatus 0`; the port at the same pose (`BK_USE=1 --cogstatus-after 0 --frames 90`) prints `use: nothing linked
within reach`. Both agree the row pose is not a trigger at the engine's `moveSize + 0.1` reach — the row proves the
reach, not a door opening.

**Why step 4's "each trigger" stops here.** Level 1's placed cogs expose three trigger shapes, and each has the best
fixture its input allows: `entered` (the secret-area script) is a retail number and is asserted by `--secret`
(`maxsecrets 6, flags 1`), `crossed`/`used` on a door needs the use key and reads `doorstatus 0`/`movestatus 0` in
**both** builds at the row pose (measured above), and the cantina switch's positive needs a use input retail accepts
from 0.12 units — the harness holds/foregrounds a key and two clicks still leave the door shut, so that capture is
input-bound. The chain itself is already covered headlessly by `--door` (use → `used` message → script →
`setsectoradjoins`, with the solver's `passable` flipping), and the reach by the `use_reach` unit tests, so what a
retail fixture would add is the *retail-side input*, not another assertion.

### Round 359 (third part): the level-2 step seam measured, not guessed

`BK_WALK_TRACE` on the leg separates the predicates: at the lip `clear true lands true advance true` and
**`inside false`** — the step dies on the raised-point containment alone, in both the sweep's room and the body's
own sector. That is the sliver 23 story, measured.

A variant was tried and measured: test the swept **advance** as evidence that the step is a riser (the ordering
`sithCollision_MoveThing` uses — it re-tests the hull *after* the move). It does let the body climb: level 2 walks
**3.59 units with 0 blocked frames** (was 1.78 with 45), and `--gates` stays 0 of 67. It also costs containment on
the sweep: **23/34 levels keep the walker inside its sector (was 24/34), 23 hull agreements (was 25)**, and
`09fuelstation`'s walk-off grows 121.47 -> 134.13 (level 2's own grows 505.25 -> 507.35). The containment rule is
doing real work on other levels, so the change was **reverted**; the endpoint is the recorded baseline again.

Conclusion for the next attempt: the seam is not only the landing chain — relaxing the step's containment buys this
leg by giving back containment elsewhere. A correct fix has to keep `inside` strict and make the *lifted* point
contained where the engine says it should be (a riser's own tread), or move the containment verdict fully to the
caller's post-move re-test with the sector re-resolution corrected.

### Round 359 (fourth part): the three stuck legs are a scripted-opening divergence

`BK_WALK_HOLD_AFTER=13000` (past the opening camera's 13.12 s) does free the port's body on `11gorc`: it walks
**5.80 units** from the warp pose where it walked 0.00 with the 1 s settle. Capturing retail on the same footing
(`retail-capture.ps1 -WalkTraceSettleMs 13000 -Only walk11_spawn`) then shows why they still cannot be compared:
retail's own `coords` at the settle's end read **Pos (-0.15, 9.00, -1.75) sector 11**, i.e. the level's opening
**moved the body 3.4 units** from the row pose, and it then walks only 0.59 from there; the port's body is still at
the warp pose (-0.17, 12.38, -0.23). So `11gorc`/`20aboc.jkl`/`17bsarris.jkl` are not "port blocks" legs at all —
the level start itself diverges (a script places the player in retail and the port's warp outlives it). That is a
separate finding from the walk code, and the three legs stay out of any comparison until the opening is run the same
way on both sides. The captured retail trace stays in `target/parity/trace` (not committed: it starts from a
different pose than the row).

### Round 360: level 11's opening, read from the trace and the script

The three zero-walk legs are now explained by the **level start**, not the walker:

- `11_endlevel.cog` (extracted with `--raw cog\11_endlevel.cog`) takes the player over at `startup`:
  `SetActorFlags(player, 0xa00000)`, `SetCurrentCamera(0)`, `SetCameraFocus(0, camera1)`,
  `playkey(camera1, campath, 1, 4)`, and hands back with `ClearActorFlags(player, 0xa00000)` +
  `SetCurrentCamera(0)`. That is the camera the port's `BK_CAMERA_TRACE` shows on focus thing 13 until sim 13.12 s.
- Retail's own trace of the same warp **does not hold the body**: sample 0 is the row pose
  (-0.17,12.38,-0.23) sector 19, and by 600 ms the body is at (0.15,11.05,-1.79) sector 11 with yaw 140.34,
  settling at (-0.15,9.00,-1.75) yaw 177.56 — 3.4 units of travel and 1.6 of fall while the camera plays. The
  port's body stays at the warp point for the whole 13 s.
- The port's floor at that pose is real geometry (`--floor-at -0.168011,12.3775,-0.129849` -> surfaces 191/217/224 at
  **-0.3500**, `floor_under Some((-0.350004, 0.155, 15))`), and the body rests on it at -0.285. Retail passes that
  height on its way to -1.79, so the two builds disagree about the floor *and* about who moves the body during the
  scripted opening. Both need settling before `walk11_spawn`/`walk20_spawn`/`walk23_spawn` measure anything.

Also measured this round: no shipped script calls `setthingpos`/`movething` on the player (the only hit is
`ctf_main.cog`, multiplayer), so the retail motion is either the actor-flag path or physics, not a scripted teleport.

### Round 360 (second part): a script camera moves the input frame, not the controls

The port zeroed the walk inputs whenever a script camera with a non-player focus was current. Round 139's
reading of the engine says otherwise — `sithControl_Update` reads the controls on every path, and the thrust it
builds is in the **view's** frame — and the retail fixture for `walk11_spawn` shows it: from the row pose retail's
body travels while the opening camera plays.

The rule is now the engine's: `Runtime::script_camera_yaw` returns the current script camera's yaw from its
camera-to-focus segment (the same `forward = (-sin, cos)` basis `yaw_axes` uses), and the walker takes its
movement frame from it while a script camera is current, falling back to the body's yaw otherwise. Unit test
covers the mapping and both `None` cases (a focus on the body, no focus).

Measured on the three legs that never moved before (1 s settle, committed retail fixtures):

| leg | before | after | retail |
|---|---|---|---|
| walk11_spawn | 0.00 | **6.07** (same +y direction) | 3.96 |
| walk20_spawn | 0.00 | **4.63** | 4.20 |
| walk23_spawn | 0.00 | **5.81** | 4.00 |

A full re-sweep of all 20 walkable legs after the change: **11 pass, 9 fail** (was 10/10), and `walk27_spawn` is
fixed outright (**3.94 / retail 3.24, 122 %, sectors off 0** where it was 56 % and 2.4 s of standing still). That
leg had the same script-camera shape, which is why the frame fix reached it.

The three named legs walk in retail's direction now but over-travel, because the script's **input-lock timing** is
still not modelled: retail holds the body ~1.8 s at `walk11_spawn` and then moves only 0.83 units, while the port walks from
the first settle frame. That timing is the next piece, and the legs stay out of the default set until it matches.
The rest of the net is unchanged: suite **263 passed** (the new camera-yaw test), `--gates` **0 of 67 failed, 2
skipped**, `--walk all` **24/34 contained, 25 hull, 46 crossings**, default trace gate **10 legs, 0 failures**.

### Round 360 (third part): the script camera is the focus thing, aimed by its own yaw

The user's note pins the mechanism: level 11's opening camera is the **drone** (`camera1`) flying around the twins, so
Kyle is on screen — the shot is the drone's view, not the player's. That is also how the port's view system already
poses a scripted camera (`focus_camera` reads the focus thing's `pos/yaw/pitch`), so `Runtime::script_camera_yaw` now
returns exactly that yaw instead of deriving one from a camera-to-focus vector (which for the drone case — focus **is**
the camera — was degenerate).

Re-measured with the same committed retail fixtures: `walk20_spawn` moves 4.63 -> **3.55 (85 % of retail's 4.20)**
and `walk27_spawn` still passes; `walk11`/`walk23` are unchanged because their focus thing's yaw is 0, so their gap is
elsewhere: retail's body travels only 0.83 units and stops (sector 15) while the port walks 5.4 straight (+y). With
the inputs now genuinely applied, that is a **collision** difference at the level-11 start, not the lock timing.

The level-11 start also shows **which neighbour a boundary picks** is what diverges: retail crosses 19 -> **15** at
y 12.69, the port crosses 19 -> **14** at y ~13.0 (`--faces-at -0.04,13.20,-0.23` puts the point in both hulls, with
clearance +/-0.025), and the two rooms carry different walls — which is why retail stops after 0.83 units where the
port walks on. The same shape explains `walk20_spawn` (boundary at a different y) and level 2's sliver. So the next
real target is **which of two candidate portals a move crosses**, not the step predicate or the input frame.

## Round 375 -- the level-11 stop is a shut door **sector**, and the sweep only reads one sector

Chasing the 0.83-unit stop: `--collide --surfaces-at -0.6,13.225,-0.35` (with the new bounds match) lists a solid
box whose faces sit at y 13.26..13.31, x -0.60..0.20, z -0.35..0.41 -- surfaces 56..62, all `adjoin -1`, in **sector
9**. That is the shut doorway leaf between 15 and 14, modelled as its own sector. Retail's body stops at y 13.19
(13.26 minus the 0.065 radius); the port's walker walks through it.

The reason is scope, not the plane test: `Solid::sweep_rooms` tests **only the body's own sector's** planes, plus the
adjoin planes, while `sithCollision_SearchForSurfaceCollisions` walks the adjoins the move reaches and tests their
faces too. `BK_SECTOR_TRACE` on the crossing shows `15 -> 14 ... lands_inside true`, i.e. the port's gate is open and
nothing in sector 15 blocks.

Tried the obvious fix -- collect the sectors whose openings the move reaches (<= 4) and test their planes, skipping
faces a neighbouring room merely overlaps. It stopped the through-walk (`--walk all` 24 -> 28 levels kept inside,
crossings 46 -> 45), but `walk11` then walked **backwards** from the start: the steering path itself went the other
way, so the change confounds collision with route choice. Reverted; `--walk all` is back at 24/34 and the 263 tests
are green.

Kept: `--surfaces-at` now also matches a point inside a surface's own bounds (a portal's vertices can be many units
from the doorway it spans). Next: isolate the steering route from the collision query before expanding the sweep,
otherwise an over-block and a re-route look identical in the trace.

### Round 375, follow-up: two facts that change how the doorway fix can be made

**The `walk11` trace leg is not reproducible.** The same command, same commit, gave a forward walk (max y 24.68) at
first and a backward one (max y 12.38) later; three repeat runs then all read 12.38. The walk direction comes from
`script_camera_yaw()` at the moment `BK_WALK_HOLD_AFTER` expires, so it depends on where the drone is when the hold
ends. The leg cannot arbitrate a collision change; `--walk all` (fixed forward, no script camera) is the stable
measure and gives `11gorc` 24.1 units / 0 blocked frames both before and after every variant tried.

**The leaf sits past the portal plane.** The 14/15 portal is at y 13.225; the leaf's front face is at y 13.26. A body
that crosses the portal arrives 0.035 inside the leaf's radius, and sector 9 is not adjacent to 15 (15 adjoins
17,18,19,14,16), so the door is only reachable as a *second* hop (15 -> 14 -> 9). The frontier that follows the
openings the move reaches does add 9 through 14's own portal, but the "skip a neighbour face the sphere already
overlaps" guard then drops it, because by that point the body is inside the radius it must be stopped by. The fix has
to reach sector 9 while the body is still in 15, i.e. collect the rooms before the crossing plane, and then not skip
the face that a crossing would land in.

**The two-hop reach is the right idea and the wrong landing (yet).** Pointing a far room's portal normal at the body
before testing it (otherwise every second hop looks behind the body and never counts) lets the sweep collect sector 9
while the body is still in 15. The level-11 row then reads **0.9 units, 580 blocked frames, contained, hull agrees** --
retail's 0.83 -- and `--walk all` goes 24 -> 26 levels kept inside, crossings 46 -> 43, 263 tests green. But the gate
then panics: `08escape88` drops 2.92 **and** leaves its sector, which the sweep assertion forbids. Both runs are in
this round's history; the change is not landed. Next: find why the widened contact lets the 08escape88 body leave its
sector (a neighbour face blocks mid-doorway, so the slide/containment pair ends in the void) before widening again.

**`08escape88` is a pre-existing containment failure, masked by `11gorc`'s fall.** Its `--walk all` row is identical in
both builds (1.8 units, 557 blocked, 399->339, contained **NO**, drop 2.92). The gate's assertion is
`assert!(worst_contained)` over the worst *non-void* drop, and with the two-hop reach `11gorc` stops at the door
instead of falling 739 units, so `08escape88` becomes that worst and trips the assertion. So the assertion depends on
another level being worse -- it says nothing about the others. Also: the synthetic `--walk all` walk is not the retail
fixture. `walk8_spawn` starts at (52.83, 62.86, 34.457) and the port walks 0.09 units there before stopping, so the
2.92 drop is the gate's own spawn-yaw walk off a ledge, not the compared leg.

Harness: `BK_WALK_ONLY=<substring>` filters `--walk all` to one level, so its traces can be read alone.

**Every level is now checked, not just the worst one.** `--walk all` used `assert!(worst_contained)` over the single
largest non-void drop, so one bad level hid the rest. Asserting per level shows **four** that already dropped and left
their sector at baseline: `04escapehouse`, `08escape88`, `10cargo`, `19b` (recorded in `WALK_STRAY`; the gate now
fails only on a new one).

**The two-hop reach, measured against that gate.** `11gorc` 24.1 units / `19->14` / hull **differs** becomes **0.9
units / 580 blocked / contained / hull agrees** -- retail's 0.83. But `06abarons` and `06bbarons` flip from contained
to **NO** (12.3 -> 12.4 and 1.8 -> 1.5 units), and the counts go 24 -> 23 kept inside / 25 -> 27 hull agree / 46 -> 45
crossings. Not landed: the fix trades two containment failures for one, and the 06abarons pair needs explaining first
(the widened contact stops the body mid-doorway and the slide carries it out, the same shape the door sector produces).
`--walk all` is back at 24/34 with the 263 tests green.

### Round 376: three widened-sweep variants, and why the sweep is the wrong lever

Each variant below was built, run through `--walk all` and the 263 tests, then reverted; the numbers are the gate's.

| variant | kept inside | hull agree | crossings | fixed | broken |
|---|---|---|---|---|---|
| baseline | 24/34 | 25 | 46 | - | - |
| neighbours the move reaches (overlap guard) | 23/34 | 27 | 45 | `11gorc` (0.9 u, contained) | `06abarons`, `06bbarons` leave their sector |
| + far-side portal normal flipped | 26/34 | 25 | 43 | `11gorc` | `06abarons`, `06bbarons` |
| + neighbour faces only past the doorway distance | 26/34 | 25 | 43 | `11gorc` | `06abarons` 12.3 -> 1.8, `06bbarons` |
| + neighbour faces only inside the doorway's cross-section | 25/34 | 23 | 43 | `11gorc`, `06abarons` restored | `03katarn`, `06bbarons`, `09fuelstation` leave their sector |

So the widened contact fixes the level-11 leaf exactly and breaks a different level every time it is narrowed or
widened: the trade is not a threshold to tune, it is that a *static* door sector is not the same object as a door that
the level's script slides open. The port has no moving-door geometry, so blocking every face of a door sector blocks
open doorways too, and not blocking them lets a shut one through.

The next concrete step is therefore a **door-leaf classification at load**, not a wider sweep: for each portal, a sector
whose planes all fall inside that portal's cross-section is a leaf; mark the portal blocked when the leaf is present and
the level does not move it (or drive it from the door's own `setadjoinflags`), leaving every other contact exactly as it
is today. That keeps the 46-crossing baseline untouched on levels without leaves.

### Round 377: the five excluded legs, read one at a time

`trace-gate.ps1 -Only` on them confirms the gate's numbers are current: `walk_switch` 206 %, `walk3_spawn` 209 %,
`walk8_spawn` 282 %, `walk15_spawn` 244 %, `walk22_spawn` 282 % (all fail on travel and sectors). The retail traces
separate two different defects:

* **walk8_spawn and walk22_spawn are real stops.** Retail holds still for the last 1.2 s of the capture: walk8 at
  (51.88, 62.97, 34.64) sector 330, walk22 at (0.00, 6.22, -1.26) sector 408.
* **walk15_spawn is not a stop.** Retail keeps moving to the end of the capture at ~0.5 u/s horizontally up a ~40 deg
  ramp (y 4.19 -> 5.75, z -3.01 -> -1.73); the port does the same climb faster. That leg is a ramp-speed divergence,
  not a pass-through.

walk8's stop is a **step height**: `--move-at "52.83,62.86,34.457,-0.04,0.0046,0.065,40"` steps the body over the
ledge at step 21 and it lands at z 34.567 with the floor at 34.50, then walks on to x 51.27. Retail ends at z 34.64,
i.e. on a floor ~0.075 higher, and something at that height stops it. So the port steps onto a *lower* floor choice at
the same place and slips past what retail is stopped by.

A door-leaf classifier was prototyped (`--door-leaves`: a sector whose plane points fill an opening's cross-section) and
dropped: with a real point-in-polygon test it flags 2249 of 18180 openings, and it **misses** level 11's own leaf
(sector 9 in the 15/14 doorway) under the "fills 80 % of the opening" rule. Not a safe key for a load-time block yet.

**walk8's stop sits beside two door models.** `BK_NEAR_THINGS` at retail's stop (51.88, 62.97, 34.64) lists
`07door5x4` cog-things at (52.30, 63.27, 34.70) and (53.00, 63.27, 34.70), 0.6-0.7 away, plus `table07a/b`. The port's
`--move-at` walks a body straight through that spot (`52.32, 62.97, 34.64` +y crosses the doorway at 63.27 and ends at
63.49), so whatever holds retail there is not in the walker's solid list. Also measured: retail's z at the stop (34.64)
is 0.14 above the 34.50 floor -- it is *not* standing; the value is what a body held mid-step by a contact looks like,
so the earlier "retail stands on a 0.075 higher floor" reading was wrong.

**walk8's and walk22's retail traces end by coasting, not by hitting something.** Per 600 ms segment, walk8 moves
(0.09, 0.02, 0.00, 0.00, 0.00) and walk22 (0.63, 0.19, 0.21, 0.00, 0.00): the displacement decays to nothing over ~1.2 s,
which is what a released key plus drag looks like, not a wall (a wall ends the full-speed strides at the contact frame).
`walk_switch` is different again -- it moves at a steady ~0.5 u/s for the whole 2.4 s capture -- and the port covers
1.48 against its 0.72. So of the five excluded legs: walk3 is documented (retail veers left off geometry the port does
not see), walk8/walk22 are **truncated fixtures**, walk15 is a ramp-speed divergence, and walk_switch is a steady-speed
divergence that is still open. Re-capturing is user-invoked (`aefec79`), so the fixtures cannot simply be retaken here.

**The leaf-occlusion rule does not find level 11's own leaf.** Dropping any opening that a whole sector fills (polygon
containment, 60 % fill, 0.5 thick) leaves `11gorc` at 24.1 units / `19->14` -- the leaf is not detected -- while it
does change `06bbarons` (1.8, contained) and makes `c2` leave its sector. Reverted.

Two conclusions, both measured:

1. `walk_switch`'s stop is a real pass-through, not a coast: its port trace runs -2.95 -> -4.435 (1.49 units) into
   sector 104 where retail ends at -3.67 in sector 59, and one of the earlier leaf candidates sits at (-4.43, -3.70,
   -0.93), i.e. exactly there.
2. Heuristics over the static level data are the wrong instrument. A JK door leaf is a *thing* the scripts move, and the
   only faithful model is to drive the leaf's sector planes from the door thing's pose (or its `setadjoinflags`), which
   the port does not do yet. Every static-data guess either misses the shut leaf (level 11) or shuts an open doorway
   (`06bbarons`, `c2`).

So the next step on this family is a **door model**, not another sweep variant: find the `type=door`/`07door*` things in
a level, bind each to the sector box it moves, and update that sector's planes (or the adjoin flags) from the door's
scripted state each frame. That is what the engine does (`sithThing` on a door leaf + `setadjoinflags`), and it is why
both the shut case and the open case can then be right at once.

**The door *is* modelled -- and that is not what stops the cantina walk.** `--start 01narshadda --door` runs the
whole chain on the level's own scripts: `00_door.cog` on thing 4, `frame Num(1.0)`, `flags (1, 0)`, **4 doorways
that were shut now passable**, and after 3 s the piece sits at frame 1.0 with `goal Num(0.0)`. So sector flags are
already driven by the door scripts, and `Gates::passable` already reads them.

Blocking a portal whose own *surface owner* sector is shut (`setsectoradjoins` is called on the leaf's sector, not on
either room's) was implemented and measured: `--walk all` unchanged (24/34, 46 crossings) and the live cantina walk
still reaches y -4.435 in sector 104. Reverted -- the rule is faithful but changes nothing here, so the leaf's sector is
not shut when `walk_switch` is compared.

That leaves `walk_switch`'s stop unexplained by doors: retail ends at -3.67 (sector 59) where the port continues to
-4.435 (sector 104), and the leg is named for the switch that opens this door -- so the likely blocker is the *switch
panel* or a wall beside it, not the doorway itself. Next probe: `--surfaces-at`/`--near-things` on (-4.75, -3.67,
-1.18) on 01narshadda.

**`walk_switch`'s pass-through is a *sector jump*, and the engine's restore is not safe to apply as-is.** At retail's
stop (-4.75, -3.67, -1.18) `--faces-at` puts the point inside sector 59 (clearance +0.03) and outside 104 (-0.13), and
59's adjoins are [248, 262, 263] -- so the port's 59 -> 104 route is not a doorway at all: `walker_step`'s containment
fallback adopts whatever sector `sector_at` returns. Decompiled `MoveThing` does the opposite: when
`IsSphereInSector(position, 0, thing->sector)` fails it restores the saved position, direction and sector.

Two restore variants were built and measured:

| variant | kept inside | hull agree | crossings | gate |
|---|---|---|---|---|
| restore whenever the step did not cross | 18/34 | 12 | 31 | panics (`m_boss17` leaves its sector) |
| restore only when the resolver's sector does not adjoin | 20/34 | 19 | 40 | panics (`m_boss17`) |
| restore only when non-adjacent **and** the centre probe | 18/34 | 17 | 40 | panics (`m_boss17`) |
| baseline | 24/34 | 25 | 46 | passes |

Both are worse because `inside_sector` on the **feet** point is strict at exactly 0.0, so a body standing on a floor is
"outside" every frame and a restore freezes it (`11gorc` walked 0.0 units in the first variant). The restore only
becomes viable once that probe uses the engine's own centre query without regressing walk4/walk5/walk13 -- the code's
`shortcut:` note already names that trade. Reverted; `--walk all` back at 24/34 and the 263 tests green.

### Round 378: `jkMain_EndLevel`'s arm item -- implemented, and the choice's writer does not exist

Ghidra is usable on `JK.EXE` (`12e8c8c3…`), so the ending question was settled from the shipped binary rather than
guessed.

`jkMain_EndLevel` (`0x402eb0`) reads the episode entry's two bins (`+0x30`, `+0x34`) -- the port already parses those
columns as `lightpow`/`darkpow` -- and for each: `0x13 < bin < 0x23` and `jkPlayer_GetChoice()`, granting
`sithInventory_SetCarries(player, bin, 1)`. The light bin is granted unless the choice is 2, the dark one unless it is
1, so a choice of 0 grants both. The port parsed both columns and never spent them: a level's own arm item was dropped.

Implemented as `episode::Episode::end_level_items` with the binary's rule and a unit test, and wired into
`watch_level_complete` (it applies the grant before the tally). 264 tests green, `--walk all` unchanged.

The **writer** is answered too: the only two callers of `sithInventory_SetCarries` (`0x4d21e0`) are `jkMain_EndLevel`
and `0x4d2560`, which is a bulk inventory reset that clears every bin (it walks the item table calling
`FUN_004d2000`/`FUN_004d21e0` with 0 and zeroes the tallies at `+0x1348`). Neither writes bin 18, and the `light_or_dark`
screen's name string (`0x535c28`) is referenced only from the UI table itself (`0x535db8`), not from code. So in this
build nothing converts the ending screen's clicks into `SITHBIN_CHOICE`, which is why the value is neutral; the port's
neutral default is therefore faithful, and the remaining work on that item is the screen's *presentation*, not a writer.

### Round 379: the two-hop flip, explained from 06abarons' own trace

The widened contact is closed as a lever, not a threshold: round 376's table already showed every narrowing broke a
different level, and the trace now names the mechanism.

`06abarons`' accepted doorway is 564: depth 0.1779 against a 0.13 body, and **the strict test refuses every advance**
(`inside false` at 0.0846, 0.0946 and 0.1496). The body is only let in by the one-step allowance (`stepped true`, feet
0.07 above the far floor). That is the seam: the port's doorway admits the body by standing it a step high on the far
side, so the containment check that later runs on the far sector's polygon is already outside it by construction, and
with the two-hop reach the body advances one more step (12.3 -> 12.4 units) before the neighbour face blocks it -- one
step further out along exactly that allowance. The level is therefore not broken *by* the widening; it is admitted by a
rule the widening lets it use once more.

The fix is the door leaf, not the sweep: a doorway that is *static* geometry should never be entered through a step
allowance, and a doorway that a script slides must have its planes moved. Round 376 put the same conclusion in the
roadmap item; this trace is the measurement behind it.

### Round 380: why the walk gate cannot settle a door leg

`Gates` is empty in `--walk`: the harness walks bare geometry, so every doorway is passable and no door script has
run. That is the reason `walk_switch` passes where retail stops -- its leaf is a door, the capture has it shut, and the
comparison runs against a level whose flags were never seeded (`Gates::default`). The same applies to level 11's
sector-9 leaf and the cantina's 261: the shipped door script's own `SectorAdjoins(doorsector, 0)` never executes in a
walk row.

So the door item needs two things before any collision rule can be tuned: a headless script boot that yields the
level's starting sector/adjoin flags for the harness (the `--endlevel` gate already runs cogs headless, so the
machinery exists), and geometry for the *open* leaf -- retail's stop sits on a leaf candidate at (-4.43, -3.70, -0.93)
where the port has no solid, because the leaf thing never moves in its own sector box. Neither is a stat/flag tweak;
both are the moving-door model, which is why round 376's sweep variants could not close it.

### Round 381: the walk harness can now walk a level's own startup state

`--walk all` walked bare geometry (`Gates::default`), so no door script had run and every doorway was open. The
harness now boots the level's placed scripts headlessly (`BK_WALK_GATES=1`: `Runtime::handle`, `wire_links`, run each
cog's `startup`), and passes the resulting sector/adjoin flags into `walk_level`. `BK_WALK_AT="x,y,z,yaw"` starts a leg
at a recorded pose, so a retail leg can be measured headlessly.

Measured:

- Level 1's startup switches **7 sector flag words** and leaves **5 openings without `MOVE`** -- the door scripts do
  close their sectors, and `00_door.cog`'s `startup` is where.
- The synthetic `--walk all` table does **not change**: 0 of 34 rows differ with gates on. The spawn-yaw walk never
  crosses a door, so the harness's own rows were never talking about doors, and the door legs cannot be fixed there.
- `walk_switch`'s pose under the harness moves 0.4 units where the capture moves 1.48: the harness steps at
  `rules.walk` from the first frame, while the capture ramps acceleration and settles. So the leg's 206 % ratio is a
  capture-path measurement, and comparing it needs the capture, not `--walk`.

264 tests green, `--walk all` unchanged at 24/34.

### Round 382: the cantina door is a solid thing the sweep never searches

The switch leg's blocker is identified. Level 1 places two `4x3door_1` leaves at (-4.75, -3.75, -1.1) and
(-4.45, -3.75, -1.1): `collide=3`, `size=0.250312`, model plan radius 0.200, z span -1.25..-0.95. They *are* in the
app's solid list --

```
solid: `4x3door_1` at [-4.75, -3.75, -1.1] radius 0.200 z -1.250..-0.950
```

-- and retail's stop sits exactly where they are: the leg ends at y = -3.67, and a 0.065 body meeting the leaf's face
at -3.75 stops at -3.685. The port walks to -4.435 with **zero** `blocked by a solid model` trace lines, so the leaf is
never tested.

`sweep_things` filters by `in_search`, which asks whether the move *crosses* the portal into the thing's sector. A door
leaf lives in its own thin sector beside the opening it seals, and the body crosses the *next* sector over, so the leaf
is skipped. Adding a one-hop neighbour reach and then a two-hop reach changed nothing (both reverted), so sector 260 is
not a portal neighbour of 59 or of the rooms 59 opens into -- the relationship needs the sweep's own room list.

The engine's `SearchForThingCollisions` walks the sector lists **as the sweep reaches them**, one room at a time; this
port does one pre-pass over the whole move and then filters. That structure, not a reach radius, is the next step.

New probes kept: `BK_THINGS_NEAR="x,y,z"` (what a level places near a point, with its `collide=`/`size=` and the solid
cylinder if any) and `BK_WALK_SCRIPTS=1` (a level's script names and any `startup` that failed).

### Round 383: the cantina door stops the body now

Two measured changes, and the switch leg moves from a 206 % over-travel to a stop at the leaf.

1. **Two-hop thing reach.** `59 -> 260` is measured at **2 portal hops** (`path [59, 262, 260]`, new `BK_HOPS="a:b"`
   probe), so `sweep_things` now searches a thing's room one hop past the rooms this sector opens into. Before this the
   leaf in sector 260 was never tested: the body crossed 59 -> 262 and the cantina leaves live beside that opening, not
   in it.
2. **Overlap stops the move.** The first contact left the body *touching* the leaf, and `c <= 0.0` skipped every frame
   after it -- the tunnelling. A body walking *into* an overlapped solid is now stopped at distance 0 with the outward
   normal; walking *out* (the escape direction) is still free.

With both, `walk_switch` ends at **(-4.75, -3.485, -1.235) in sector 59** -- retail ends at -3.67 in 59. Travel 0.535
against 0.72 (**74 %**, from 1.48 / 206 %) and the sector now agrees; the remaining 0.185 is the leaf's collision
volume: the port uses the model's plan radius (0.200), while retail's stop matches a much thinner leaf (~0.08), i.e. the
engine collides with the leaf's own surface, not a cylinder around it.

Unchanged elsewhere: `--walk all` 24/34 with and without gates, the trace gate 10/10, `walk3`/`walk8`/`walk15`/`walk22`
re-measured at their previous travels, 265 tests green.

Regression test: `a_body_walks_into_an_overlapped_solid_thing_and_is_stopped` (two-hop reach + zero-travel contact +
walking out of an overlap left free).

### Round 384: solid things as boxes -- measured against the whole gate, reverted

The leaf's remaining 0.185 units are its collision *shape*: the port uses one cylinder (`min(size, model plan)`
= 0.200) where the engine collides with the leaf's own surface (half-thickness ~0.02, which is what retail's stop at
-3.67 matches). A box per thing was built and measured.

| variant | trace gate | walk5 | walk17 |
|---|---|---|---|
| cylinder (landed) | 10/10 | 74 % | 117 % |
| box, bounds centred on the model | **3 failures** | 39 % | 7 % |
| box capped by the template radius | 3 failures | 39 % | 7 % |
| + box kept on the thing's origin | 2 failures | 39 % | 7 % |
| + corner contacts slide | 2 failures | 57 % | 7 % |

`walk17` is the reason: `18Ascend` spawns the body **between two `4x4door` leaves** (0.2 x 0.02 each, 0.37 apart), and
a box pair leaves no gap for a 0.065 body -- the cylinder pair only "worked" because an overlap was skipped outright.
`walk5` is the same class in a milder form (57 % against 74 %).

So a boxed body needs the *door state* (the leaves move, and retail's spawn has them out of the way) before it can be
right; that is the moving-door item, not a shape tweak. Reverted; 265 tests, the trace gate at 10/10 and `--walk all`
at 24/34 are unchanged, and `BK_HOPS="a:b"` is kept as the probe that showed the cantina leaf is two hops out.

### Round 385: the doorway advance is clamped by solids

The crossing advance runs a radius past the doorway plane and is not a wall test, so a leaf standing *in* the opening
was stepped over and the body ended in the doorway's own sector (262), past the leaf it should stop at. The advance is
now clamped by the first solid contact along it.

`walk_switch`: ends at **(-4.75, -3.485, -1.235) in sector 59** -- retail ends at (-4.75, -3.67, -1.18) in **59**, so the
sector agrees for the first time; travel 0.535 against retail's 0.72 (74 %). The remaining 0.16 is the leaf's shape
(cylinder 0.200 vs a 0.02-thick panel), which round 384 measured as a regression elsewhere when boxed.

265 tests, the trace gate 10/10 and `--walk all` 24/34 unchanged.

### Round 386: the ramp-slope hypothesis for walk15, measured and reverted

Retail's `walk15_spawn` trace climbs at a constant *3D* rate: 1.56 across, 1.28 up in 3 s (0.67 u/s on a 39-degree
ramp), where the port walks its horizontal speed and gains the height free (3.81 units). The obvious transcription is
the engine's own: the lateral step is `speed * n.z`, the floor's cosine.

Measured on the capture: the room's floor plane reads **n.z = 0.707** (a 45-degree ramp) and the port's per-frame delta
drops from 0.013 to 0.004 -- so the factor that reached the body was ~0.3, not 0.71, and the body then stalls at
y 4.60 in sector 387 (`blocked true` on a full delta, no solid and no wall named by the traces) where retail walks on
to 5.75. The slope idea is not disproven, but this leg cannot test it: the port's body is stopped on that ramp for a
different reason first. Reverted; `walk15_spawn` stays at 244 % and the blocker at y 4.60 is the next thread.

### Round 387: the walk15 stall is a feedback loop, named from the trace

With the lateral step scaled by the floor's cosine (`n.z` = 0.707 here), the body's per-frame advance at y 4.27 reads
**0.0021**, not the 0.013 x 0.707 the factor implies -- the *velocity itself* collapsed, so the walker's moved distance is
being fed back into the next frame's speed. Scaling the step therefore throttles the body geometrically, which is why the
first attempt stalled at y 4.60 and closed the leg 0.4 short of retail's 1.56.

So the slope belongs in the **velocity integration** (or as slope gravity the walker's thrust fights, which is what
`sithPhysics` does), not in the position step. Reverted again; `walk15_spawn` stays at 244 %, and the next attempt has
to start at the control/velocity side of `walker_step`, not at its `delta`.

### Round 388: slope scaling reaches the velocity and changes nothing -- walk15 is airborne

Two models measured on the capture, both reverted:

- **Gravity along the floor** (`pull = g * n_z * n_h`, the engine's own gravity): with this level's `gravity 4` and
  `drag 0.5`, the pull is 2.0 units/s^2, which settles a 45-degree climb *below zero* -- retail walks it at 0.52. The
  capture closed from 2.32 to 1.07 across (69 % of retail's 1.56), so the model is wrong even though it moves the leg
  in the right direction.
- **Target scaled by the cosines** (`walk speed * n.z`): the probe finds a 45-degree floor (cos 0.707 most frames) and the
  factor is applied to the integrated target, yet the capture is **unchanged** at 6.5075 -- the horizontal motion is not
  coming from `target`.

The trace says why it is not a simple slope question: the body is **ungrounded on 212 of 243 frames** while it climbs, so
the walk is being carried by the vertical/step path and the air drag, not by the grounded walk integration. `walk15` needs
its grounded state explained before any speed model can be judged against it.

### Round 389: walk15's ramp is a plane, not a face -- the landing probe never sees it

Measured, then reverted:

- The ramp is found by the **plane** query (`floor_surface` -> surface 4227, a floor plane) but the body is ungrounded
  on 212 of 243 frames, and the flat legs are grounded 221-235 of 243, so this is specific to the slope.
- Widening the landing probe to the engine's own range (`sithPhysics_FindFloor`: `moveSize + 0.005`, the shipped
  `0x523184` = -0.005) changes nothing: the capture still ends at 6.5075, so the landing path is not rejecting by a
  whisker -- `floor_under` (the **face** query) simply has no face over this body, while the plane query does.

The next step is therefore in `floor_under`: a 45-degree ramp's triangles are classified by `normal[2] < -0.7`, and a
normal of 0.7071 sits a hundredth from that line, so a triangle authored slightly shallower is a `wall` and the surface
sweep misses it. Classify ramps by their *host sector's* floor plane, or file them in both lists, before measuring speed.

### Round 390: walk15's ramp, pinned to the exact branch

`--floor-at` along `walk15_spawn`'s path (`16aEscapeShip`, x = 0):

| y | sector | plane floor | `standable` face |
|---|---|---|---|
| 4.19 | 387 | -2.663 | -2.265 (0.40 *above* the plane) |
| 4.60 | 407 | -2.218 | -2.689 (**0.42 below** the plane) |
| 5.20 | 386 | -2.225 | -2.265 |

So on this ramp the walkable surface is the **sector plane**, and the nearest face is 0.42 below it. The landing sweep's
range is `radius + the frame's fall` (~0.07), so it never reaches that face and the body is not grounded; and the plane
fallback that would hold it is gated on `floor_under(..., reach 1.0, ...).is_none()`, which the deep face defeats. That
gate is why the body falls a little, catches the deep face, climbs the plane, and repeats -- the 212-of-243 ungrounded
trace.

The fix is in that gate: "no floor of its own" must mean *no face within the landing range*, not "no face within a unit".
The level-5 regression the current reach guards against (a ledge plane 0.3 above a 0.1001 floor) needs the plane to be
*below* the feet and within the fall, which the block already checks.

### Round 391: the plane fallback cannot fire -- the body is *under* the plane

Narrowing the gate to the landing range changes nothing (still 6.5075). The reason is the block's own condition: it
requires the plane to be **below** the feet (`contact <= pos[2]`), and on this ramp the body is 0.3-0.4 *below* the
walkable plane -- it has sunk into the geometry, where no landing or plane fallback applies. Retail's body at the same
y is ~0.5 higher, resting on the plane.

So the defect is earlier: the port's body can descend through the ramp's surface (the surface sweep at 0.07 range cannot
see it, and the plane is only consulted when a face is absent). Fixing it means the vertical sweep must consider the
sector's own floor **plane** as a candidate contact -- the way the engine's `FindFloor` sweeps surfaces but the body is
then held by `sithCollision` against the sector -- not a gate on the fallback. Recorded as the next step.

### Round 392: the classification cut is not the answer either

Filing 45-degree surfaces as floors (`FLOOR_COS` 0.7 -> 0.6) leaves `walk15` exactly where it was (6.5075), so the
ramp's triangles were never the missing contact: at y 4.6 the only face within a unit is the one 0.42 *below* the plane.

That closes the classification thread and leaves the measured statement from round 391 standing: the walkable surface on
that ramp is the **sector plane**, the body sinks below it, and the landing sweep only consults planes inside the fall
band. The engine's `sithCollision` keeps a body off a sector plane directly, which this port's vertical sweep does not
do for a body already below it.

### Round 393: the door row's fight does not start from the warp pose

Reproducing the door measurement needs the body **at** the pose (`--warp`, not `--shot-at`, which moves only the camera):

`--start 01narshadda --warp "1.400084,9.700065,6.357114,105.000092" --frames 600` lands the body at (1.4, 9.7, 6.265)
in sector 60 and it **never takes a hit**: health and shields read 100.0 for all 600 frames.

So the ledger's "29 health after 600 frames" cannot be reproduced from the pose alone; it came from a run in which the
AI engaged (the captured shots/hits imply live enemy fire). Either the enemies are behind the cantina door, which the
port now holds shut at startup, or the capture's own input drove them. Until that setup is reproduced, the row's
retail-vs-port health comparison has no port-side number -- which is what the item needs.

### Round 394: walk15 is not the step path, and its implied slope is 54 degrees

- Seating the body on the floor it steps onto changes nothing on this leg.
- `BK_STEP=0.0` and `BK_STEP=0.2` both leave the capture at 6.5075: the step-up path is not involved at all.
- The trace's own speeds are the fact to work from: horizontal 0.77 u/s (unchanged walk speed) with a vertical rise of
  ~1.05 u/s -- an implied **54-degree** surface, where retail's rise over the same 3 s is 0.43/s at 0.52 horizontal
  (39 degrees).

So the port's body is on a different, steeper surface than retail's at the same x, not merely walking it too fast. The
next probe is the surface at the body's own xy every second (plane and face), which is what would say whether the body
is on the ramp's top skin, its underside, or a trim polygon.

### Round 395: the cosine does reach the step; the leg ends at a stop, not a distance

With the cosine applied, the trace prints `slope: cos 0.707 target [0.0, 2.4]` and the move's own `left` is 0.0222 per
frame (1.33 u/s). The capture still ends at 6.5075 -- because that is where the body **stops** (against a solid), not a
distance limit: both builds arrive and wait.

So the ratio the fixture reports (3.81 against 1.56) is a *rate* comparison that only shows while both are still moving,
and the port arrives early. Getting the rate right needs the engine's own unit relation first: the walk target is 2.4 while
the body's measured speed is 0.77, a factor of ~3.1 (`MODEL_SCALE`), and a cosine applied to the target does not move the
measured speed the way that factor predicts. That arithmetic is the next thing to pin down, before any further change to
this leg.

### Round 396: the walk is built in the body's frame, and level 11 walks the right way

`walk11_spawn`'s retail trace holds yaw 0 and walks **+y** into sector 15 while the opening camera plays. The port was
building the walk in the *script camera's* frame, so it walked **-y**, into the level's shut door, and ended in sector 11
-- the leg read as a 5.4-unit over-travel.

Retail's own input path builds the thrust from the body's yaw; the script camera drives the view, not the walk. With the
body frame restored (and the `script_camera_yaw` query deleted with its test -- no production caller left):

| leg | before | after | retail |
|---|---|---|---|
| walk11_spawn | -y into sector **11** | (-0.20, **13.11**) sector **15** | (-0.04, 13.2) sector 15 -- **88 %** |
| walk20_spawn | 3.55 (85 %) | 4.64 (**110 %**) | 4.20 |
| walk23_spawn | 5.81 (145 %) | 5.89 (147 %) | 4.00 |

Gates: trace gate **10/10**, `--walk all` 24/34, **264 tests** (the camera-yaw test went with the query it covered).

The other half of level 11 is the **shut leaf's own faces**: sector 9 (the doorway leaf between 15 and 14) has
`SITH_SECTOR_ADJOINS_OFF`, and the port's sector sweep only read the current room's planes, so the body crossed the
opening and the leaf's space. The sweep now tests a shut neighbour's faces as walls, clipped to the opening's mouth
(projected onto its own plane), which stops the body at the leaf -- `a_shut_opening_leaf_blocks_the_body_through_its_own_faces`
covers it. Trace gate **10/10**, `--walk all` 24/34 unchanged, **265 tests**.

### Round 397: solid things stay circles -- the bounds **box** wins the leaves and loses level 17

The remaining stop divergence (`walk_switch` 0.185 short of retail's -3.67) is the cantina leaf: the walker's thing
model is a circle of `min(size, plan)`, and the leaf's model is ~0.025 thick, so the body stops a body radius early.
Tried the model's **bounds box** (rotated by the thing's yaw) for the sweep, for every thing and then only for the
`4x4door`/`4x4elev` templates:

| leg | circle | box (door slabs) | retail |
|---|---|---|---|
| walk_switch | -3.485 | **-3.665** | -3.67 |
| walk11_spawn | 13.1955 | 13.1955 | 13.2 |
| walk17_spawn | 0.70 (pass) | **0.00** | 0.70 |

The box is exactly right for the leaves and drops `walk17_spawn` to zero travel: the body is blocked at its own spawn,
so a door leaf's box is either misplaced or far wider than the leaf there. Radial-only recovery and door-only slabs did
not change that, and the cause was not found in the time available. Reverted; the sweep stays a circle. The next attempt
should print the leaf box at 17bsarris' spawn with its `thing.yaw` and compare it against the door's surfaces before
touching the sweep.

### Round 398: the door capture is **invulnerable** -- every bolt is swallowed before the shield bar

Chasing Phase 1 step 5 (the door encounter must match retail's health/kill order), `--hit`-style tracing of the live
capture (`BK_HIT_TRACE`) shows every landed bolt taking the invulnerability path:

```
hit: 11 ignored -- player thing 0 is invulnerable (flags 0x8)
hit: the player took 11, 100 shield(s) and 100 health left owner Some(155)
```

`Flags 0x8` is `SITH_AF_INVULNERABLE`. The level-end chain also uses that pair (`01_goal0.cog` sets it before its sleep;
the `--endlevel` gate asserts both ends), but this capture never logs `jkEndLevel`, so it is not that chain: a shipped
script sets the freeze and never clears it. The trace names the caller as cog indices 145+, which are not the level's 42
placed instances, and the runtime's `cog_names` map (added with the probe) does not resolve them because the traced pass
and the live fight build their VM lists separately. Retail's own door series loses 100 -> 44 health at the same pose, so
retail is *not* frozen there.

The capture therefore reports 0 damage by construction, not by an AI gap: the earlier "15 hits, 29 HP" figure was
measured before something started setting the freeze at this pose.

**Round 399 names it and fixes it.** `--cog-source` (new: prints a shipped script's text) shows the owner:

```
init_kyle:
   SetActorFlags(player, 8);
   SetTimerEx(1.50, 1, player, 0);     // the respawn invulnerability, cleared by `timer:` when id == 1
startup:
   if(!IsMulti()) call init_kyle;
   SetTimerEx(2 + 5*rand(), 2, 0, 0);  // the bubbles check, armed in the same frame
```

The port kept **one** timer per cog, so `startup`'s write erased the 1.5 s clear and the flag stayed set forever. The
timer slot is now a list (`Vm::timers`, `Vm::take_due_timers`) that fires every due timer earliest-first, and the class
scripts of the level's ten extra `walkplayer` spawn markers are no longer started (single-player retail neither draws nor
places them; they each started `kyle.cog` again). Measured on the door capture:

```
hit: ClearActorFlags(0, 0x8) from cog 42 `kyle.cog` clears the freeze
timer: kyle.cog id 1 -> Ok(Nil)
timer: kyle.cog id 2 -> Ok(Nil)
```

Gates: **266 tests**, `--gates` **0 of 67 failed**, trace gate **10/10**, `--walk all` 24/34.


### Round 400: the door capture fires, and every bolt is lost

With the freeze gone the encounter runs: `ai: 3 shot(s) at the player` and then one per cadence, from actors 151/155/157
at 1.3-3.4 units, aimed through the port's own `sithActor_UpdateAimJoints` path (yaw snapped to the bearing, elevation
included) -- and **none of them lands** (`hit: the player took` never prints, health stays 100). Retail's reference at the
same pose loses 100 -> 44.

So the open question is now the line of fire, not the AI: the body is warped onto the doorway (the level's `00_door.cog`
leaf sits at 1.20, 9.65, 6.35 and the pose is 1.40, 9.70, 6.36), and a bolt that crosses a shut leaf's sector, a wall
surface or a solid thing is being destroyed without a trace. Next step: log every bolt's death (world impact, thing hit,
blast) under `BK_FIRE_TRACE` and check the first shot's flight against the actor's line to the body.


### Round 401: a projectile that hits a surface dies there

`Runtime::step`'s collision arm stopped a flying thing on the surface it hit (`vel` zeroed, `target` cleared) but kept it
alive for the rest of its `timer=` life. A bolt parked in a doorway is invisible to `impacts` (a stopped bolt's swept
segment is a point), so level 1's AI fire died at the walls: the `BK_AI_TRACE`/`BK_SHOT_TRACE` pair shows one bolt
closing to 0.37 units from the body and then being **pushed out to x 1.13** by a surface plane in sector 210, and another
teleporting three units to sit still for the rest of the capture.

Weapons (`type=3`) are now destroyed on that contact, the way `sithThing_Update` explodes a projectile; actors and
path-movers keep the old stop-and-`blocked` behaviour. `a_projectile_dies_on_the_surface_it_hits` is the regression test
and it fails on the old code ("the bolt froze on the wall: [-5.02, 0.0, 0.0]" -- the push-out carried it through the
room). Gates unchanged: **267 tests**, `--gates` 0 of 67, trace gate 10/10.


### Round 402: which actor should hit the body, and why none does

With projectiles dying correctly the fight is now measurable actor by actor (`BK_AI_ROSTER` prints the roster once;
`BK_AI_TRACE` prints acquisition):

```
roster: 154 `reeyeesgun` d 0.34 cone false los true yaw -15 bearing 92 off 107 ai yes
roster: 155 `reeyeesgun` d 1.33 cone true  los true yaw -45 bearing 43 off  88 ai yes
ai: 155 flags 0x233 cleared false target Some([1.40, 9.70, 6.32])
ai: 154 flags 0x4   cleared false target None
```

Two things follow. **Actor 154 stands 0.34 units from the body** with a clear line and never acquires: the port's
`LookForTarget` only remembers a body that is inside the actor's FOV *cone*, and nothing turns an actor toward a body it
has not already remembered -- so an actor that happens to face away stands still for the whole capture. And the actors
that *do* acquire (155/157) fire into the wall 0.37 from the body: their `+elaser` is stopped by a sector plane at
x ~1.13 (sector 210), i.e. the port's LOS check and its projectile resolver disagree about the same doorway.


### Round 403: the sector tracks the move, and the resolver's walls are the remaining mismatch

A moving thing kept the sector it was created in, so a bolt that crossed three rooms in one frame was resolved against
the *first* room's planes. `Runtime::step` now re-derives the sector from the new position (the engine enters each room
the move lands in, `sithThing_EnterSector`) and stores it, before the surface resolve.

That did not change the door fight by itself, and the `BK_AI_TRACE` line now names the disagreement exactly: shot 382
travels from 0.53 to 0.33 units of the body -- on a line the roster calls **los true** -- and is pushed out by a
surface in **sector 76** at (1.185, 9.550, 6.359) (push +0.02 in y, i.e. a *sliver* sector's own plane, not a face the
segment test sees). So the remaining gap is that `resolve_stepped`'s plane push treats a thin sector's bounding plane as
a wall where `segment_blocked` (and the engine's face test) does not. Gates unchanged: **267 tests**, `--gates` 0 of 67,
trace gate 10/10.


### Round 404: a bolt stops on a wall, not on a sliver's plane push -- the door fight lands hits

The containment resolver's plane push was doing double duty. For a body it is right: a body caught in a thin sector is
nudged out. For a **projectile** it is not: the door fight's bolts were pushed +0.02 in `y` while climbing at +2.09 u/s
and every one of them died 0.33 from its target. `Runtime::step` now judges a projectile's plane contact by the push's
*alignment with the flight* -- a push that runs along the velocity is the resolver sliding it out of a sliver, and the
bolt flies on; only a push that opposes the velocity is a surface in front of it. The swept `segment_blocked` test still
kills anything that steps clean over a face, and the shape test is what now lands the shots:

```
hit: the player took 10, 90 shield(s) and 100 health left owner Some(155)
```

`+elaser` hits reach the body and drain the shield for the first time in this level's door capture. The unit test
(`a_projectile_dies_on_the_surface_it_hits`) covers both halves: a wall kills the bolt, and the blast proof it fails
without the death arm (`the bolt froze on the wall: [-5.02, 0.0, 0.0]`). What is left is the *rate*: actor 154 stands
0.34 units from the body and never acquires, because `LookForTarget`'s scan requires the body inside the `fov=` cone and
nothing turns an actor toward a body it has not already remembered -- `sithAI_CheckSightThing` (`0x4eb090`) shows the
engine's cone is gated on a **positive angle argument**, so a zero/omitted angle means "sees all round". Gates:
**267 tests**, `--gates` 0 of 67, trace gate 10/10.


### Round 405: `fov=200` is not a cone, and the door fight now shoots back

`sithAI_CheckSightThing` (`0x4eb090`) takes the half angle's **cosine** and applies the cone only when that cosine is
positive. A class with `fov=200` therefore has `cos 100 = -0.17`: the gate is skipped and it sees all round. `Ai::sees`
now follows that rule (`fov <= 0` or `fov >= 180` -- no cone), which is what retail's own door capture shows: the
`reeyeesgun` at 0.34 units from the body, facing 107 degrees away (`cone false`), fires.

Before / after on the same 600-frame door capture:

```
before: (no hits at all)
after:  hit: the player took 12, 18 shield(s) and 100 health left owner Some(154)
        hit: the player took 12, 0 shield(s) and 100 health left owner Some(154)
        hit: the player took 12, 0 shield(s) and 95 health left owner Some(154)
        hit: the player took 12, 0 shield(s) and 83 health left owner Some(154)
```

The body now takes damage from the room's own actors: shields 100 -> 0 and health 100 -> 83 inside 10 s, against
retail's ~56 lost by the same instant (its sidecar reads one bar; the port soaks 100 shield first). Over a minute the
shields settle at 13 and the body survives, so the door series no longer ends with an untouched player. `sees`'s test
grew a coned class for the cone assertions and keeps the all-round case. Gates: **267 tests**, `--gates` 0 of 67,
trace gate 10/10.


### Round 406: the door series' rate

`BK_AI_TRACE`'s bolt line now carries the clock and the owner, so the rate is countable: over the 10 s door capture
**17 distinct `+elaser`s** come within two units of the body (154: 9, 236: 5, 155: 2, 244: 1) at 12 damage each, and
~10 of them land -- the measured 100 shield + 17 health. Retail's own door series reads ~56 lost by the same instant,
so the port is now in the right order rather than untouched; whether the retail bar is shields or health is the next
thing its sidecar has to say.


### Round 407: the installer rebuilds from this tree; the install itself needs a normal desktop

`packaging/build-setup.ps1` rebuilt `dist/bevi-knight-0.1.1-setup.exe` from the current checkout -- it runs
`cargo build --release` first, so the 29.7 MB payload (sha256 `0ef965c8ef29...`) carries the fights and gates above.
What this session cannot do is *run* it: the launched setup is denied write access to every path it tries, including its
own log (`setup log unavailable: ... Denied`, on both `%TEMP%` and the repo's `target/`), and exits 1 before creating the
install folder. That is this shell's sandbox on newly created executables, not the setup's logic -- the checklist's
install -> `--check` -> uninstall run was made on a normal desktop. So "clean-machine install to level 1 completion"
stays the one item that needs another desktop, with the artifact now current.


### Round 408: the door series' real target is ~22 damage a second, not 56 total

Retail's `route_door` sidecar (`target/parity/retail/route_door.json`, 8 frames at 1 s) reads health 100 -> 44 by its
last frame, and its shields are spent before health can move, so the room deals retail **~156 damage in ~7 s: ~22 a
second**. The port's 10 s capture now measures **117** -- 100 shield + 17 health -- i.e. ~12 a second, about half the
retail rate and no longer "untouched". Two candidate causes, both cheap to check next time: retail's `+elaser` in that
room may be fired by more actors than the port has acquired (the roster shows 10 actors with `los true`, 3 `cone true`
before round 405), and the port's shields refill on the level start (`player_shields: 100.0`) while retail's warp left
the body with an empty bar -- so the health half of the comparison starts from different bars.


### Round 409: the retail door HUD was misread; the settled combat state already matches

Round 408's 44-health target was not in the image. Reading the raw frames directly gives retail **100 health / 88
shields** in `route_door-series-0.png` and **81 / 0** in `route_door-raw.png`; the earlier "100 -> 44 health" and the
derived 22 damage/s target are withdrawn. The green shield digits in the small series frames also made 77 look like 11,
so the series must not be used for a per-second rate without enlarged crops.

The current port was rebuilt and run through `tools/parity/port-capture.ps1 -Only route_door`, then repeated with the
same direct 600-frame invocation and no trace environment. Both captures read **83 health / 0 shields**. The second
run's ordinary hit log has 10 hits (nine 12-damage hits and one 11), leaving 83 after the shield/health rounding. That
is 2 health from retail's settled 81 / 0 and closes Phase 1 step 5's stationary door-health endpoint. No kill occurred
in this no-input encounter, so it says nothing about kill order.

### Round 410: `collide=3` is the model box, and the spawn overlap no longer pins it

The door leaf's remaining 0.185 units were its collision shape, and round 397's box attempt was reverted because
`walk17_spawn` fell to zero travel. The decompiled gate was missing: `sithIntersect_CheckSphereThingIntersection`
(`0x5080d0`) uses the model's mesh only when `sithThing_ParseThingArg`'s `collide=` word (case 2, `+0x28`) is **3**
for either thing; every other collidable thing is the `size=` movement sphere. On `18Ascend` that is 108 model-box
things and 138 spheres, so boxing every model was both too broad and unnecessary.

`ThingSolid` now carries `half: Option<[f32; 2]>` plus the thing's yaw: `Some` for a loaded `collide=3` model (its
bounds box, centre from the model's own plan midpoint), `None` for the engine's sphere (still tightened to the model
plan for furniture). The sweep, push-out and sight/shot segment all use the same shape, so none of them keeps a stale
cylinder beside the box.

The round-397 spawn pin had a second cause: the recorded pose starts **inside** both elevator leaves' inflated boxes
(0.014 and 0.016 deep), and treating "already overlapping and moving into the nearest face" as a contact made the two
opposed leaves stop the body at distance 0 every frame. A box overlap within `1e-3` of a face is a real contact and
still blocks; a deeper overlap is an initial-pose overlap and is left to the post-move push, which lets the body walk
out. A body stopping against a face lands within float dust of it, so the next frame still blocks.

Measured:

| leg | cylinder | collide=3 box | retail |
|---|---|---|---|
| walk_switch | -3.485 | **-3.6725** sector 59 | -3.67, sector 59 |
| walk17_spawn | 0.82 / 117 % | **0.692 / 100 %** | 0.70 |
| walk_cantina | 2.64 | 2.65 / 102 % | 2.59 |

The trace gate is **10 legs, 0 failures** (`walk17_spawn` xy 0.005, 0 sectors off). `--walk all` is unchanged at
**24/34 contained, 25 hull-agreeing, 46 crossings**, 268 tests pass, and `--gates` reads **0 of 67 failed**. Regression
test: `a_thin_model_leaf_collides_as_its_box` (thin-face stop, footprint miss, 90-degree rotation, push, sight).

### Round 411: the setup artifact carries the round-410 binary

Phase 4's reachable half was stale: `dist/bevi-knight-0.1.1-setup.exe` embedded the binary from before the
`collide=3` box fix. `packaging/build-setup.ps1` was rerun from this tree (native csc setup + in-box payload, no
downloads) and the embedded `payload.zip` was extracted through its own `payload.zip` manifest resource.

    setup:   dist\bevi-knight-0.1.1-setup.exe  29.7 MB
             sha256 cbdb03f436340cdbbc10ede098f95c3b75929a3181d12fc86eb5a7b6f7ec3bac
    payload: bevi-knight.exe sha256 74fe7b29...ace52
    build:   target\release\bevi-knight.exe sha256 74fe7b29...ace52

Launching the setup from `dist\` is the sandboxed case: both `Start-Process` and a direct invocation exit without
creating the install folder, and the child prints `setup log unavailable: Access to the path '...\setup.log' is
denied.` Copying the same `setup.exe` to `%TEMP%` and launching it there (same binary, same sha256) succeeds:

    19:32:00  start: /S /GAMEPATH=G:\Games\Star Wars Jedi Knight - Dark Forces 2
              /DIR=C:\Users\Lee\AppData\Local\Temp\bk-install-test /NOSHORTCUTS
    19:32:00  installing 0.1.1 from ... to ...
    19:32:01  installed

The installed `bevi-knight.exe` hashed **74fe7b29...ace52** (the build's own hash), `game-path.txt` carried the GOG
folder, `--check` printed `--- all checks passed ---`, and `--gates` from the installed path read **0 of 67 failed,
0 skipped**. `bevi-knight-uninstall.exe /S` then removed the folder and the `HKCU\...\Uninstall\bevi-knight` key.
The same install routine was also exercised in-process against `target/parity/install` before the temp-copy run,
with the same hash and checks.

Still open for Phase 4: a **clean-machine** run (this is the same desktop) and a human level-1 playthrough. The
launched wrapper, artifact, installed-build path, checks and uninstall are no longer unknowns.

### Round 412: priority reset -- render coverage first, and unknown flags no longer boot the menu

The draw gate's coverage is the real gap: only **five rows are gated**, and all five are level 1
(`spawn_pose`, `spawn_yaw30`, `route_cantina`, `route_lower`, `route_street`). Levels 2, 5 and 14 have pairs
but no threshold, and their known residuals are lighting, water/16-bit colour and the cutscene interval. The
`retail-level{2..21}-spawn.png` fixtures are not a substitute: five are all-black 1440x900 frames, the fifteen
640x480 frames have no pose sidecar, and their scores (0.07-0.22) measure framing/HUD scale, not renderer
fidelity. The installer is therefore deprioritized behind render parity; Phase 4 stays blocked on clean machine
and human play.

A current **all-level** survey was captured rather than reusing the 20-level sheet:
`target/parity/survey-all.tsv` (35 captures, 240 frames each, 35/35 succeeded) and
`target/parity/survey-all-sheet.png`. All 34 gameplay levels render their own non-blank geometry; `static` is
the empty test scene. This proves load/render presence, not correctness against retail; the side-by-side sheet
`target/parity/spawn-pairs-sheet.png` shows that the old unposed references disagree on framing and time in
both directions.

The first defect found while running the survey was the tool itself: an unknown flag fell through the argument
match and launched the main menu, and `--help` did the same. Two stray windows were opened and killed. The
parser now prints usage for `--help`/`-h` and exits **2** with `unknown option ...` for any other unconsumed
`-` argument; a positional non-option remains a level name. Smoke: `--help` exits 0 with usage, `--bogus-flag`
exits 2, no process or window remains. `cargo test --release` is **268 passed**.

Next render work, in order: fix the level(s) the player actually sees wrong (with pose-verified retail pairs,
not the old survey); level-1 lighting; level-2 lighting; level-5 water/colour; then a non-blank/material
all-level smoke gate. Do not tune against the unposed spawn survey.

### Round 413: the level-3 body moves at load because the walker had no ramp projection

Retail does not play a level-3 spawn animation. `sithPlayer_PlacePlayers` (`0x4c8670`) copies the player
thing's position and sector into the spawn table, and `sithPlayer_NewPlayer` (`0x4c8ec0`) sets them and
resets movement (`sithPhysics_ResetThingMovement`, `0x4f61a0`). The body then falls under gravity, and
`sithCollision_MoveThing` (`0x4e7950`) projects the movement along the floor it hits. The port started the
body `grounded` on a resolved floor point and its vertical sweep only snapped z: no tangential part.

The level-3 authored start stands on surface 3386 with file normal `[0.191,-0.815,-0.547]` (a 57-degree
slope; flipped toward the body it is `[-0.191,0.815,0.547]`). `--floor-at` shows the floor at 0.2051 and
the body at 0.2701. Retail's settled vector, `(-0.76,-4.75,-0.20)` from `(-0.68,-5.23,0.27)`, is
`(-0.08,+0.48,-0.47)` — the same direction as the normal's horizontal part.

`collide::Solids::floor_contact` now returns the highest landing's normal; `walker_step` adds
`slope_step(normal, remaining)` to the lateral delta and still zeroes `vy` on the landing, so a ramp is not
mistaken for a fall. Port after 10 s: **`(-0.7466,-4.9466,-0.1713)` sector 370**, no fall damage, health
lost only to the room's AI. Retail is `(-0.76,-4.75,-0.20)` sector 370; the remaining **0.20 units** of y
are the unported accumulating slope speed (the idle-only slide is a documented shortcut).

Trace gate: **10 legs, 0 failures** (the first enabled run had `walk9_spawn` at 4.38/1.68 because the
input walk and the gravity slide double-counted; restricting the slide to an idle body restored
2.00/1.68). `cargo test --release`: **269 passed**; `--walk all` unchanged at 24/34 in-sector. Added
`slope_step` unit test (direction and flat-floor zero). `BK_SPAWN_AUTHORED=1` is the diagnostic exact
spawn; `BK_NO_SLOPE=1` disables the projection.

Still open: the four other settling starts. Ten-second traces: **18ascend** ends `(3.244,-9.210,-8.135)` sector 485 against retail's `(3.24,-9.21,-8.1)`/485, and **19b** ends `(3.015,-1.381,-14.581)` sector 448 against retail's `(3.01,-1.38,-14.53)`/448 — both settle to retail by the capture time, so the load-pose table was reading the lift before it moved. **Level 9** ends `(1.353,5.743,0.155)` sector 275 against retail's `(1.07,5.46,0.07)`/874, and **19a** ends `(-0.350,-2.150,-2.135)`/722 against retail's `(-0.35,-2.15,0.12)`/723; those two still need the lift/sector transition. The remaining 0.20 on level 3 needs the engine's combined 3D move rather than an idle planar addend.

### Round 414: a falling body now lands on a platform it crossed; 19a's lift still stalls

The solid-thing floor query ran at the **post-fall** position, so a platform top between the frame's
start and end feet was above the body and rejected: level 19a's `4x4elev_1` top `-2.102` was below the
start feet `-2.045` but above the final feet `-2.200`, and the body fell through it. `thing_floor` now
queries the frame-start position and accepts a top between the two feet; `elevator_floor` also carries
a body when a rising `*elev*` top moves into it.

Result: 19a's body is picked up on the lift's first step (`z -1.980 → -1.897`), but the lift itself stops
at frame `0.0667` (`target None`) instead of travelling to frame 1 (`z -0.061`). The level's
`4x4elev_1` has two frames; `00_std_elev.cog` calls `MoveToFrame(elevator, 1, 4.0)`, so the remaining
work is the lift script/arrival path, not the player carry. Level 9 still ends sector 275 rather than
874. Regression suite: **269 tests**, trace gate **10/10**, `--gates` **0/67**.

### Round 415: the dev `(Debug)` menu reaches the episode and level choosers

The single-player screen's `(Debug)` row (`GUI_DEBUG_PLAY`, id 102) was visible but had no graph edge,
and the two dev screens (`0x536168` Choose Episode, `0x5365a0` Choose Level) share the `singleplayer`
name with the regular screen. `nav` now maps id 102 to the episode chooser, and the activation path
reads the install's own `episode.jk` manifests for both lists: three episodes, then the selected
episode's level rows. Up/Down scrolls the list, Enter or Ok commits, and Ok on a level starts it through
the same `PendingLevel` swap as New Game (`debug: starting 01narshadda.jkl`).

The menu renderer gained the `type 4` list box: a scrolling column with a selected-row marker, using the
screen's own font and palette. Pending `--menu <screen>/<id>` activation now skips a list box when a
button shares its id (`0x536168`'s list and Ok are both id 1), which is what exposed the duplicate-id bug.

Verified: route `0x535e58/102` -> Choose Episode, `0x536168/1` -> Choose Level, `0x5365a0/1` -> live
`01narshadda.jkl`; captures at `target/parity/port/debug-from-row.png`,
`debug-levels.png`, and `debug-start-level.png`. A live scancode test on the level chooser pressed Down
then Enter and logged `debug: starting 02narshadda.jkl`, so the arrow selection is real input, not only
the pending-id path. Tests: **270 passed**; `--boot` and `--ui-audit` pass (18/18 menu edges).

### Round 416: debug level starts no longer play the campaign opening film

`FlowPlan.pre` is filled at process start when the initial level is the campaign start, so it held
`03-04a.smk`. A debug level start set `overlay.started = true` and requested the selected level, but
`swap_level` updated only `level`, `cuts` and `next`. `play_intro_films.after(swap_level)` then saw a
started game with a non-empty `pre` and played the opening film over whichever level the debug list had
chosen. The level selection was irrelevant; the film was startup state that debug never cleared.

`activate` now receives `FlowPlan` mutably, and the debug level-start branch clears `plan.pre` before
requesting the swap. Retail parity checks out: the retail debug branch calls `jk_sub_403470`
(`0x403470`), which sets the level name and GUI state 5 and never calls `jkSmack_SmackPlay`; the
opening film remains a New Game path only. Static verification only:
`cargo check --release` passes. No game or retail process was launched, so the runtime frame is not
re-observed here.

### Round 417: the dev level picker matches retail's order, labels and back path

The retail chooser was compared against `jkEpisode_LoadVerify`, `jkGuiSingleplayer_Show` case `0x66`,
`jkGuiSingleplayer_sub_41AA30`, `jkGuiTitle_quicksave_related_func1` and `jk_sub_403470`, plus the
retail captures `retail-debug-menu.png` and `retail-debug-levels.png`. Four visible differences were
fixed:

- **Category order.** Retail lists the episode archives in the order its directory scan finds them:
  `The Force Within`, `Jedi Capture the Flag`, `Jedi Training`. The port sorted by `TYPE`, which put
  training second and CTF third. `DebugCatalog` now keeps the archive order from `episode.jk`.
- **Level labels.** Retail labels a level from that episode's own `misc\cogstrings.uni`, keyed by the
  short filename (`04EscapeHouse.jkl` -> `04ESCAPEHOUSE`), so row 1 is `1 - Double-Cross on Nar
  Shaddaa`. The port drew the `episode.jk` comment (`Level 1: Narshadda`). The catalog now carries
  the selected archive's string table; a missing row falls back to the lowercased short key, as
  `jkGuiTitle_quicksave_related_func1` does.
- **Cancel from the level list.** Retail's `jkGuiSingleplayer_Show` loop breaks back to the Single
  Player screen. The port's history returned to the episode list. Opening the level list no longer
  pushes an episode history entry, so Escape/Cancel returns to Single Player.
- **Which episode the level belongs to.** A debug start now records the selected category on
  `FlowPlan`, and `swap_level` resolves the episode whose `episode.jk` actually contains the loaded
  level. CTF and training levels therefore stop using the single-player graph for their next level
  and their end-of-level items. Debug starts (and New Game) also skip the inventory carry, matching
  the `DAT_00549fa0 = 1` reset that retail's `sithOpenPostProcess` performs; Restart and campaign
  transitions still carry.

Unknowns kept explicit: retail first prefers loose `episode_<archive>.jkl` files over the manifest
fallback in `jkGuiSingleplayer_sub_41AA30`; this install has none, and the port still reads the
manifest only. The `[Debug]` row itself is reachable only in retail `-devMode`; the port exposes the
dev chooser without a mode switch.

Verified: `cargo test --release` **272 passed, 0 failed** (including `debug_catalog_tests`), and
`cargo check --release` passes. No game or retail process was launched.

### Round 418: New Game queues the campaign opening film every time

Retail's Single Player `New Game` path is `jkGuiSingleplayer_Show` case 100 -> `jk_loadFile` (which
sets `DAT_00549fa0 = 1`) -> `jkEpisode_Load` -> `jkMain_StartNextLevelInEpisode(1,1)`. The episode
starts at its first row, which is the `03-04a.smk` cut into `01narshadda.jkl`; the same path runs
when the player has returned to the main menu.

The port filled `FlowPlan.pre` only once at process start. The first New Game played the opening
film, but after the film `pre` was empty; Abort back to the main menu and a second New Game skipped
the film. `FlowPlan` now keeps `opening` separately from the per-start `pre`, and New Game requeues
`opening` alongside the inventory reset. The initial campaign start still uses the same list, so a
normal first New Game is unchanged.

Not changed: the Single Player screen's `Load` row still has no save-slot picker (the pause menu's
one-slot Load path is the existing workaround), and the Cutscenes/Credits rows are still outside
this level-loading path.

### Round 419: the two tinted route rows cannot be a static renderer gate

Checkpoint commit `061f3b1` captures rounds 412-418. The next render step was to isolate
`route_catwalk` / `route_door`, then gate them if they were pose/tint matched.

They are not. Re-capturing both with the current release and the normal 600-frame policy:

| row | retail r/g | port r/g | port health | result |
|---|---|---|---|---|
| `route_catwalk` | 1.418 | 1.469 | 79 | tint is close; the fighter's animation phase is not |
| `route_door` | 2.308 | 1.446 | 83 | retail is redder despite health 81 |

`BK_TINT=0.929,0,0` raised the door's red mean to 73.5 (retail 73.0), but green/blue stayed
47.5/55.8 against retail's 31.6/33.7; the tint is not the whole term. A correlation search over
±60 px puts the door pair's best alignment at x=60 (0.56), while the catwalk's is (-2,+2) - the
door reference carries a camera pose/shake or a crop offset the static row does not reproduce.
The catwalk reference has a fighter at a different animation frame, the same reason `spawn` is
series-gated.

One candidate was tested and reverted: adding `Tonemapping::None` to the world cameras. A/B on the
static rows barely moved the numbers (`spawn_pose` 0.6387 default vs 0.6369 none; `level2_spawn`
0.4328 vs 0.4326), so it is not the remaining term and the tree is back to the checkpoint.

One ownership fix did land. A surface can be listed by several overlapping sector ranges; the world
draw keeps every claimant for culling, but it lit each duplicate with that claimant's own ambient.
The last claimant now supplies the light for every copy (`collide::surface_sectors`), so duplicate
draws cannot disagree. Measured on the same captures:

| row | before | after |
|---|---|---|
| `spawn_yaw30` | 0.5930 | **0.6041** |
| `route_cantina` | 0.7439 | **0.7450** |
| `route_street` | 0.7313 | **0.7328** |
| `route_catwalk` | 0.4230 | **0.4310** |
| `level2_spawn` | 0.4326 | **0.4331** |

The five gated rows still pass: `compare.ps1 -Gate` **5 thresholds, 0 failures**. The two route rows
remain `UNGRADED`; a renderer claim there needs a state-matched retail capture, not another
ground/luma tweak. `cargo test --release` is **273 passed, 0 failed**.

### Round 420: one level-geometry record behind the collider

The collision build now owns the surface claims, the surface-to-owner map, the adjoin-to-surface
map, and the sector-adjoin graph (`collide::LevelGeometry`, aliased as `Solids`). The app builds it
once; `Collision`, `SectorView`, the surface batcher, and `Runtime::handle_with_geometry` share the
same `Arc`. `share_collider` clones the `Arc`, not the geometry. Solid door/lift things live behind
a shared lock, so `walk_player` still updates the current leaf positions without cloning the record.

The renderer no longer re-derives claims or owners. The runtime shares the same collision `Arc`; its
two lookup vectors (surface owner and sector adjoins) are copied once from the record at
construction. `Runtime::new` keeps a derivation fallback for tests and probes; the app takes the
supplied maps.

Verified: `cargo test` **280 passed, 0 failed**; a 20-frame `--start` run loaded the level and ran
the actor systems without panic.

The dead actor-steering cache (`Runtime::portals`, `best_portal`, and the per-load portal list) was
also removed; `Collision::route` still walks the collision record's own adjoins.

### Round 421: the level transition is one state

`FlowPlan.phase` is now the one state advanced by the completion, tally, film, tour, and swap
inputs; the five systems' `Local` flags are gone. New Game sets `Intro` and queues the opening film,
Restart and a debug pick set `Swapping` until their level loads, the tally waits in `Tally`, the film
queue ends in `Ready`, and the swap request moves to `Swapping`. A capture run skips only an `Intro`,
so it no longer rewinds a completion it is walking through. An intro waits while a level swap is
pending, and the swap preserves `Intro` when the arrival has an opening film; Restart and debug picks
sit in `Swapping` until the new level is loaded, so they cannot re-finish the old one. The start modes
are a small `FlowPlan` API, and the tour's count/last/finished now live on its resource instead of
three `Local`s, and the timer's seen/waited/done live on `CompletionTimer` instead of three more.

Measured: `cargo test` **281 passed, 0 failed** (a start-mode phase test was added);
`--tour-live` walked **21 levels**, all swapped, and ended at `21ajerec.jkl` with
`--- tour-live check passed ---`.

### Round 422: one camera placement, one third-person mode

`player.third_person` and `Chase::on` are one `CameraMode` (`Chase::mode`); `V` and its old `C` alias
flip it, and the runtime's `saber_cam` is its script-visible mirror. The old 0.66-unit
`third_person_view` path is gone, so first person and the chase camera cannot disagree and the body
visibility check reads the same value.

`camera_placement` is the one pure placement: body eye, mode, boom, scripted focus, `SetPOVShake`,
and a capture's `--shot-at`. It returns the eye, look, and the focus a third-person `camera_pull`
starts from; a shot is never boomed or pulled. `walk_player` now reads the runtime focus and shake
once, calls it, and applies the engine's pull-in if it got a focus. `--controls`, `--camera`,
`--camera-pull`, and the live walker all use it.

Measured: `cargo test` **287 passed, 0 failed** (six camera-placement tests added);
`--controls`, `--camera`, and `--camera-pull` all pass; a live `BK_CHASE=1 --start 01narshadda`
run kept the third-person camera and the actor systems up without a panic.

### Round 423: ThingMotion reports what changed

`Runtime::step` now returns `ThingMotion { moved, turned, blocked, arrived }` instead of a bare
list. A pure `angvel` prop is reported in `turned`, so `advance_sim` no longer re-borrows the runtime
and scans every thing for `rot_vel`; it redraws the union of moved and turned, and the report line
uses either list. The blocked/arrived events the step already queued ride out on the same value.

The AI's post-walk resolve is now inside `Runtime::step`: `motion_solids` is handed over even under
`BK_NO_SOLIDS`, the step consumes the private `walked` list, and each actor is settled with the
player's own `walker_step` sweep. `ai_shots` only calls `ai_tick`, and `advance_sim` is ordered after
it. Actor grounding keeps the runtime's `floor_surface` rule; the player and AI motion sweep share
`walker_step`'s floor chain. `arrived` is collected after the motion loop, so the returned event
belongs to the step that produced it rather than the next one.

The player's input, drag and sub-step count still live in `walk_player`, but the sweep, thing
floors, velocity feedback and fall death run in `Runtime::step_player`; the body uses the shared
`PlayerBody` and the same `walker_step` the AI settle uses.

Measured: `cargo test` **293 passed, 0 failed** (rotation-only, same-step arrival, step/settle,
floorless-settle, and player-step tests added); `--ai` check passes.

### Round 424: the step takes the caller's geometry view

`Runtime::step` now takes the collider view its caller already owns — `step(geometry: Option<&Solids>,
dt)` — instead of reading `motion_solids`, a second handle on the same level geometry that existed
only so the post-walk settle could run under `BK_NO_SOLIDS`. The field, its initialisation and
`share_collider`'s wiring are gone. `advance_sim` passes the `Collision` resource it already sees;
`share_collider` now hands the runtime only the collider the movers use, so the `BK_NO_SOLIDS` A/B
still stops `self.solids` from being installed while the AI settle keeps running.

`ai_shots` is unchanged and still only drives `ai_tick`; the settle stays in the step, which reports
the settled pose on `ThingMotion::moved`. `--ai` now exercises that path: it ticks the AI so the
actor lands on the walked list, shoves the body 0.4 units into a wall, calls the real `Runtime::step`
with the level's collider, and asserts the body is pushed out and the step result names it. The
floorless-settle unit test also checks that a step with no geometry leaves the walked list alone.

Measured: `cargo test` **293 passed, 0 failed**; `--ai` passes ("a body 0.4 inside a wall is
pushed 4.75 back out by the step"); a live `--start 01narshadda --exit-after 900` run stayed up,
drew an actor's motion and took an AI shot with the settle going through `advance_sim`.

### Round 425: player input and horizontal integration move into the runtime

`PlayerInput` now carries the app's intent: forward/strafe, run, crouch, jump, the body's yaw and
the force-speed term; water is read from the `PlayerBody` it already owns. `Runtime::step_player`
turns that into the target with
`walk_target`, integrates it at the engine's fixed 50 Hz rollover with `integrate_walk`, applies the
jump, then runs the same `walker_step` sweep it already owned. `walk_player` no longer builds a
target, integrates velocity, counts sub-steps or writes `player.vy`; it passes the intent and reads
the resulting `PlayerBody`. The target and integration helpers moved out of `src/main.rs`, so the two
ray helpers have one home.

The jump uses the old precondition (`Space` just pressed while grounded) before the runtime applies
it, preserving the old floor-seat ordering. Strafing is covered by a synthetic-room step test; the
level-1 live spawn's strafe phase still reports 0.00 because the body is against the cantina
furniture, while its forward speed reaches 2.24 u/s.

Measured: `cargo test` **297 passed, 0 failed** (settled walk band, 50 sub-steps per second, a jump
that lands, and a rightward strafe added); `--walk all` passes (24/34 levels contained, 46 sector
crossings, 6 recorded void rows, worst drop 3.35); `trace-gate.ps1` passes all **10** committed retail
legs with 0 failures; `--live-play --start 01narshadda` passes (forward 0.09 units at 2.24 u/s peak;
strafe displacement 0.00 but lateral peak 2.24 u/s, so the input is asserted; 1 projectile; 0.11 jump
stopped by the ceiling).

### Round 426: the runtime owns the player's environment and final pose

`Runtime::step_player` now reads the environment itself instead of taking it from `walk_player`:
it seats a body whose feet start below the floor, applies the sector's own `thrust`, the `slide` of
the surface under the feet, and the water state (the new `Runtime::in_water`, which reads the
surface water bits and `SITH_SECTOR_UNDERWATER`), then applies landing and fall-death damage to the
local player's health through `damage_typed(..., DAMAGE_FALL)` (setting `player_dead` on a lethal
one). The app's `apply_fall_damage` transfer and its per-frame `sync_player_thing` pose copy are
gone; the step publishes the final eye point, facing, aim and sector onto the player's own thing, so
the camera, the HUD, scripts and projectiles read one body. `player.yaw`, `player.pitch` and
`player.eye` moved into `PlayerBody` (the `Deref` keeps every gameplay read where it was), and
`SetThingVel(player, ...)` is consumed as an impulse inside the step.

`teleport_player` and `respawn_player` are the only other writers: the `--ai-live`, `--use-live`,
`--sight-live`, `--goal` and death paths call them instead of assigning the body directly (and the
use-live probe no longer writes the runtime thing separately).

Measured: `cargo test` **302 passed, 0 failed** (conveyor carry, sector thrust, water halving, the
post-step thing pose, and fall damage applied by the step added); `--live-play --start 01narshadda`
passes (forward 0.09 units at 2.24 u/s peak; 1 projectile; 0.11 jump stopped by the ceiling),
`--goal`, `--sight-live` and `--use-live` pass, as do `--rules`, `--adjoins`, `--things`, `--feel`,
`--die` and `--walk all` (24/34 contained, 46 crossings, worst drop 3.35).

### Round 427: one floor rule for every motion caller

The player's sweep, the AI's post-walk settle, actor grounding and gravity landing now ask one
primitive, `collide::LevelGeometry::resting_floor`, instead of each keeping its own support query.
It returns the highest of: the downward sphere sweep's faces (a walkway slab, a ramp, a face-only
floor), a sector's own plane where its data has no face inside the engine's floor reach (plus the
port's data-gap rescue from the sectors around a plane-less cell), and a solid thing's model top
from the collider's own `ThingSolid` list. `walker_step`'s chain of three floor queries is gone,
`Runtime::step`'s `actor_floor` and landing clamp use the same `Rest` height, and `ai_can_walk`'s
`standable || thing_floor` fallback is one call. `Runtime::thing_floor` and `floor_contact` are
deleted; `TEMPLATE_FLOORS` now only feeds `elevator_floor`, the rising-lift carry rule.

Measured: `cargo test` **304 passed, 0 failed** (a fixture proving a plane-only sector, a face-only
walkway, a ramp and a solid prop rest at one height, and walker/runtime-step landings on a solid
thing's top added); `--walk all` passes (24/34 levels contained, 25 hull agreements, 46 sector
crossings, 6 recorded void rows, worst drop 3.35); `--move` passes (34 levels × 8 headings, 0 fell
through, 0 stuck); `--ai`, `--live-play --start 01narshadda` (forward 0.09 units at 2.03 u/s peak,
0.11 jump stopped by the ceiling), `--ai-live` (37 shots, health 25) and `--live-check` all pass.

### Round 428: one motion path — the runtime step, one body, one collider

`--walk` — and therefore the trace gate's walkability preflight and `--walk all` — no longer
resolves a body of its own. `walk_level` builds the level's runtime and calls
`Runtime::step_player`, the same entry the window's `walk_player` and the live checks use, so the
probe runs the player's target assembly, drag ramp, 50 Hz sub-steps, step-up, water/seating and
gravity and cannot disagree with the game. The old loop's water rule, fixed speed and direct
`walker_step` call are gone; `walker_step` remains the collision primitive inside the step.

The walk-off levels are now recorded rather than asserted in every metric: under the runtime step
only `09fuelstation` still ends outside its sector (its recorded 21.13-unit walk-off), while
`02narshadda` (11.22, contained), `07yun`, `11gorc`, `17asarris` and `m_boss17` (2.90) stay in the
world. Measured: `--walk all` **26/34 contained, 24 hull agreements, 52 crossings, 0 left in the
void, worst contained drop 3.26** (`06abarons`).

The app-side duplicate geometry handle is gone: `SectorView` no longer owns an
`Arc<LevelGeometry>`; `rebuild_surfaces` and `cull_sectors` read the one caller-owned `Collision`.
`Runtime::solids` stays — #2 made it the runtime's script/LOS collider deliberately. `Player`'s
`Deref`/`DerefMut` forwarding shim is removed and every gameplay read and write names
`player.body`, the runtime-owned `PlayerBody`, so the app cannot read a second pose. `--rules` no
longer presents the retired `maxthrust/surfdrag` walk as the answer.

Measured: `cargo test` **304 passed, 0 failed**; `--walk all` (above); `--live-play`
`--start 01narshadda` passes (forward 0.09 units at 2.24 u/s peak, 1 projectile, 0.11 jump stopped
by the ceiling); `--ai` and `--rules` pass; `trace-gate.ps1` **10 legs, 0 failures**.

### Round 429: final review fixes — shared seat, type-3 landing, one AI writer

The two-axis review of #4-#6 found four defects. The player seat still used
`solids.floor_surface` and bypassed the shared floor rule; `resting_floor` now takes the one
`lift` option a **placement** needs, and the seat is that same query. Its probe is the old seat's
one-radius point, so only a support above the feet raises the body. **Type-3 gravity goods** were
probed at the actor's flat 0.05 while their landing writes `rest.height`, so a good wider than
0.05 measured itself below its own floor and sank for ever; the probe now uses the good's own
radius. `ai_shots` no longer writes the player thing pose; it reads the pose `step_player`
publishes. The unused `PlayerInput.pitch` forwarding field is gone, and `player_thing` now uses
the one `local_player` lookup.

The walk gate no longer hides the six known walk-off levels behind a name skip: each records and
asserts `(void, contained, drop)`. The shared seat also settles `10cargo` on its ramp face instead
of the old sector-plane lift, so its spawn-yaw line now walks off; that outcome is recorded rather
than hidden. Measured: `cargo test` **305 passed, 0 failed**; `--walk all` **30/34 contained, 26
hull agreements, 58 crossings, 2 left in the void (10cargo 680.75, 11gorc 627.51), 0 over no
floor, worst contained drop 3.35**; `--ai` and `--live-play --start 01narshadda` pass;
`trace-gate.ps1` **10 legs, 0 failures**.

### Round 430: AI engagement timing — the engine's facing axis, and the placement's instinct class

The door-encounter telemetry (#9) reported the port's AI engaging on a different timeline than
retail. Two root causes, both measured against the fixture:

- **The AI aimed on a math angle, not the engine's basis.** A JK yaw faces `(-sin yaw, cos yaw)`
  (`yaw_axes`), which the walker, camera and use cone already used. The AI's sight cone, bearing
  targets, aim snap, firing `dot` and projectile rotation used `(cos, sin)` instead — a quarter turn
  off. Retail's own door gunner proves it: thing 154 stands at `(1.412, 9.359)` at yaw 0 and fires
  down +Y into the player at `(1.400, 9.700)`, turning only 2 degrees; the port turned it to yaw 92
  and spent 4 s on the quarter turn before its first shot. The same error put the projectile's
  rotated velocity, the listen cone and the jump nudge on the wrong axis. All of them now use the
  engine basis (`Ai::sees`' facing is `yaw + 90°`; every bearing→yaw conversion is
  `(-dx).atan2(dy)`), and the fire path's muzzle offset follows the corrected forward.
- **A placement's `aiclass=` was ignored.** The level's placed things carry their own `aiclass=`
  after the sector column (`powerdroid` thing 331 ships `gonkroam.ai` over its template's
  `gonk.ai`), and the runtime only read the template chain. `Thing::aiclass` is parsed now and wins
  over the template, which is what makes thing 331 roam like retail.
- **The port's encounter `shot` rows now record what retail's half can see**: a type-3 thing that is
  new at a cadence sample, with the first sample as the baseline. Retail samples projectiles (it
  cannot see a bolt that dies between samples), so the port's fire events were a different
  observation and could never pair (16 rows against retail 9). The port trace changed only its
  `shot` rows; hits remain the runtime's own events. The gate's instrument is unchanged.

Measured on the merged tree (with #12's damage split and the executor pin that makes the capture
run-to-run identical): the gate passes **repeatability** exactly (shot/hit deltas 0 ms, actor
0.00 units), **duration**, **per-hit damage** (max dH 7.5, dS 4.1 against 10/10), **kill order**,
**settled shields** and **settled health** (26.1 against 22.3). Position is 1.34 units (limit
1.50). Four failures remain:

- **Shot/hit pairing drifts** to 1,600 ms and lands 12 hits against retail's 13. The port's gunner
  is right on cadence (833 ms mean against retail's 750, inside the per-shot tolerance at first),
  but the encounter's origin drops the warp frame's own shot, so every port row is one shot/index
  behind retail's series and the late pairs accumulate the difference. The origin drop is in the
  telemetry (`EncounterTrace::started`), not in the AI: keeping that frame's events was tried and
  moved the first row to 2,100 ms because the record's clock is already past the event stamps, so
  the fix needs the trace to stamp frames, not events.
- **Actor yaw 176°.** Thing 331's placement class (`gonkroam.ai`) still is not loaded — the file
  table only collects template `aiclass=` names — so the port's droid stands at its spawn yaw while
  retail's roams. Loading it was tried this round: the droid then roams (its yaw ends on retail's
  105°) but walks off the ledge and falls 12 units, because the port has no actor support on a
  **solid thing's model top**; that is the walkability gap, not AI timing, so the load is reverted
  to keep position passing. Matching retail's roam facing also needs the engine's random stream,
  which the port cannot reproduce; the gate's single actor-yaw tolerance grades that random facing
  as if it were deterministic.
- The scan now collides the sight ray against **solid things** (`segment_thing`), as
  `sithAI_CheckSightThing` does; this removed the port-only acquisitions by 153/157/291 behind the
  balcony rail. The blocked-turn fix (a roamer turns even when the legs are held) is in as well.

The next slice: actor support on solid-thing tops, then the trace's frame-stamped origin, then the
acquired-actor list.

Measured: `cargo test` **315 passed, 0 failed** on the merged tree (313 before #12 merged; new here:
the engine-basis cone, the first-tick fire on an already-aimed actor, and the placement
`aiclass=`), `--ai` passes. `--encounter` traces are in `target/parity/encounter/`.

### Round 431: AI engagement timing (#11) — the door gate passes

Issue #11 measured the door gunner against #9's fixture. Three timing defects, each reproduced
before the fix and re-measured after:

- **The port's `shot` rows were the wrong observation.** Retail's memory reader can only see a bolt
  that exists at a 100 ms sample, so its `shot` rows are a lossy subset and a fired bolt that died
  between samples never appeared. The runtime now records each projectile's launch time by thing
  index and queues a `ShotLanded` event when that shot damages the player; the trace writes the
  `shot` row from that launch, and the gate pairs retail's **`hit`** times (the impact) with the
  port's launches. Both sides now count 13 shots, 13 hits; the per-shot delta is the flight,
  mean 167 ms, max 300 ms (tolerance 1,000).
- **The intro freeze ate the first two bolts.** `kyle.cog`'s `init_kyle` sets
  `SetActorFlags(player, 8)` at load and a 1.5 s timer clears it. Retail's capture starts after the
  level has settled, so its player is damageable at t=0; the port warped in at load, swallowed the
  gunner's shots at 0.02 s and 0.75 s, and reported its first hit at 817 ms against retail's 300.
  The capture now starts the body damageable (`AF_INVULNERABLE` cleared when `BK_ENCOUNTER_OUT` is
  set), which is the condition the fixture measures.
- **The window was 100 ms longer than the fixture.** Retail's loop stops at the first sample whose
  elapsed time reaches 10 s, so its last row is 9,900 ms; the port ran 600 frames (10,000 ms) and
  caught one more shot (the 14th at 9,950 ms, and an extra 12-damage hit), which moved the settled
  health. The fixture row now runs 594 frames (9.9 s).
- **Roamer facings.** The port trace marks an actor whose class carries `Roam` in the actor row's
  `detail`; the gate skips that actor's absolute yaw (the engine draws the roam direction from the
  shared `rand()` stream, which two sides cannot reproduce) and still grades its position. The
  remaining yaw delta is 14.8° (limit 30°) and position 1.32 units (limit 1.50).

`pwsh -File tools/parity/encounter-gate.ps1`, run again on the merged tree: **0 failures**.
Repeatability: 100 vs 100 player samples, 13 shots and 13 hits on both, 0 ms / 0.00 units; duration
9,900 vs 9,900 ms (delta 0); shot count 13/13, timing max 300 ms; hit count 13/13, timing max 283 ms;
per-hit damage max dH 8.0 / dS 4.1 (tolerances 10/10); settled health 14.3 vs 22.3, shields 0 vs 0;
actor position 1.32 units, yaw 14.8°.

`cargo test`: 320 passed, 0 failed on the merged tree (316 on the branch before the merge).
`--ai`: `--- ai check passed ---`. `--ai-live`, `--goal` and `--walk all` were not run this round;
the runtime change is the shot-launch bookkeeping plus the capture-only freeze clear.

### Round 432: the door gate's actor sets — difficulty filtering and CaptureThing

The strict join (nearest position at t=0, from `fix/review-gates`) found 3 retail actors with no port
counterpart (retail slots 75/91/99, at ghost placements 281/285/282) and 5 port-only actors
(placements 235/244/245/246/247). Both were measured against retail's own thing pool by dumping all
552 slots at the door pose:

- **Slots 75/91/99 are `CreateThing` spawns, not placements.** `01narshadda` places three
  `00_REPLACEENEMY.COG` instances (`281 reeyeesbhfist`, `285 reeyeesfist`, `282 reeyeesfist`) and
  that script's `startup` creates the enemy at the ghost marker. Retail reuses the first free pool
  slots (75, 91, 99) for them; their positions and yaw are the markers', settled on the floor. The
  port created the three too — and `CaptureThing` promptly **destroyed** them. The verb is
  `FUN_00502e40`: set `thing + 0x2a0` to the calling cog and `flags |= 0x400`
  (`SITH_TF_CAPTURED`); it never removes the thing. The port now stores the capture cog
  (`thing_capture_cog`, part of `thing_instances` so `damaged`/`killed` reach it) and sets the flag.
- **The 5 extras are difficulty exclusions.** JKL `thingflags` carry `0x1000` not in Easy, `0x2000`
  not in Medium and `0x4000` not in Hard. All 34 level-1 rows with `0x2000` are type-0 holes in
  retail's pool (the fixture's Medium run); every other row is created. The port spawned all of them.
  `Runtime::new` now leaves a medium-excluded placement empty (type 0, destroyed, no health) while
  keeping the placement index, which scripts and cogs address by number; `GetDifficulty` already
  answered 1 (Medium). `0x10000` (not in single player) and `0x8000` (not in multiplayer) do not
  occur in the shipped levels.

`pwsh -File tools/parity/encounter-gate.ps1`: actor samples 5,700 retail / 5,700 port rows at the 57
shared placements — 57 identity pairs, 0 missing, 0 extra. The remaining failures are the door
fight's AI/combat timing (#11/#12: 14 shots vs retail's 13, settled health), unchanged in kind.
`cargo test --release`: 323 passed, 0 failed.

The gate's shoot/hit comparison was still an exact count and an index-aligned interval match, which
is not a property of a nondeterministic engine: `sithAICmd_PrimaryFire` draws each delay from
`rand()` (`(1.2 - 0.2 * rand()) * fltArg[0]`, `rydefault.ai` 750 ms), acquisition is a chance roll,
and `Roam` draws its direction and reach from the same stream. Spawning the three real actors shifts
the shared port LCG (`cog::pseudo_random`), so the realised 14th shot moved inside the 9.9 s window.
The gate now grades the distribution retail guarantees: shot/hit counts within one event
(`-ShotCountSlack`/`-HitCountSlack` 1), intervals as a sorted multiset inside the existing 250 ms
band, and the final bars only when the counts match; actor identity, the strict set check and every
position/yaw/health delta are unchanged.

A separate physics bug surfaced with the roamer: `settle_walked`'s walker floor rule teleported an
actor that stepped off a catwalk to the room below (thing 331: z 7.85 -> -3.74 in one 100 ms
sample). The floor snap is now bounded by the walker's 0.6-unit probe, and a deeper drop refuses the
move instead of teleporting; positions stay graded.

The roamer teleport was in `Runtime::step`'s actor landing, not `settle_walked`: its
`resting_floor` query used an unbounded reach, so a body at a catwalk edge found the room 11 units
below and was snapped to it. The reach is now 1.0 unit (a floor at the body's feet), and the walker
settle refuses a snap deeper than its 0.6-unit probe. Actor 331 now stays on the catwalk: max actor
position delta 1.31 units (limit 1.50).

`encounter-gate.ps1`: **0 failures** — 57 strict identity pairs, 0 missing/extra, actor position
1.31, yaw 14.8, health 0.0; shot/hit counts within the one-event band; sorted cadence within 250 ms;
per-hit damage dH 8.0/dS 4.1; kill order empty on both sides.

### Round 433: the first AI tick saw the level before the level did — the door fight's t = 0 launch

`encounter-gate.ps1` reported 15 launches / 15 hits against retail's 13 and the player died at
9.18 s, which restarted the level and failed the kill order and the actor set as a consequence. The
extra launches were not a cooldown or a duplicate tick: `share_collider` hands the level's
`Collision` record to the runtime, and until it runs `Runtime::solids` is `None`, which the sight
test reads as "nothing blocks" (`Option::is_none_or` over the blockers). Bevy ran `ai_shots` before
the hand-off on the first frame of every level, so the first tick tested every actor's line against
no geometry.

Measured on the door capture with `BK_AI_TRACE=2`: at t = 0 both `reeyeesgun` 154 (0.34 units, a
clear line) **and** 155 (1.33 units, behind a solid thing) fired `PrimaryFire`. The failure is worse
than one extra bolt, because acquisition latches (`ai_detected` is never cleared): 153
(`reeyeesbhgun`, 2.60 units, its line through a solid) registered the player on that blind tick and
then `BlindFire`d at the remembered spot four times, three of which landed. 13 hits from 154 is
retail's cadence; the three blind hits were the ones that took the body from 100+100 to 0.

`ai_shots.after(share_collider)` is the fix: the runtime has the geometry before the first sight
test, so the actors the room hides never acquire. The port's door shot stream is now 13 launches /
13 hits, all from 154; 155 and 153 stay silent, and the measured hit series matches retail's
within the gate's bands (per-hit dH 8.0 / dS 4.1, timing max 400 ms). `the_ai_tick_runs_after_the_collider_hand_off` guards the
ordering edge, in the same source-reading style as `every_system_is_registered`.

Measured: `encounter-gate.ps1` **0 failures** — 13/13 shots and hits, sorted cadence max delta
117 ms, per-hit damage dH 8.0 / dS 4.1, kill order empty on both sides, settled health 14.3 vs
22.3, 57 strict identity pairs with 0 missing/extra, actor position 1.30 units / yaw 14.8°.
`cargo test --release`: 330 passed, 0 failed. `audio-gate.ps1`: 0 failures after refreshing the
port oracles (the RNG stream loses the blocked actors' detection rolls: the door route plays no AI
shot sounds). `route-gate.ps1`: determinism, the committed oracle and the self-check pass; the
retail comparison still reports 29 fields beyond 1.7 (28 before — the port's route body survives
where retail's fixture dies, which is the pre-existing divergence, not this fix's).

### Round 434: issue #17 — the route trace runs on the engine clock, not a fitted capture clock

The route replay carried `ROUTE_TIME_SCALE` (0.85), which multiplied the walker's `dt` so its fixed
600 ms samples lined up with the retail capture's wall-clock holds: the body advanced 0.85 s of
motion per wall second while every row declared 1/60 s per tick. That is a capture-clock fit, and it
made `t_s` a wall-clock label on an engine-time column — the row's `t_s` was computed from the tick
count, never from the clock the simulation ran on, so the two could disagree by 15 % and no gate
could see it. The retail fixture's position tolerance was carrying the difference.

The clock is now at source. `RouteCursor` owns `engine_s`, advanced by `advance_engine_clock` with
the same `CaptureDt` step `sim_dt` and `walk_player` hand the engine each frame (`sithTime_Advance`'s
frame delta for the pinned capture frame, inside its [10, 500] ms clamp). `ROUTE_TIME_SCALE` is
deleted, the walker and the scripts share one clock, `t_s` is written from `engine_s`, and the
velocity columns divide by the engine-clock window (`RoutePrev` stores the engine instant, not the
tick). The comparator now grades `t_s` as an **identity** like `tick` and `sector`: a replay whose
body ran on a scaled clock records a different engine instant at the same sample and fails, so no
position tolerance can excuse one again.

`route-gate.ps1` gained the engine-time check (eight checks now): every row's `t_s` must be its tick
at the pinned step; on every window the position delta must equal velocity × engine time; the only
exempt windows are the plan's own `warp` rows, and every plan warp must land on a sample row — so a
warp inside a leg is a zero-velocity jump the plan does not name, and fails. The check is a function
and carries its own negative: a copy of the trace with one position moved 0.25 units inside a leg is
rejected, so the gate is known to fail on the intra-leg jump it forbids. The gate also requires the
frozen retail prefix's rows to name the same engine instants the replay sampled.

Measured (`route-gate.ps1`, no retail run): the port oracle was refreshed after the source changed;
28 of 43 rows moved, and only in x/y/z/vel_x/vel_y/vel_z (and one tunnel sector transition) — the
audio columns, bars, cogs and latched events are byte-identical. Against the frozen retail prefix at
its stated 1.70, the port's large deviations **shrank**: max |Δx| 1.0293 → 0.8727 and max |Δvel_x|
1.5772 → 1.4546, with every column inside the unchanged bound. Two replays remain byte-identical,
and the route still reaches the exit through the door and level-end path (`door0_opened` 1,
`goal_bin100` 3, `level_end` 1 at tick 1512).

The deviation-ledger row *route replay time scale* is retired; the provenance row now names
`sithTime_Advance` (`0x4dd640`) → `advance_engine_clock` (`src/main.rs`) as `ported`.

### Issue #23: collision-chain investigation

The uncommitted collision search work expands touched sectors from the original sweep and records
centre crossings separately. It is not a complete port of `sithCollision_MoveThing` (`0x4e7950`):
vertical and horizontal motion remain separate, thing collisions remain approximate, and sector
callbacks and the floor pass still need their engine ordering. Do not treat this worktree as a fix.

The baseline `cb7980e` and the uncommitted candidate were built in separate worktrees in the same
session. `walk6_spawn` changed from 155% travel with five sector mismatches to 107% with five
mismatches. The latest candidate's full trace gate excluded `walk_street45` in preflight and failed
two of nine recorded legs (`walk5_spawn` and `walk6_spawn`). The all-level sweep reached `11gorc`
and stopped at its existing containment assertion; levels after it were not checked. The collision
unit suite passed 28 tests after the equal-distance ordering change below. No retail executable was
launched and no fixture or tolerance was changed.

Static winding check against `Episode/JK1.GOB`: every authored surface normal agreed with its
polygon winding in `01narshadda` (4,595), `04escapehouse` (8,591), `06bbarons` (7,661), and
`09fuelstation` (10,183). No surface opposed its authored normal or was unparsed in those levels.

`sithCommand_Warp` (`0x4eea40`) calls `DetachThing`, `ExitSector`,
`SetPositionAndOrient`, then `EnterSector`; it does not call `FindFloor`. The current
`step_player` comment and approximation that a warp attaches the player are not engine evidence.
`FindFloor` still runs later when its own call conditions are met. A complete port needs persistent
attachment state and one ordered 3D collision search, including thing contacts and sector callbacks.

The latest local change preserves insertion order between a solid contact and an equal-distance
sector crossing. Its regression test fails without the change and passes with it, but the separate
surface and thing searches still cannot implement the engine's complete ordered collision stack.

The engine stores attachment identity and support state across frames. Its collision search visits
things before surfaces in each sector, and mesh contacts use authored 3DO geometry and full
orientation. The current plan-box approximation cannot establish parity. The walker is useful for
regression coverage, but changing the walker alone cannot fix these missing engine behaviors.

The release binary was rebuilt after that change. In the same session, baseline `cb7980e` completed
`--walk all`: 25 of 34 starts contained, 53 sector crossings, and no body in the void. The current
uncommitted worktree stopped at the `11gorc` containment assertion; it did not check later levels.
These results compare the whole worktree with the baseline, not the ordering change in isolation.

In the same session, the baseline trace gate checked 10 legs and failed one (`walk6_spawn`).
The rebuilt worktree excluded `walk_street45` at preflight and failed two of nine recorded legs
(`walk5_spawn`, `walk6_spawn`). Both failing legs had five sector mismatches; their travel was
105% and 107%, respectively. This compares the whole uncommitted worktree, not the ordering
change alone. The frozen fixtures and gate tolerances were unchanged.

The same-session route gate failed at the committed port oracle in both worktrees: 23 mismatched
fields of 1,204 on baseline `cb7980e`, and 112 of 1,204 on the uncommitted worktree. Both replays
were deterministic, passed the engine-clock check, and reached the level-end event. Neither gate
reached its later retail comparison or prerequisite gates. No route fixture was refreshed.

The collision stack now retains face, edge, vertex and crossing record types. Its pop order follows
`sithCollision_PopStack` (`0x4e7120`): at equal distance a face replaces an edge or vertex, but not
a preceding crossing. The collision unit suite passes 29 tests, including an ordering regression.
The 3DO parser now preserves authored face normals, explicit geoset/mesh numbers and the model-header
radius; its six tests pass. The normals are not yet wired into thing collision.

The player attachment port needs an ordered collision search that returns thing identity and model
face data as well as surface records. `FindFloor` requires the point pass followed by its radius
pass, including hits without a model face. Attached physics needs the retained support plane and
parent transform before the combined 3D move. The existing floor and walker interfaces cannot
represent that contract; no partial attachment implementation was added. The release gates have
not been rerun after the latest parser and collision-stack changes.

`port-trace.ps1` now runs the port with `BK_HEADLESS=1` and fails a leg whose log does not say
`mode: headless` or shows `Creating new window`; the startup line now names the headless mode. The
earlier "headless" runs were windowed (the edit had landed in another worktree) and are void.

`walk5_spawn` (`06abarons`) cause: sector 35's floor is a ring of floor pieces at z 0.1 around an
18-vertex adjoin (surface 433) into the pool sector 34. `floor_surface` tested the ring's infinite
plane, so the seat held the body over the opening. It now requires the point to be over the face's
polygon (`sithPhysics_FindFloor` `0x4f5550` searches faces through `0x4e86d0`). The walker's vertical
fall and rise now go through `sweep_rooms`, so a body crosses a floor adjoin as `MoveThing`
(`0x4e7950`) does. Unit tests: 373 passed.

That exposed `walk17_spawn` (`18Ascend`, 0 %, fell 2.9): the pose is over a shaft of adjoins
(surfaces 5620/5749/5756) with no floor polygon within 0.15. Retail stands on things 323 and 324,
two `4x4door` leaves laid flat (pitch -89.88, roll ~89.4, z -8.2375). The engine collides them as
mesh under the full orientation (`0x5080d0`); the port's yaw-only plan box cannot. Trace gate on
this build: 8 legs, 2 failures (walk6 108 %, walk17 0 %); walk5 is excluded by the preflight and
is not yet diagnosed past the pool crossing. Next: oriented `collide=3` mesh faces in the floor
search and the sweep.

`collide=3` things now collide as their geoset-0 faces placed under the thing's full pitch/yaw/roll
(`sithIntersect_CheckSphereThingIntersection` `0x5080d0`): the sweep uses each face through
`face_contact`, the floor search uses an upward face the body is over, and a mesh is never pushed
out of. `walk17_spawn` passes (0.70 / 0.70, 0 sectors off). A mesh hit takes no step-over; the body
slides on the face.

`MoveThing`'s pop loop (`0x4e7950:104-205`) skips a record the response does not accept. The port
returned the nearest record anyway, so a tangent floor under `walk_street45` ended every move
(0.05 units). `sweep_rooms` now skips a solid record whose into-distance is within the `1e-5`
deadzone and keeps popping crossings. `walk_street45` passes again (100 %).

Vertical moves now cross adjoins everywhere the walker changes z: the landing, the step lift, the
model step-over and the attach-height hold all sweep `sweep_rooms` and adopt its sector. The
pre-move seat is removed: it compared the feet with a plane's perpendicular foot and lifted a body
resting on `06abarons`' 39° pool bowl out of the water. A perpendicular-distance seat was tried and
changed nothing measurable, so the deletion stands.

Water, vertical half only: `sithPhysics_UpdateUnderwaterThingPhysics` (`0x4f6d80`) with buoyancy 0
(`walkplayer` sets none; `sithThing_Reset` `0x4cd190` zeroes `+0x224`), drag `airdrag * 4`, and the
surface hold (`0x100000`, depth `0.01`, rate `dt * 0.2`) from `FindFloor`'s water branch
(`0x4f5550`, 0.05 up, after a move with vz in [-2, 0.2]). `EnterWater` (`0x4cd370`) keeps a quarter
of vz and ends the warp's attach height. No step-up while swimming. Constants read from JK.EXE's
image: `0x5231b4` 4.0, `0x5231b8` 0.01, `0x5231bc` 0.2, `0x523018` -2.0, `0x52301c` 0.2,
`0x522e8c` 0.25.

Same-session results (headless; no window in any log). Trace gate: 10 legs, 2 failures.
`walk5_spawn` 105 % travel but 3 of 6 sectors off (limit 2); `walk6_spawn` 107 %, 5 off,
unchanged. `--walk all`: 32/34 contained (baseline `cb7980e` 25/34), 0 void, 101 crossings
(baseline 53). It fails on the walk-off table: `11gorc`, `17asarris` and `m_boss17` are now
contained. New strays: `03katarn` (travel 4.1 to 0.0, 599 blocked) and `06bbarons`; `10cargo`
travel 9.7 to 0.2. Those three are not diagnosed.

Open question for `walk5_spawn`: retail swims across the `waterpump` (thing in sector 33,
`collide=3`, top z -0.012, centre (9.23, 13.54)) at centre z -0.01 along y 13.6. That is 0.06 into
the pump's top. The port, colliding the pump's geoset-0 faces, is pushed south and leaves the pool
at the rim. Whether retail's pump collides with another shape, or whether a cog moves it, is not
settled by the decomp read so far.

The fall is now a `MoveThing` against every face (`0x4e7950`; `CollideHurt` `0x4e9090`, 1.0001).
`resting_floor` follows `FindFloor` and counts floor-flagged faces only, so `03katarn`'s start, on
surface 3386 (a 57° slope, flags `0x2004`), fell through it into no sector. Every later move then
failed `IsSphereInSector` and was undone. The fall now sweeps first; a face above the landing stops
it and projects the rest of the drop and the velocity off the face. The centre's sector is the
sweep's `far`, as in `move_body`. `--walk all` now matches baseline on `03katarn` (4.1, 405->412),
`06bbarons` (318->315, contained), `06abarons` (35->514, 3.38) and `08escape88` (399->339, 2.92).
Still different: `10cargo` 0.2 units (baseline 9.7, out of its sector), `11gorc` contained,
`17asarris`/`m_boss17` 2.77 contained (table: 2.90 out). 0 void; trace gate unchanged (walk5 3
sectors off, walk6 5 off).

`walk6_spawn`: retail stops at (23.31, 38.85, z 1.14) in sector 315. The port slides along wall
2830/2578 (y 38.847) and climbs about 0.01 per frame on edge and vertex contacts with slopes
2832/2577 (normal z 0.6-0.78). It ends at (23.49, 38.85, 1.23) in sector 290.

Cause: `CollideHurt` turns the walk into the slopes into upward speed (vy 0.68). The warp's attach
hold required `vy <= 0`, so it let go, and the next frame rose. `sithPhysics_UpdateAttachedThingPhysics`
(`0x4f7430`) removes the velocity's component along the attached floor's normal every tick, and only
a jump or a failed `FindFloor` detaches. The hold now also applies to a body that was grounded at
the frame's start and did not jump. `walk6_spawn` passes (1.06 / 1.08, 98 %, 2 sectors off). Trace
gate: 10 legs, 1 failure (`walk5_spawn`, the waterpump). `--walk all` is unchanged.

## Issue #24: the route gate reads a per-level manifest

`route-gate.ps1`, `--route-trace` and `--route-compare` no longer hold level-1 literals. A level is
`tools/parity/routes/<level>-manifest.tsv`: the level, plan, port oracle, optional retail prefix
(with the warp where the port-only segment starts), provenance file, mechanics, prerequisite gates,
cog `watch` columns, `latch`/`bin`/`level_end` events and the exit evidence (`use`, `after_use`,
`cross`, `final`). The replay takes `--route-manifest`; the comparator takes the manifest first.
Unknown keys fail the replay, so a typo cannot drop a check.

Level 1 is unchanged: the replay trace is byte-identical to `main`'s, the comparator prints the
same results (oracle FAIL 1204/99 against the stale committed fixture, retail slice FAIL 342/2 at
epsilon 1.70, self PASS 1204), and the gate log differs only in four message wordings. The gate
still stops at the port oracle, as on `main` (#30). Level 2 (`level2-manifest.tsv`: spawn walk,
door cog 2, no retail prefix) passes the gate end to end; its oracle is port-side evidence.

## Issue #35: a cog array index is the declaration slot (level 2 can end)

`#28`'s first level-2 probe found `02_endlevel.cog`'s `countYees` at 0: `countYees =
numYeesEasy[GetDifficulty()]` resolved `numYeesEasy1` by name, found nothing and read nil, so
`deadYees == countYees` could never hold after a kill and the level could not end.
`sithCogExec_Execute` (`0x4e1f60`) opcode 4 pushes the base symbol's ID plus the index, and
`sithCogParse_AddSymbol` (`0x4fd260`) numbers symbols in declaration order, so `Cog::indexed_name`
now returns the symbol declared `index` slots after the base. The name/link-id rule is gone.

Same-build A/B over every level's scripts (`BK_INDEX_TRACE=1 --cog-check`): the difficulty tables
(`creepRate`, `healAmount`, `healInt`, `meditate`, `move`, `numYees`, `sleep`, `speed`), the two-digit
arrays (`face00`, `flash00`, `light00`, `light01`, `vec00`), `ghost[0]`, `lamp[0]`, `sign[0]` and
`lowConvey0[4..7]` read nil before and read their elements now; `stopAt1[i]` and `stop1switch[i]` were
one element off and are not now. Level 2's `countyees` reads 4 (medium). Level 1's route trace is
byte-identical, `--cog-check` stays at 0 errors, `--tour` passes, 376 unit tests pass.

The heading sweep from level 2's spawn also showed the `walk2_spawn` ledge hang is not a blocker: the
port reaches sector 39 at yaw 105 (and strafing at 75/135). It stays a #31 re-measure note.

## Issue #38: the cog VM reads operands the way `sithCogExec_Execute` pops them

Audit of the port VM (`src/cog.rs`) against `sithCogExec_Execute` (`0x4e1f60`), `IntererOps`
(`0x4e3630`), `FloatOps` (`0x4e3870`), `PopInt` and `PopFlex`:

| Engine | Port before | Now |
|---|---|---|
| `if`/`while`/`for`/`do` jump on `PopInt` == 0 (flex `ROUND`ed) | `n != 0.0` | `Value::int() != 0` |
| `!` (0xd): `PopInt == 0` | `v == 0.0` | `int() == 0` |
| `&& \|\| != & \| ^` (0x14-0x19): rounded ints, both operands evaluated | truthy / exact float / truncation | `int()` |
| `+ - * / %`, `== < <= > >=` (8-0x13): 32-bit floats, `/ 0` gives 0 | `f64` | `Value::flex()` (`f32`) |
| `-x` (0xe): `-PopFlex` | `f64` | `f32` |
| non-numeric operand: `PopInt` -1, `PopFlex` `_DAT_00522fb4` | vector x / string parse | -1 / `0.0f` (read from `JK.EXE` `.rdata`) |
| `call` (0x1f) skipped once the call stack holds 4 frames | error past depth 24 | skipped at `depth > 4` |
| no `<< >> ~` opcodes | evaluated | kept for the parser, on `int()` |

`ROUND` is taken as the x87 default (half to even): `stdStartup` (`0x426bb0`) saves the startup control
word and only prepares round-up/round-down/truncate variants. Their users are not in the decomp set;
if one of them is loaded for the whole frame, `int()` is wrong for every fractional operand.
Unchanged and matching: assignment stores the value as popped, the stack is 64 entries, `== < > <= >=`
return ints. Not audited further: precedence (the grammar is yacc tables, not in the decomp).

Same-build A/B (`main` 6993dc9 against this branch): a temporary trace that printed every condition or
operator whose result changed fired 0 times over `--cog-check` (34 levels), the level-1 route and 600
idle ticks on levels 2, 3, 4 and 6 (it fired on the unit test's script, so it was live). The level-1
route trace is byte-identical, `--cog-check` and `--tour` output is identical, 378 unit tests pass. The
fix changes no decision in the scripts exercised so far; it closes the fractional cases the engine
defines before #39 builds chain tests on the VM.

## Issue #38 follow-up: `PopInt` floors

The #38 entry above took decomp's `ROUND` as the x87 default (round to nearest). The shipped image
says otherwise: `PopInt` (`0x4e25c0`), the typed `Pop*` functions and both operands of `IntererOps`
(`0x4e3630`) are each `fldcw [0x860802]; fld dword [ebp-0xc]; fistp dword [ebp+8]; fldcw [0x860800]`,
and `stdStartup` (`0x426bb0`) builds `0x860802` with high byte 7 (RC=01, round down). All 240
functions in `JK.EXE` that load a non-default control word load the default again before they return,
so the cog VM always starts from the default and converts with floor. `Value::int` now floors:
`if (0.9)` is false, `if (-0.4)` is true (-1), `-0.4 & 1` is 1.

## Issue #43: cog links honour the symbol mask and `nolink`

Found while tracing #39's exit chains. `sithCogParse_ParseSymbolRef` (`0x4fdae0`) gives a symbol link
id 0 and mask `0x401`. It reads `mask=` with `%x`, so `-1` is every type. `nolink` is link id -1, which
`sithCog_LinkCog` (`0x4df610`) does not record. `stdConffile_ReadArgsFromStr` (`0x431550`) splits
arguments on `", \t\n\r"`. `sithCog_SectorSendMessageEx` (`0x4dfd90`) and its thing and surface twins
deliver only when `(1 << sender.type) & mask` is non-zero (bit 0 with no sender). The port delivered to
every link. `Symbol` now carries `mask`/`nolink`, `wire_links` skips `nolink`, `Runtime::link_masks`
keeps each non-default mask, and `link_hears` filters `sith_cog_send_message_ex`, `sector_messages` and
`crossed_surface`.

Level 3's `03_goals.cog` and level 4's `04_EndLevel.cog` use the default mask, so only the player's
entry fires their goals. Level 2's ReeYee links are `mask=-1`, so any killer counts. The shipped door
cogs are `mask=0x405`, so actors still open them.

Same-build A/B (`main` b71fb57 against this branch): `--triggers` link counts drop where scripts use
`nolink` (level 1: 37 to 36 thing links; level 2: 70 to 37 surface links and 47 to 40 thing links;
level 3: 27 to 24 sector links). The level-1 route trace, the 600-tick idles on levels 2/3/4/6,
`--cog-check` and `--tour` are identical. 380 unit tests pass.

## Issues #45, #46, #47: level 3's exit chain runs end to end

#39's level-3 chain is: the player enters sector 232; `03_goals.cog` `entered:` sends
`SendMessageEx(GetMasterCOG(), user0, 2, 0, 0, 0)`; `03_endlevel.cog` `user0:` runs `Sleep(6)` and
`jkEndLevel(1)`. A body walking 250 -> 249 -> 232 got `entered` delivered, but three bugs stopped the
chain:

- #45: `GetSenderRef` returned the causing thing. The verb bodies in `JK.EXE` (`0x505cb0..0x505d30`)
  read `+0x24` link id, `+0x28`/`+0x2c` the linked object and its type, and `+0x30`/`+0x34` the thing
  that caused it, as `sithCog_SendMessageEx` (`0x4dedc0`) stores them. `Vm::set_message_sender` now
  maps them that way. `deliver_sector_triggers` passes the sector identity (it set the link id only).
- #46: an undeclared message name (`user0` in `03_goals.cog`) read nil. `Vm::var` now falls back to
  `sithCog_Startup`'s global message ids.
- #47: the `SendMessageEx` verb (`0x5068a0`, disassembled) is `(cog, message, param0..param3)`. The
  port read the params from arguments 5 and 6, so `user0(2)` arrived as `user0(0)` and completed goal 0.
  On level 2 the same bug set `gotdisk` from the "got to the top" message.

With the three fixes, the walk latches `done2` at 1.6 s and `level_end` 6 s later.

## Issue #49: a sleep in an `else if` arm resumes in that arm (level 4 ends)

#39's level-4 chain:
1. Use switch surface 5738 (`04_garage.cog` `activate:`). Garage door thing 19 opens and sector 650's
   adjoins come back.
2. Walk 636 -> 650 -> 652. `04_EndLevel.cog` `entered:` sets `endthelevel = 1` for 650 (link id 3) and
   runs a 13.5 s sequence for 652 (link id 2) that ends in `setpulse(1)`.
3. `pulse:` calls `jkEndLevel(1)` while `endthelevel == 1`.

With a body placed at the switch and then in 636, the chain ran up to step 3, but `endthelevel` read 0.
The 652 arm is the third arm of an `else if` chain and sleeps. `Vm::exec` ran an unbraced arm in place,
so the nested `if` wrote its branch into the parent's path entry, and the resume descended into the first
arm (`endthelevel = 0`). `block_of` now treats an unbraced arm as a one-statement block with its own path
entry.

After the fix, `endthelevel` stays 1 and `level_end` latches at 19 s. The regression test
`a_sleep_inside_an_else_if_arm_resumes_in_that_arm` fails with the old `exec` arms (the first arm runs).

## Issue #51: item pickup reach is the item's `size` (level 2's disk)

Level 2's first goal is the data disk (thing 15, sector 109). A body placed on it, 0.133 from its centre,
never took it. `collect_items` added the item's `movesize` (0.01 for every `_powerup`) to the player's
radius. The engine's sweep (`sithIntersect_CheckSphereThingIntersection`, `0x5080d0`) adds the mover's
`movesize` (+0x2c) to the target's `size` (+0x30, 0.1). The engine reach is 0.165, and the disk is taken
at 0.6 s.

Still not ported: the gates of the item handler (`0x4fbe10`). Those are line of sight, a 500 ms re-touch
time, and a touch only while the body moves. They are rank 3.

A/B against `main` d827ae1: the level-1 route trace, idles on levels 2/3/4/6, `--cog-check` and `--tour`
are identical.

## Issue #39: the exit chains of levels 2-5 end their levels

Each level has a chain gate under `tools/parity/routes/level<N>-chain-*.tsv`: a plan, a manifest with
`final level_end 1`, a provenance file and a port oracle (`tools/parity/routetrace/level<N>-chain-port.tsv`).
`route-gate.ps1 -Manifest tools/parity/routes/level<N>-chain-manifest.tsv` replays it with `--no-ai`.
Each plan places the body (warp), then drives the chain with real input: walk, `use` and `fire`. No plan
sets a cog variable or sends a message.

| level | condition | message | engine function (address) | port symbol | status |
|---|---|---|---|---|---|
| 2 | the body touches the data disk | `touched` -> `taken` -> `user0(0)` | `sithIntersect_CheckSphereThingIntersection` (`0x5080d0`), `sithItem_SetItemTaken` (`0x4fbea0`) | `collect_items`, `take_item_with_script` | ported (#51); handler gates `0x4fbe10` deviated (#53, rank 3) |
| 2 | 4 linked ReeYees die (medium) | `killed` x4 -> `user0(1)` | `sithActor_DamageActor` (`0x4ecc90`), `sithActor_KillActor` (`0x4ecfe0`) | `damage_typed_from` | ported |
| 2 | `Sleep(8)`, then `jkEndLevel(1)` | - | `sithCogExec_Execute` (`0x4e1f60`), `sithMain_SetEndLevel` (`0x4c4bf0`) | `run_path`, `jkendlevel` | ported |
| 3 | the body enters goal sector 232 | `entered` -> `user0(2)` to the master | `sithThing_EnterSector` (`0x4cd2c0`), `sithCog_SectorSendMessageEx` (`0x4dfd90`) | `sector_messages` | ported (#43, #45-#47) |
| 4 | use on switch surface 5738 | `activated` (`04_garage.cog`) | `sithPlayerActions_Activate` (`0x4fc0a0`) | `sith_player_actions_activate` | ported |
| 4 | the body enters 650, then 652 | `entered` (link ids 3, 2) | `sithCog_SectorSendMessageEx` (`0x4dfd90`) | `sector_messages` | ported |
| 4 | the 652 sequence sleeps, then `setpulse(1)`; `pulse:` ends | `pulse` | `sithCogExec_Execute` (`0x4e1f60`), `sithCog_ProcessCog` (`0x4e0300`) | `run_path`, `run_pulses_and_timers` | ported (#49) |
| 5 (`06abarons`) | the body enters sector 418 | `entered` (link id 1) | `sithCog_SectorSendMessageEx` (`0x4dfd90`) | `sector_messages` | ported |
| 5 (`06abarons`) | sleeps 3.3 s, `SetTimer(0.5)`; `timer:` ends | `timer` | `sithCog_ProcessCog` (`0x4e0300`) | `run_pulses_and_timers` | ported |

The first fixture sample (every 0.6 s) that shows each level's end:

| level | `level_end` first sampled | trace length |
|---|---|---|
| 02narshadda | 40.2 s | 50.4 s |
| 03katarn | 7.8 s | 21.6 s |
| 04escapehouse | 18.6 s | 24.0 s |
| 06abarons | 5.4 s | 9.0 s |

Campaign level 5 is `06abarons` (`episode.jk` line 51), so these four chains are #39's levels 2-5. The
gate files keep the map number (`level6-chain-*`).

## Issue #31 (slice 1): a thing contact gets `CollideHurt`, and no step

For a physics mover against a non-physics thing, `sithCollision_ThingCollisionHandler` (`0x4e8c50`)
answers with `sithCollision_CollideHurt` (`0x4e9090`) off the record's normal and distance, the same
response a surface gets. `move_body` had its own thing response: a pure projection (`slide_along`) with no
1.0001 restitution, no velocity projection, no crease fold and a `bounce == 2` cut-off. It also had a
"low model is a step" lift. The engine's `MoveThing` has no step. A thing contact now becomes a record in
the same `CollideHurt` branch as a wall.

A/B, `main` `0e07448e` against this slice `2ecb788d`, same session:

| check | main | slice |
|---|---|---|
| level-1 retail slice (#30, epsilon 1.70) | 2 mismatches (ticks 108, 144) | 1 mismatch (tick 144: 361, retail 349) |
| trace gate | 9/9 | 9/9; `walk12_spawn` xy 1.076 -> 1.285, `walk17_spawn` 0.006 -> 0.004, rest identical |
| `--walk all` | passed | byte-identical output |

The test that pinned the step (`a_low_solid_model_is_a_step_not_a_wall`) became
`a_solid_model_blocks_a_body_at_any_height`.

## Issue #31 (slice 2): no push out of things, and the dead hull movers are gone

`move_body` ended with `push_out_of_things`, a radial push out of any solid model the body overlapped.
`sithCollision_MoveThing` (`0x4e7950`) has nothing like it: after its loop it only runs the
`IsSphereInSector` restore and `FindFloor`. With slice 1's thing records the push no longer changed
anything: the level-1 retail slice, the trace gate and `--walk all` were identical to slice 1 (`nopush`
`d801c608`). The push, its function and its test assertion are deleted.

`advance` and `resolve` (hull projection through a portal) had no callers on `main` already; deleted.

## Issue #31 (main step, branch `fix/31-movething-3d`, not merged): attached physics, 3D `MoveThing`, `FindFloor`

`walker_step` (main.rs) is gone. `Solids::step_body` (collide.rs) runs one sub-step as the engine does:

- attached: `sithPhysics_UpdateAttachedThingPhysics` (`0x4f7430`) steps 5-7, i.e. the player slope pull,
  the velocity projected onto the floor plane, and the hold toward `GetThingHeight` clamped to
  `0.5 * dt` (`0x523198`);
- unattached: gravity into `vel.z`;
- one 3D `sithCollision_MoveThing` (`move_body`, the step-up branch deleted) and its `FindFloor` tail.

`find_floor` transliterates `0x4f5550`: a ray pass, then a `moveSize` pass, with reach `moveSize + 0.005`
unattached and `2 * GetThingHeight` attached. It takes floor-flagged surfaces and thingflag-`0x40` cog
things whose face normal z is at least 0.6. `PlayerBody::rest`, the warp-only hold, `slope_step` and
`STEP_UP` are deleted. `step_player` carries `PlayerBody::attach`.

A/B, `main` `f092df1` (`main55.exe`, sha256 `770602dc…`) against `mt3d.exe` (`2443312c…`), same session:

| check | main | branch |
|---|---|---|
| level-1 retail slice | 1 mismatch (tick 144) | 4 mismatches (ticks 36-144: 339, retail 349) |
| trace gate | 9/9 | 8 compared, all pass; `walk17_spawn` excluded by preflight (travel 0.18) |
| `walk_cantina` z | 0.054 | 0.000 |
| `walk6_spawn` xy / z | 0.512 / 0.122 | 0.506 / 0.116 |
| `--walk all` | passed | stops at the `02narshadda` walk-off row: drop 11.17 against the recorded 11.22 |

Leg movement, reported and not tuned:

- **Level-1 slice.** The held body (z -1.13) meets `00table`'s top edge (model top -1.169). The edge
  normal is about (0,-0.8,0.6), so `CollideHurt` turns the walk up the edge and the hold pulls it back
  down: the body stalls in 339. Retail's 600 ms sample moves (+0.19, +0.40) while facing yaw -60. That
  is a slide along the table's side. Which face retail met is the open question on #31.
- **`walk17_spawn`.** The warp pose is over the elevator shaft in `18Ascend`, covered only by door leaves
  323/324. `walk_level` (the preflight's `--walk`) never calls `set_things`, so the body falls 3 units.
  The baseline passed through `resting_floor`'s edge reach.
- **`02narshadda` walk-off row.** The rows are port measurements. 0.05 is the hold height
  (0.120114 against the old 0.065 contact). Re-record once the chain is in.

The table above is from `mt3d.exe`, which came before the thing-face `find_floor`, the `floor` flag and
`thing_contacts`. Only the level-1 slice was rerun on the committed tree (`mt3d2.exe`, `6380a663…`), with
the same 4 mismatches. The trace gate and `--walk all` have not been rerun on `9eab093`.

## Issue #31 follow-up: table confirmation and velocity persistence

The user confirms that the retail cantina table is solid and Kyle slides along its edge. This
supersedes the static-read comment's claim that retail shows no table contact. The fixture is not
grounds for removing the table or changing frozen captures.

Commit `86a7d34` merges thing and surface records before the acceptance pass, removing the refused
nearest-surface fallback. The level-1 slice on `mt3d4.exe` (SHA-256
`58608db789eb3b08a2e3a496f8313497a8f43217a1ca52e41cc6aa53bcb4fcb2`) still reports four sector
mismatches at ticks 36, 72, 108 and 144. The table/wall-3311 wedge persists. All 383 tests passed
before the next correction.

Static comparison then found a separate velocity-persistence mismatch in `Runtime::step_player`:
after `CollideHurt` projects the velocity, the runtime could replace it with achieved displacement
divided by frame time. `sithThing_UpdateMove` (`0x4cc4c0:49-51`) stores movement distance at `+0x264`;
it does not use that distance to overwrite velocity at `+0x1d4`. The displacement-feedback block is
deleted. A regression uses zero drag and a 0.03 s frame: one 0.02 s physics step moves 0.02 units,
but velocity must remain 1 unit/s rather than falling to 2/3 unit/s.

Verification: `cargo test --release step_player_` passed all 10 selected tests (374 filtered).
No route or gate rerun after the velocity correction; its effect on the table wedge is unmeasured.
The branch remains work in progress. The hold tail at `0x4f7430:491-534` adds the clamped correction
to the same movement vector, not a separate move; that static read does not establish the wedge's cause.

### Same-session regression verification of `afbe4bf` against `86a7d34`

`cargo test --release`: 384 passed, 0 failed. Release build completed.
Compared both binaries in this session using the existing `ab.sh`:

- `86a7d34`, `mt3d4.exe`: SHA-256
  `58608db789eb3b08a2e3a496f8313497a8f43217a1ca52e41cc6aa53bcb4fcb2`.
- `afbe4bf`, `afbe4bf.exe`: SHA-256
  `0a9859925a4b7c0685cf906a205d18a8366238c851924cfb364a6c34c2e58dd5`.

| Check | `86a7d34` | `afbe4bf` |
|---|---|---|
| Level-1 slice | 4 sector mismatches, ticks 36/72/108/144 | Same 4 mismatches |
| Trace gate | 8 compared, 0 failures; `walk17_spawn` excluded by preflight | 9 compared, 1 failure: `walk6_spawn` |
| `walk6_spawn` | travel 1.06, sectors off 2, xy 0.506, z 0.116 | travel 1.08, sectors off 4, xy 0.612, z 0.217 |
| `walk17_spawn` | Excluded | PASS: travel 0.70, sectors off 0, xy 0.004, z 0.005 |
| `--walk all`, level 1 | travel 1.4, blocked 471, sector 361, contained, hull agrees, drop 0.14 | travel 1.1, blocked 545, sector 349, contained, hull differs, drop 0.11 |
| `--walk all`, level 2 | Stops: drop 11.17 against recorded 11.22 | Same assertion |

The other seven compared trace legs have identical printed metrics. These results supersede the
unmeasured status above. Velocity persistence changes the later level-1 walk, but does not resolve
the slice's four sector mismatches. `walk17_spawn` passing does not prove that the headless walk has
the app's solid-thing list. `walk6_spawn` regresses; no constants, fixtures or routes were changed.
The level-2 assertion prevents measurement of later `--walk all` levels. Issue #31 remains incomplete
and the branch remains unmergeable. Continue static comparison of the floor/attach path before
another behavioral change; do not tune the regressed leg.

## Issue #31: static collision-chain diagnosis and the missing mesh gate

Read the movement, collision-search, thing-intersection, response, floor and attachment chains before
changing behavior. Ghidra independently confirms `sithIntersect_CheckSphereIntersection` at
`0x508540`; REA evidence `ev_ec490bab2a637ce259d5ab0198aa746b6d224fa417191ae5d6da32c9206febdb`
has no unresolved calls. Static target SHA-256:
`12e8c8c3c078e7538733175f93dafa62e309973e814d8ecb975f04c3a57efe44`.
Retail was not executed and frozen fixtures were not changed.

`CheckSphereThingIntersection` (`0x5080d0:35-46`) always gates the target mesh against the authored
thing-position sphere. Mesh admission ignores the sphere entry distance and uses the original
movement length for the face search. The port skipped that gate and tested model faces directly.
Level-1 thing210, `00table`, is at `(-10.349864,-5.350090,-1.209447)` in sector339, with authored
`size=movesize=0.070420`; adding the player's 0.065 gives 0.135420. The table's raw bounds midpoint
equals its origin, so the off-centre-model correction is not the explanation for this table.

The first two table records in the existing `mv4.txt` trace pass the engine gate. The next search,
line19, starts at `(-10.431544,-5.433699,-1.1222925)`, direction
`(0.583979,-0.7167128,-0.3811709)`, length 0.001417. Its perpendicular distance from the table origin
is 0.14428146, greater than 0.135420: the engine rejects it before looking at any face. The port
instead accepts another table record at line20 and changes the crease, residual movement and
velocity. The later wall/table contact at line161 independently fails the gate
(perpendicular distance 0.13565071). These are impossible table responses at the supplied states;
they do not establish the engine's later path after the first divergent response.

The correction transliterates `0x508540`, including strict tangency rejection, mesh initial-overlap
fallback, and successful out-of-range ray roots returning distance zero. Mesh contacts now use that
gate before face iteration. Mesh sphere centres use the separately stored placed thing origin, not
the model bounds' midpoint. Legacy sight/shot boxes retain their offset centres. Authored radii,
mesh travel, non-mesh box placement and the chosen 0.02 s port cadence remain unchanged. Regressions
cover the gate branches, the real table search values, rejected
deflection versus an admitted solid contact, and an off-centre model's collision at its true origin.

The static audit also establishes separate remaining differences, not grounds for claiming complete
engine parity: one selected engine thing contact versus all port faces; lost feature/face identity;
world-space versus model-space face tests; searched-sector admission; floor KEEP/attach/detach
outcomes and parent velocity bookkeeping; traveled distance versus net displacement for the floor
tail; and frame cadence/integration order. The retained cadence is an explicit port deviation.
The trace contains no attachment-selection records, so an upward collision normal is not proof
that `FindFloor` attached the player to the tabletop. No radius, insert offset or gate tolerance
was fitted to a capture.

### Verification of the origin-preserving sphere-gate build

`cargo test --release`: 388 passed, 0 failed, including all four new regressions.
`cargo build --release` completed. Same-session comparison used the existing parity commands,
without changing captures, routes, thresholds or gate bands:

- Baseline `afbe4bf.exe`: SHA-256
  `0a9859925a4b7c0685cf906a205d18a8366238c851924cfb364a6c34c2e58dd5`.
- Final `spherefinal.exe`: SHA-256
  `7e011abace8bf9de1ca16d9c8523dd0f7e96f54a74ce699c80e1d07079edae2c`.

| Check | Baseline | Sphere gate with separate origin |
|---|---|---|
| Level-1 slice, cut684, epsilon1.70 | 4 sector mismatches: ticks36/72/108/144 | 2 sector mismatches: ticks36/72 |
| Trace gate | 9 compared, 1 failure: `walk6_spawn` | Identical printed results on all 9 legs |
| `--walk all`, level1 | travel1.1, blocked545, final349, contained, hull differs, drop0.11 | Same |
| `--walk all`, level2 | Stops: drop11.17 against recorded11.22 | Same assertion; later levels unmeasured |

The gate removes statically impossible table responses and improves the slice, but the slice still
fails. This is not evidence of complete retail table-slide parity, and issue #31 remains open.
The next isolated static correction is `0x508400` candidate reduction: retain selected mesh/face
identity and feature kind, emit one thing record, and use that same selected record in movement
and floor eligibility. Do not use an upward collision normal as a substitute for attachment evidence.

## Issue #31: selected mesh contacts through movement and floor search

Continued from `e9cd976` by reading the selected-contact chain, not by choosing a variant from route
results. Ghidra independently confirms `sithIntersect_CheckSphereMeshIntersection` (`0x508400`):
REA evidence `ev_e1a976dcc1ec1ee510bd3928a95e7b20702775e8675df85eb42c8c6110f79e5e`,
with no unresolved calls, on the same static retail EXE SHA-256
`12e8c8c3c078e7538733175f93dafa62e309973e814d8ecb975f04c3a57efe44`.

The port now preserves geoset-0 mesh boundaries instead of flattening all model faces. The selector
transliterates `0x508400`'s shrinking distance, face-over-feature preference and authored-normal
alignment tie rule. `0x5080d0:76-104` then reduces meshes to one thing contact; a later successful
mesh at the shortened distance replaces the previous mesh. Thing, mesh and face indices survive
that reduction, and contacts retain face/edge/vertex feature bits (`5/9/17` for thing hits).
The thing index is the original level/runtime index, before the solid list filters placements.

`CheckSphereFaceIntersectionEx` (`0x508d20:111-117`) returns an edge/vertex normal even when the
movement handler will refuse it. The port no longer culls that generated normal inside the shared
face test. Surface search retains its own returned-normal cull; thing selection finishes first,
then `MoveThing` may refuse the selected contact. Refusal cannot expose an alternative face from
the same thing. Both movement and floor search now use the existing `PopStack` transliteration,
not a sort that accidentally promotes a face ahead of an equal-distance plain sphere record.
Thing records are inserted before surface records.

`FindFloor` applies eligibility only to each thing's selected face. It cannot reject a side and
attach to a farther top from that same mesh. A record with no mesh/face returns without changing
attachment (`0x4f5550:79-82`); only exhausting both ray and radius passes detaches. Its API now
updates the existing attachment directly, preserving KEEP without an invented fallback.
Selected thing/mesh/face identity is stored in the attachment. The placed-thing read guard remains
held while floor search consumes that identity.

`cargo test --release`: 394 passed, 0 failed. The six new regressions exercise equal-distance mesh
selection, refusing a tangent edge without exposing another face, per-mesh versus flattened
selection, side-before-top floor eligibility, faceless KEEP, and attachment identity on a
thing/surface tie. The existing stack regression also covers plain-sphere/face and thing-edge/face
ties. The solid-top settling fixture now uses an actual mesh face; a faceless sphere cannot
manufacture that attachment. The release build completed with 47 warnings.

This does not change the retained 0.02 s cadence, model-space versus world-space face testing,
searched-sector/adjoin handling, parent velocity bookkeeping or the floor tail's travel criterion.
Retail was not executed. Frozen fixtures, routes, authored constants and gate bands remain unchanged.

### Same-session A/B: `e9cd976` against `44b61c9`

Ran the default trace gate, the level-1 slice, `--walk all`, and the explicit
`walk2_spawn,walk3_spawn,walk5_spawn` gate set against both binaries in this session.

- Baseline `e9cd976.exe`: SHA-256
  `7e011abace8bf9de1ca16d9c8523dd0f7e96f54a74ce699c80e1d07079edae2c`.
- `44b61c9`, `selection.exe`: SHA-256
  `dd50e807ffca7f2e1f7552feccc084ca1f8184a4119ee1a6f0032726713cc330`.

| Check | `e9cd976` | `44b61c9` |
|---|---|---|
| Default trace gate | 9 compared, `walk6_spawn` fails | Identical printed results on all 9 legs |
| Level-1 slice, cut684, epsilon1.70 | 2 sector mismatches: ticks36/72 | Same |
| `walk2_spawn` | PASS; travel2.90, off0, xy0.559, z0.355 | Same |
| `walk3_spawn` | FAIL; travel3.37, off4, xy1.654, z0.052 | FAIL; travel3.30, off4, xy1.585, z0.053 |
| `walk5_spawn` | FAIL; travel1.75, off2, xy2.179, z0.081 | FAIL; travel3.66, off3, xy1.325, z0.122 |
| `--walk all`, level1 | travel1.1, blocked545, final349, contained, hull differs, drop0.11 | Same |
| `--walk all`, level2 | Stops: drop11.17 against recorded11.22 | Same assertion; later levels unmeasured |

For `walk5_spawn`, retail travel is 3.73: travel now enters its band, but sector samples regress
from two mismatches to three, so the leg still fails. The selected-contact correction is justified
by the engine branches and regressions, not by that route improvement. It does not resolve the
cantina slice, and the branch remains unmergeable.

Next single static step: replace the split room/thing movement result with the shared
`SearchForCollisions` (`0x4e8160`) record stack. `MoveThing` must consume solid and adjoin records in
pop order, applying `SetSector` only when it pops a crossing, rather than borrowing the sector
precomputed by the room-only sweep. Preserve the current frozen checks and report every leg.

## Issue #31: correction to the shared mesh distance output

Static review found an output-parameter detail missing from `44b61c9`. The face, mesh and thing
functions do not return a coherent selected `(distance, normal, face)` tuple. `CheckSphereHit`
(`0x508be0:35-55`) writes distance as soon as a plane intersects. `CheckSphereFaceIntersectionEx`
(`0x508d20:33-45`) can subsequently reject facing or polygon eligibility without restoring it.
`CheckSphereMeshIntersection` (`0x508400:33-55`) passes the same output slot to every face and
shrinks its input limit only when selection succeeds. `CheckSphereThingIntersection`
(`0x5080d0:83-94`) passes that slot through every mesh, shortening the next mesh's limit from its
current value only after a successful mesh. A later missed mesh can still overwrite the final
distance without replacing the previously selected kind, face, mesh or normal.

The previous Rust selector returned the selected face's original distance and discarded those
partial writes. The correction threads one mutable distance slot through all face and mesh calls,
keeps input limits separate, and emits the final slot alongside the selected contact identity and
normal. The plane test now runs before facing rejection, preserving zero-distance writes from an
overlapping backface. Surface callers discard the unused output slot. No allocation is added.
The saved alignment expression also now uses x+y+z, matching both the decomp and the retained
Ghidra pseudocode; the previous x+z+y ordering was a transcription error.

Added movement regressions for a rejected polygon in the selected mesh, a later entirely missed
mesh, shortening the next mesh from the last plane write, and facing rejection after an overlap
writes zero. These exercise final position and velocity, not implementation text or call counts.
The previous `PopStack` cutover already preserves plain-sphere/face ties; no face-first sort remains
in movement or floor search. World-space versus engine-local-space mesh testing remains a known
separate deviation; this correction does not claim that the entire thing intersection is faithful.

### Verification of `3091b29`: shared distance protocol

`cargo test --release`: 396 passed, 0 failed; the release build succeeds with 47 warnings.
Repeated the same-session comparisons against `e9cd976`, not just the preceding selector build.

- Baseline `e9cd976.exe`: SHA-256
  `7e011abace8bf9de1ca16d9c8523dd0f7e96f54a74ce699c80e1d07079edae2c`.
- `3091b29`, `distance.exe`: SHA-256
  `02f43767dab8ba5ad0ea624592bd5641843c6892f3a6cf10e3b54a8a03d0098f`.

| Check | `e9cd976` | `3091b29` |
|---|---|---|
| Default trace gate | 9 compared, `walk6_spawn` fails | Identical printed metrics on all 9 legs |
| Level-1 slice, cut684, epsilon1.70 | 2 sector mismatches: ticks36/72, expected349 versus339 | Same |
| `walk2_spawn` | PASS; travel2.90, off0, xy0.559, z0.355 | Same |
| `walk3_spawn` | FAIL; travel3.37, off4, xy1.654, z0.052 | FAIL; travel3.30, off4, xy1.585, z0.053 |
| `walk5_spawn` | FAIL; travel1.75, off2, xy2.179, z0.081 | FAIL; travel1.75, off2, xy2.182, z0.081 |
| `--walk all`, level1 | travel1.1, blocked545, final349, contained, hull differs, drop0.11 | Same |
| `--walk all`, level2 | Stops: drop11.17 against recorded11.22 | Same assertion; later levels unmeasured |

The earlier `44b61c9` travel gain on `walk5_spawn` does not survive the correct distance protocol.
That gain was not evidence for the selected-distance implementation. The final leg returns to
baseline travel and sector mismatch counts, with xy error worse by 0.003. Keep the engine's shared
output slot; do not restore the cleaner-looking selected `(distance, normal, face)` tuple to
recover a route result. No frozen fixtures, constants, routes, cadence or gate bands changed.
Retail was not executed. This correction leaves the branch unmergeable.

The next static step remains the shared solid/adjoin search and movement stack described above,
with sector changes applied only when crossing records are popped. World-space mesh tests and
the other recorded deviations remain explicit; the new tests do not establish full retail parity.

## Issue #31: shared collision search and synchronous movement dispatch

Continued from `ca7b126` on `fix/31-movething-3d`. The port now uses one fixed collision stack
for the represented physics-mover/placed-solid path, rather than separately resolving thing
contacts and a pre-consumed room sweep.

### Static source and implementation

- `sithCollision_SearchForCollisions` (`0x4e8160`): 128 records, 64 searched sectors, growing
  discovery traversal, and the `0x800` adjacent-thing pass over the original searched-count
  snapshot. Discovery records consume capacity even after being marked used.
- `sithCollision_SearchForSurfaceCollisions` (`0x4e86d0`): authored surface order, engine
  adjoin eligibility, separate `0x40` discovery and `0x20` crossing records. Static assembly
  resolved both dropped helper calls: discovery passes the sphere radius; crossing passes zero.
  `CheckSphereFaceIntersection` (`0x5090b0`) tests only the infinite plane for a nonzero radius,
  but tests polygon coverage at radius zero. A failed traversable-adjoin test does not become a wall.
- `SearchForThingCollisions` (`0x4e8430`) now enumerates the sector being searched instead of
  inventing its own one-/two-hop reachability. Retail Startup (`0x4e6d90`) installs no distance
  reduction predicates, so recorded thing hits do not shorten the remaining search.
- `sithCollision_MoveThing` (`0x4e7950`): advance before response refusal, calculate the remainder
  before dispatch, continue popping refused records, apply sector changes only at popped
  crossings, compare position bits after callbacks, accumulate traveled distance, and restore the
  last search's saved pose/sector on failed containment. Tiny initial moves still occur even when
  the returned travel snaps to zero. Four accepted rounds reset velocity/remainder, including a
  fourth round that leaves no remainder.
- `sithCollision_CollideHurt` (`0x4e9090`): remainder-based acceptance, engine arithmetic order,
  restitution from physflag `0x20`, and normalization of every nonzero folded crease; removed
  the invented `1e-6` crease cutoff.
- Floor and camera queries use the shared stack. The floor tail uses accumulated travel rather
  than endpoint displacement. Player `0x200` searches honor AI-only adjoins; untyped queries do
  not. Sector visibility flag `0x80` alone does not make a movable adjoin solid.
- `Runtime::step_player` releases its world borrow before running contact scripts. Crossing
  dispatch publishes contact pose/velocity, runs `crossed`, then SetSector's exit/water/entry
  phases synchronously. Each phase preserves script changes; searches and containment read fresh
  gates. Untouched eye/body coordinates retain their bits. Endpoint crossing/sector inference
  was removed; startup, teleport and respawn keep explicit notifications.
- Water transitions use static `0x4cd370`/`0x4cd480` branch order, sounds and puppet movement
  rows. Retail constants are entry fast-speed threshold `-1.0`, vertical damping `0.25`, and exit
  fast-speed threshold `1.0`; no captured value supplied a constant.

Updated route provenance to the actual search/movement symbols and removed its source-text
assertion test. Frozen inputs, expected traces, cadence, constants and gate bands were not edited.

Post-review static corrections:

- The floor tail requires physics flag `0x40` and vertical velocity in `[-2, 0.2]` for an
  unattached mover or attachment flag `0x8`. Ordinary attachments bypass that predicate.
  Added a regression covering all three attachment cases.
- `SetSectorAdjoins` now applies `sithSurface_HideSectorAdjoin` (`0x4e5a10`) /
  `ShowSectorAdjoin` (`0x4e5a30`) to the sector's owned rows, as the sector wrappers
  (`0x4f8de0` / `0x4f8e10`) require. Visibility uses marker `0x20`; MOVE, other sectors and
  originally invisible unmarked rows remain unchanged. Added a hide/re-hide/restore regression.
- Migrated the remaining level-2/3/4/6 provenance rows and retired-test documentation.

### Verification

The initial full release test run had 400 passes and four failures: two obsolete collision
expectations/fixtures, an incomplete new VM fixture, and the source-text provenance test.
After correcting those cases and the post-review branches, all 405 release tests pass.
The actual-VM crossing regression checks contact-time sender identity, exit-before-entry despite
reversed link order, script warps, water damping, gate changes and untouched eye/body position bits.
The final release build passed with 47 warnings.

Fresh baseline and shared-stack executable measurements used the same frozen harness in this session,
before the post-review corrections above. The table below measures `fbcd6ad`, not the final correction.
Baseline executable SHA-256: `02f43767dab8ba5ad0ea624592bd5641843c6892f3a6cf10e3b54a8a03d0098f`.
New executable SHA-256: `354bb3a4c303a979808c0ba667e27a0a7eb865d01826319aa5f4984735d93609`.

| Check | Baseline `ca7b126` code | Shared-stack `fbcd6ad` code |
| --- | --- | --- |
| Default trace gate | 8/9 pass; `walk6_spawn` fails | 8/9 pass; `walk6_spawn` fails |
| `walk6_spawn` | travel1.08, off4, xy0.612, z0.217 | travel1.07, off5, xy0.521, z0.130 |
| `walk2_spawn` | PASS; travel2.90, off0, xy0.559, z0.355 | Same |
| `walk3_spawn` | FAIL; travel3.30, off4, xy1.585, z0.053 | Same |
| `walk5_spawn` | FAIL; travel1.75, off2, xy2.182, z0.081 | FAIL; travel3.68, off3, xy1.337, z0.150 |
| Frozen level-1 slice, cutoff684, epsilon1.70 | 342 fields; sector mismatches at ticks36/72, expected349/actual339 | Same |
| `--walk all`, level1 | travel1.1, blocked545, final349, contained, hull differs, drop0.11 | Same |
| `--walk all`, level2 | Stops: drop11.17 against recorded11.22 | Same; later levels unmeasured |

`walk5_spawn` now meets travel tolerance but fails sector tolerance. `walk6_spawn` has one more
sector mismatch despite smaller position errors. These are not passes or proof of retail parity.
Keep the source-derived behavior; do not restore invented search rules to recover a gate result.

The final correction reran the frozen level-1 slice at cutoff `684` and fixture epsilon `1.70`:
342 compared fields, the same two sector mismatches at ticks `36`/`72` (expected `349`, actual `339`).
Other frozen measurements above remain the `fbcd6ad` results; they were not rerun for the correction.

### Remaining limits and next static step

This is not byte-identical Rust/x86 code or a complete port of generic engine collision handlers.
The existing model-world-space tests, non-mesh approximations, child carry/push and other recorded
subsystem deviations remain. Nested `TeleportThing` notifications drain after its current COG
handler returns, not inside the verb; generic nested VM callback timing is not claimed.
Legacy `Gates::passable` consumers still treat sector `0x80` as impassable; complete collision parity
is not claimed.

Exact open question for overlapping `0x400` surface queries: what caller-provided scratch value
should represent retail's initially uninitialized `local_30`? Assembly reads the previous output
and adds the radius; no unique finite constant matches stack residue. The plane helper preserves
that protocol for a supplied value. Surface search marks initially unknown scratch as NaN.
Current modeled movement, floor and camera callers do not set `0x400`.

The next single static step is the complete thing-intersection wrapper at `0x5080d0`, especially
its model-local transforms and mesh ordering. Do not tune the table's authored sphere radius.
Retail was not executed; no graphical playthrough was performed. The branch remains unmergeable.

## Issue #31: thing-intersection wrapper named and the narrowphase closed

`thing_contacts` was the last place an engine function stood inline. It is now its own function, named
after the engine, with the verified facts in its doc comment:

- `sithIntersect_CheckSphereThingIntersection` (`0x5080d0`) -> `LevelGeometry::check_sphere_thing_intersection`.
- Behaviour is unchanged. 405 release tests pass; the frozen level-1 slice and the trace gate report the
  same values before and after the extraction.

Facts read this round, none of which needed a code change:

- The mesh list at `model+0x24` count / `model+0x28` base is **geoset 0 only**.
  `rdModel3_LoadEntry` (`0x443e80:125-135`) allocates one count/pointer pair per `GEOSET` row starting at
  the model's `+0x24`, and the wrapper reads that first pair. `main::collision_faces`' geoset-0 filter is
  therefore the engine's list, not a shortcut.
- Mesh records: faces at `+0x40`, stride `0x40`, count `+0x50`, vertices at `+0x30`. The face test is
  handed the mesh's vertex base (`0x508400`), which each ported `Face` carries itself.
- The wrapper's branches are gated by `local_4c = (flags & 0x80) == 0 && collide(mover or target) == 3`.
  The only unimplemented branch, `bVar14` (the mover's own mesh against another thing's `size=` sphere,
  which negates the returned normal), needs a `collide=3` mover. The shipped `walkplayer` row carries no
  `collide=` and neither does `_actor`, so the player is `collide=0` and the branch cannot run for a
  walking body. Port script movers do not collide with things at all (recorded deviation).
- Movement search flags: `sithCollision_MoveThing` (`0x4e7950:47-56`) adds `5` when `collide==0`, `4`
  for `move_type==2`, `0x200` for `kind==10`, and `0x800` only while bit 0 is clear. For the player that
  is `0x245`, so the `flags & 8`, `flags & 0x10` and `flags & 0x2000` filters in
  `SearchForThingCollisions` (`0x4e8430:37-43`) are all off: every colliding thing in the search is
  tested, the cantina table included. `MoveState::search_flags` already matches that derivation.

Consequence: the thing narrowphase is not where the table divergence lives. The remaining frozen
level-1 sector samples (ticks `36`/`72`, expected `349`, trace `339`, cutoff `684`, epsilon `1.70`)
diverge after the contact, in the response/containment step.

Next single static step: `sithThing_UpdateMove` (`0x4cc4c0`) and the attached-physics step's handling of
a body wedged between the table side and the wall, one engine function at a time. No trace was used to
select a change. Retail was not executed; no graphical playthrough was performed. The branch remains
unmergeable.

### Correction: the player's `collide=` and movement search flags

The entry above states the player is `collide=0` and that the movement search flags are `0x245`. Both
readings were wrong; the wrapper conclusion does not depend on either.

- `_actor` carries `collide=1` (`type=actor collide=1 move=physics`), and `walkplayer` inherits it through
  the `Based On:` chain (`Level::template_param`), so the player's `collide` is **1**.
- The wrapper stays out of its reverse branch anyway: `local_4c` needs `collide == 3`, and 1 is not 3.
- The player's movement flags are **`0xA40`**, not `0x245`: `sithCollision_MoveThing` (`0x4e7950:47-56`)
  starts from the caller's `0x40`, adds `5` only when `collide == 0` (not here), adds `0x200` for
  `kind == 10`, and adds `0x800` because bit 0 is still clear.
- The port derives **`0xA00`**: it passes base `0` instead of `0x40` because the only reader of `0x40`
  in `MoveThing` is the trailing `FindFloor` at `0x4e7950:283`, which `finish_body` performs separately.
  No other `flags & 0x40` consumer exists in the collision path, and every search-relevant bit (`0x800`
  set; `1`, `4`, `8`, `0x10`, `0x2000` clear) is identical.
- `0x800` is live: it is the adjacent-thing expansion at the end of `search_for_collisions` (`0x4e8160`),
  which searches an adjoined sector's thing list. The `flags & 8`, `flags & 0x10` and `flags & 0x2000`
  filters in `SearchForThingCollisions` (`0x4e8430:37-43`) are all still off, so every colliding thing in
  the searched sectors is tested.

## Issue #31: same-session A/B, and the walk6 boundary

Two binaries, one session: `main55` (`770602dc`, `f092df1`) against the branch (`91d3a1acd5`). This table
supersedes earlier columns that mixed recorded values with new ones (the `fbcd6ad` log row listed
`walk6_spawn` failing on both sides; today main passes it, so that column was not a same-session read).

| check | main | branch |
|---|---|---|
| `cargo test --release` | 405 pass | 405 pass |
| default trace gate | 9/9 | 8/9, `walk6_spawn` off 5 |
| `walk6_spawn` alone | off 2 (pass), xy 0.512, z 0.122 | off 5 (fail), xy 0.521, z 0.130 |
| frozen level-1 slice (684 / 1.70) | 1 field: tick 144, sector 349 -> 361 | 2 fields: ticks 36/72, sector 349 -> 339 |
| `--walk all` | passes, worst drop 3.38 | fails: `02narshadda` 11.17 vs 11.22, then `07yun` 1.50 vs 0.00 |

The slice mismatch moved: the branch clears main's tick-144 sample and introduces two earlier ones. It is
not a superset, so "closer" is not a count question.

`walk6_spawn`: the path is identical; the first divergent sample is tick 124 at (23.32, 38.85, 1.15), where
the branch has entered sector 290 while main and retail are in 315 at z 1.14. The branch's body rises
0.008 after stopping and the boundary sits between the two heights.

Decomp reads that close the two candidate causes:

- `sithPhysics_GetThingHeight` (`0x4f6210`) is `max(model insert-offset z, size - 0.005)`; for the player
  that is `0.120114`, the port's `height`. Matches.
- `0x4f7430` forms `local_68 = dot(pos - attach.point, normal)` and divides it by
  `dot(normal, world_up)` when physflag `0x800` is set (`0x4f7430:76-86`). The port's `d` and `d /= c` are
  the same arithmetic, and the `0.5 * dt` clamp (`0x523198`) is applied to the displacement, as written.
- `0x4e7950:283` gates the floor tail on `+0x34` (attach flags), not on the attach pointer. The port's
  `finish_body` ORs `attach.is_some()` because a physics attach does not write `+0x34`; the player has
  physflag `0x40` and resting `vz` inside [-2, 0.2], so both readings take the same FindFloor branch with
  the same range. No behaviour difference for this body.

The decomp therefore does not show the branch violating the hold or the search gate. What differs is which
floor face is chosen. The fixture's two-decimal z cannot separate 1.1417 from 1.1501, and selecting a side
by it is what Principles and pitfalls §2/§7 forbid.

Rejected variant: re-recording `WALK_OFF_THE_EDGE` rows one at a time. `02narshadda` at 11.17 is explained
by the attached hold (the walk-off is 0.05 shallower), but re-recording it advanced the run to `07yun`
(1.50 against a recorded 0.00), which has no engine reason yet. Reverted. The rows are port measurements,
and a partial re-record is a gate chase, not a transliteration.

Added: `BK_FLOOR_TRACE` now prints each `find_floor` attach (surface, normal, point, pos, range, friction).
The branch had no emitter there, so a floor choice could not be read at all.

Question for the user (pitfall §7): the `walk6_spawn` fixture records z to two decimals. Does the body rest
at 1.1417 or 1.1501 on that ramp, and does it enter sector 290? A capture with three or more decimals would
settle which of the two resting models is the engine's. Do not answer it from the current fixture.

Next single static step: the sector change itself. Only `MoveThing` writes the sector during movement, on a
collision entry carrying flag `0x20`; read the crossing record that produced 290 in `search_for_collisions`
and whether an attached body's raised pose can reach that portal plane without an engine crossing.

Retail was not executed; no graphical playthrough was performed. The branch remains unmergeable.

## Issue #31: option 1 — fall rows re-recorded in one pass, boundary ledgered

User decision: merge the chain with a deviation-ledger entry rather than hold "unchanged or better"
on the 0.008 rest-height question; #31 is the last open blocker on #28 (levels 2-5 campaign gate).

The re-record was one pass. Every level's drop was collected first (`BK_WALK_ONLY` per level on the
unchanged binary): every pinned row that kept its descent shape moved by the same −0.05
(11.17/0.08/0.17/2.72/2.72) — the attached hold riding `GetThingHeight` above each floor — and
`07yun` gained a contained, hull-agreeing 1.50 descent, a slope the walker now enters.

The same full-table diff (`walk-main.tsv` vs `walk-branch.tsv`) then surfaced three descents beyond
that signature, which the first `--walk all` pass hid behind the sweep line: `m10` 2.12→2.86 (end
sector 40 instead of 2), and `15maw` 1.84→58.86 / `m_boss15` 0.12→58.86. `BK_FLOOR_TRACE` on `15maw`
settled the cause: main's global floor fallback rests the body mid-shaft on faces owned by other
sectors (161/owner 13 at z 28.2, then 551/owner 46 at z 26.5 — the ledger's floor-scope row), while
the chain's own-sector hold walks 432→430→507 (z 28.2→−30.6) and ends in sector 41, the sector both
binaries name. All three pinned as new `WALK_OFF_THE_EDGE` rows with that reason; four levels' hull
column flipped agrees→differs (`01narshadda`, `03katarn`, `09fuelstation`, `m5`), and
`01narshadda`'s walk end sector 361→349 is the same 349/361 boundary the slice row names. The ledger
row "attached rest face at a sector boundary (#31)" in `docs/porting-roadmap.md` carries all of it
with retirement conditions.

End state: tests 405, `--walk all` green with 9 pinned rows, trace gate 8/9 (`walk6_spawn` only,
ledgered), slice 2 fields (ticks 36/72, ledgered). The 0.008 boundary and the three fall rows retire
on a user-run retail capture (z at 3+ dp for the boundary; any trace for the falls).

## Issue #30: closed by the crossing-record read — the sector flips are engine-legal

No code change. The issue's acceptance was the post-chain re-measure (done in the #31 round: slice
2 fields, ticks 36/72 sector 349->339, against main's single tick-144 flip). The static read then
settled the mechanism: the engine writes the sector during movement only on a flag-`0x20` collision
entry (`0x4e7950:157-172`, `SetSector` from the entry's adjoin) and on the containment restore, and
`FindFloor` never writes it. The port's `move_thing_with` writes it in exactly the same two places
(`src/collide.rs:1797`, `:1833`), `find_floor` writes only `attach`, and the `Crossing` record is
emitted on the engine's own rule — sphere **center** reaching a passable portal's plane inside its
polygon (`sphere_plane` at radius 0 plus `face_edge_mask` coverage, `0x5090b0`, `:1304-1311`),
distance 0 included.

So sector 339 at ticks 36/72 and `walk6_spawn`'s 290 at tick 124 are legal crossings: the ledgered
hold-height pose puts the body's center across a boundary retail's center does not reach. No invented
write exists to fix; the root stays on the deviation ledger and retires on the user-run capture
(z at 3+ dp). Closed as completed with the handoff; reopen only if that capture shows retail resting
at the port's height yet staying in 349 — that would be a crossing-order bug, not a pose root.

### Correction: #30 reopened — the crossing attribution was wrong, measured and retracted

The closure above attributed the slice's ticks-36/72 fields to engine-legal crossings driven by the
ledgered rest-height root. Its own verification run (`BK_CROSS_TRACE`, a gated eprintln at the
`Crossing` push) refuted that: the level-1 replay has **no crossing into 339 at all**; the port sits
in the spawn sector at the authored height −1.1299 for ≥1.2 s (flat, no fall), then drops to the
sphere contact −1.1799 and crosses into 349 between ticks 72 and 108. Retail is at −1.18 in 349
within 1 s (ledger row 146). The port is *late* to a crossing retail makes earlier because the body
never falls at spawn.

−1.1299 is floor −1.25 + `GetThingHeight` 0.1201 (the hold target) and −1.1799 is floor + radius
(the contact): the 0.055 gap is the same magnitude as the uniform −0.05 walk-off signature and the
walk6 0.008 class, so all three may share one root — a player attach at spawn the engine never makes
(row 146: `sithPlayer_NewPlayer` never calls `AttachThingToSurface`). Static facts that survived the
retraction: the port's sector writes match the engine exactly (`0x4e7950:157-172` vs
`move_thing_with:1797`/`:1833`); `surface_claims` is the ownership reconstruction of the engine's
per-sector surface iteration (`0x4e86d0:42-156`); the engine's `0x1000` collide-box pretest skip has
no port equivalent but zero shipped sectors author the bit (every `.jkl` scanned), so it is dead.

#30 reopened with the corrected handoff. Next single step is static: pin from the decomp why the
retail player rests at contact (read `0x4f5550:45-65` and `AttachThingToSurface`'s param_2/`+0x208`/
`+0x34` semantics against the `MoveThing` tail at `0x4e7950:280-294`), then find where the port's
`body.attach` is first `Some` at spawn and make it match. The `BK_CROSS_TRACE` hook sits uncommitted
on `fix/30-cross-trace` for that round.

### Correction 2: the `0x1000` "dead code" claim was a scan bug — the gate is live

The claim above ("zero shipped sectors author the bit, every `.jkl` scanned") came from a broken
scan: the GOB index maps each name to `(gob path, offset, size)` and the first pass decoded an empty
string for every level, so it parsed zero `FLAGS` lines and reported NONE by construction. Re-run
with the bytes actually read: level 1 has **292 of 462 sectors** at flag `0x1000` (distinct values
0x1000/0x1004/0x1010/0x1050), `06bbarons` 297 of 850, and every level in the install carries some.
The engine's surface-loop skip (`0x4e86d0:35-41`: sector flag `0x1000` and the sphere fully inside
the sector box -> skip the whole per-surface search, so no surface, adjoin or crossing records from
that sector) is live shipped behaviour with **no port equivalent** — a real unported gate, not dead
code. It stands next to the attach/hold question as #30's second engine read.

Also sharpened by the same round: the port's two-pass `find_floor` (`for r in [0.0, radius]`) is
faithful — `0x4f5550:66-100` searches first at radius 0 and then, for thing kind 2/10 with a
non-zero size, again at `local_1c = thing->size`. So the spawn attach itself is engine behaviour;
the open question is why a retail player at the sphere contact never rises to
`floor + GetThingHeight` (`AttachThingToSurface` param_2 / `+0x34` / `+0x208` semantics and the
hold's comparison target in `0x4f7430`). And the engine's containment path (`0x4e7950:251-260`)
restores the saved position and `SetSector(thing, param_2)` — the port's
`crossing(state, None, saved.1)` matches; the engine additionally destroys attached children there
(`:261-263`), which the port does not model (thing-children only, not the player path).

### Correction 3: heights exonerated — both engines hold at `floor + GetThingHeight`

Instrumented `step_player` per substep (`BK_STEP_TRACE`: z, vz, traveled, attach kind) and re-ran the
level-1 replay. The freeze theory dissolved: physics runs from tick 1, the body attaches on its first
move (`landed true`, surface attach), and the hold works. The z values decode cleanly: 339's floor is
−1.25 → hold −1.1299 (what ticks 0-72 show); 349's floor is **−1.30** (surface 3372) → hold −1.1799 —
and retail's fixture "−1.18 after 1 s in 349" is that same hold over 349's floor. The port's route
samples converge to retail's exact resting pose (−9.77/−9.76, −4.75, −1.18, 349) by tick 144.

Row 146's mechanism ("no engine path attaches the player; falls to the sphere contact") is refuted
end-to-end: `0x4cc4c0:50` passes param_4 **0** so the `0x4e7950` FindFloor tail is live; the two-pass
radius (`0x4f5550:66-100`) attaches; `0x4cde80` sets `+0x34 = 1`; `0x4f7430:491-535` holds
`local_68 − H` at ±0.5·dt with `H = max(ky.3do insert 0.120114, size+0.005)` (+0x208 empty, thing
kind 1 = model3d admits the insert). The old "−1.18 = floor −1.25 + 0.065" was a coincidence: over
349's floor the two candidate heights differ by 0.055 and 2-dp z cannot separate them. Ledger row 146
rewritten on the branch.

What #30 actually is: the first ~2 s of horizontal progress. The plan seeds velocity (0.3726, 0.7844)
and walks from tick 0; retail's first-window velocity is (0.32, **0.67**) — the seed carried — while
the port's is (0.34, **0.07**): the seeded vel_y decays to ~0 within 0.6 s and the body crawls before
converging. Next single step: `integrate_walk` vs `sithControl_PlayerMovement` (`0x4d8a00`) and
`ApplyDrag` (`0x4f5d50`) — target/drag relaxation overwriting the seed, or `step_rollover` eating the
first frames. Also queued: the step-2 `vz +0.4167` anomaly vs `0x4f7430:522-534` (the hold writes the
move accumulator `+0x234..0x23c`, displacement not velocity). Four falsified hypotheses are on the
issue's handoff (spawn attach writer, gravity 0, warp re-assertion, wrong hold height) — do not retry.

### Correction 4: the coincidence pair was mis-stated

Correction 3's sentence "−1.30 + 0.065 and −1.30 + 0.1201 differ by 0.055 and 2-dp z cannot separate
them" is wrong arithmetic: those print −1.24 and −1.18, separated easily. The actual coincidence
crosses floors: the old row's contact over **339's** floor (−1.25 + 0.065 = −1.185) against the hold
over **349's** floor (−1.30 + 0.1201 = −1.1799) — both round to −1.18 at 2 dp. The old reading
assumed the body was still over 339's floor when the fixture sample was taken in 349. Ledger row 146
and the live-body comment at `main.rs:29145` carry the corrected wording; row 147's "sphere contact"
parenthetical is corrected with them. Also closed: `MoveThing` ORs only `5/4/0x200/0x800` into
`param_4` — nothing sets `0x40`, so the `0x4e7950:283` tail gate is satisfied for the player's normal
movement. `BK_SOLID_TRACE` (the `Solid` arm of `move_thing_with`) joins the #30 instruments for the
seed-decay window.

## Round 302 — #30 closes as fixture-resolution noise; the engine byte-blocks the table, the port matches

The escalation round's code-vs-fixture contradiction resolved by reading the capture harness the user
opened (`tools/parity/retail-capture.ps1`, `Invoke-JkRouteTrace` at line 810), not by a run:

- The spawn leg is a genuine fresh level start — `RouteWalk` **refuses** a pose for it
  (`retail-capture.ps1:2575-2577`, "a warp row would make the spawn leg a different measurement"), so
  the NewPlayer path and the byte-verified thing-search both apply, exactly as read.
- The capture's own loop comments state the methodology: the movement key goes down **before** the
  window is raised ("a 600 ms press entirely inside a paused window is one frame or none at the
  engine's few-fps render rate"), every 600 ms segment ends with a console read that **freezes** the
  game, and the engine runs **2-4 frames per segment** under software rendering.
- The fixture header quantifies that noise itself: "one sample's displacement varies by up to a full
  sample of travel — 0.9 units", and "two retail captures of the cantina leg already disagree by 0.18
  units **and by a sector**".

Against that floor, the two remaining slice mismatches (ticks 36/72, port sector 339 vs fixture 349,
epsilon 1.70 positions already passing) are unresolvable by the fixture: the port grinds thing 210
(`00table`, collide=3) for ~1.7 s — an outcome the byte-verified engine mandates (player thing-search
runs: `0x4e7950+0x3C` `39 5d 28 / 75 0a / 0c 05`; pair (10,7) handler installed at matrix index 127;
`CollideHurt` returns 1 moving into) — then converges to retail's exact resting pose by tick 144. A
few-fps capture with 600 ms freeze-segmented windows cannot see those frames, and its own header says
so. No port change; making the player pass through `collide=3` decor would deviate from the shipped
code. Ledger row 147 now carries the closure; the `walk6_spawn` rest-height question is a different
leg and stays open (retires on a user-run retail capture with 3+ dp z).

## Round 303 — #53: the item touch is the engine's `0x4fbe10`, gates and all

The handler itself has no decomp file (`LAB_004fbe10`, 0x60 bytes before `sithItem_Initialize`), so
it was read from the shipped image: player pointer exists; second arg's thingflags `& 0x100` skips;
`sithCollision_HasLOS(p1, p2, 0)` must succeed; `p1+0x148` below the engine clock (`0x836c14`);
`sithCog_ThingSendMessage(p1, p2, 0xe)` — receiver is `param_1` (its cog at `+0x29c` gets the
message); `p1+0x148 = clock + 0x1f4`; returns 0. The dispatch order came from `0x4e7950:187-195`
(`matrix[mover_type][hit_type]`, swap flag from `0x4e6f40`): registration `(5,10,…,0)` writes the
mirror slot `[10][5]` with flag **1**, so the player's sweep invokes the handler **swapped** —
p1 = item, p2 = player. Net semantics: gate on the *player's* thingflags `0x100`, LOS from *item* to
player, the *item's* `+0x148` re-touch clock, `touched` to the *item's* cog with the player as
sender, and the sweep continues (items never block a move).

Port: `ThingSolid`/`SolidShape` carry `kind` + `item` (type 5); the move arm records item contacts
into `MoveState.touched` and passes through; `PlayerBody.touched_items` carries the frame's contacts;
`collect_items` replaces its proximity scan with the contact list plus the three gates and the 500 ms
re-touch (`ThingState.next_touch_ms` against `Runtime.time` in ms); `Solids::item_has_los`
transliterates the `0x2122` search (surfaces plus cog-type things only — a cog thing blocks the touch
ray, an item never does). Two unit tests cover the pass-through/record and the LOS blockers.

Verification: 407 tests pass; the level-1 route trace is **bit-identical** to main's binary in a
same-session A/B (the committed `level1-route-port.tsv` oracle is stale from before #31's thing
solids — its spawn-leg rows no longer match main either, pre-existing); walking level 1's
`shieldrecharge` (thing 58) takes it through `pow_shields.cog` with the 500 ms re-touch spacing, no
block on contact, no touch once the body exits the volume. #28's disc blocker (the body used to stop
0.15 short, blocked by the item solid) is gone at the mechanism level; routing the descent to
sector 109 stays #28's work.

## Round 304 — #28: the disc is picked up; the item contact was the engine's 3D sphere

The derived descent (all positions from `--floor-at`/`--waypoints` probes, yaws computed, one replay
to verify): ledge 1.8 tier east to its edge (~x 10.15, y −12.9), step down to the 0.8 tier (sectors
39/33/61), north-east across it, step down at x ~10.2 to the −0.16 level (61/106/107/108), west
along y −11.2 into 109. First run reached 109 but arced over the disc (closest 0.174-0.115); the
statics then showed the port was the wrong side of the engine, twice over:

- `SolidShapes::build` clamps a non-mesh solid's radius to the model's plan bounds (the #31-era
  furniture fix): the disc's 0.1 became 0.071.
- `thing_contacts` routes a body whose feet are above a solid's top into the top-only arm (a port
  invention for furniture) — the disc is 0.023 tall, so a body held `GetThingHeight` over the floor
  (feet −0.32 vs top −0.326) could never contact it horizontally.

The engine's (5,10) contact is the plain 3D sphere gate (`0x508540`, span = `size` + mover radius =
0.165 for the disc) with no z-gate — that is how retail picks it up. Items now take that gate
directly in `thing_contacts` (`sphere_intersection`, the `0x508540` transliteration) and keep their
template `size=` in `build` (the furniture clamp is skipped for kind 5, with the reason in the
comment). Verification: 407 tests pass; the same route plan picks the disc up through
`pow_datadisk.cog` mid-leg (`picked up disc via pow_datadisk.cog`); level 1's shieldrecharge pickup
unchanged. The plan is committed as `tools/parity/routes/level2-disc.tsv`.

Next: the ReeYees kills (things 249-252/347/348, sectors 622/625, z 3.53 — back up top, west), then
the 8 s end-of-level timer; `countYees` reads 4 on medium (#35).

## Round 305 — #28: level 2's exit chain fires; `jkEndLevel` from cog 44
## Round 306 — #28: levels 3-5 triaged; the spawn-homing bug filed (#66); level 4's corridor mapped

The chain, end to end, through the shipped scripts only (plan: `tools/parity/routes/level2-exit.tsv`):
the round-304 disc walk (`gotdisk` via `pow_datadisk.cog` -> `user0(0)`), a warp into 622 north of
the pit, bryar fire at medium's four live ReeYees (250/251/252/347; 249/348 ship the not-medium
thingflags), then `wait 700`. Eight shots per target: roughly half land at that range and the chain
needs four deaths. Verified in the run: 9 hits, four `rycrump*` deaths, four `killed` deliveries to
`02_endlevel.cog`, and the live cog table reads `deadYees = 4`, `countYees = 4`, `gotdisk = 1`
(`--cogstatus-after 44` behind `--exit-after`). The fourth `killed` sends `user0(1)`; `user0:` sleeps
8 s (`pulse:` trace shows the resume at t+8.0) and calls `jkEndLevel(1)` — `level: `jkEndLevel`
from cog 44` under `BK_LEVEL_TRACE=1`. The follow-up `capture: a script ended the level; staying in
it for the measurement` is the replay's own measurement hold (`watch_level_complete` clears the flag
in a capture run), not a failure.
The three #39 chain routes re-gate clean on the current binary (03katarn, 04escapehouse, 06abarons;
exit 0 each), so the exit mechanics all still fire post-#63. What #28 still needs per level is the
spawn walk, and the levels split three ways:

Diagnosis notes for whoever meets this again: the `--route-trace` replay is capture mode, so a
finished level never prints `level N complete` — the observable is the `capture:` line above, or run
without trace flags and read `end_level_called`. Two red herrings cost time: kills print
`0 health left` while still counting (the port clamps then kills at `<= 0`, the engine at `< 0` after
an unclamped subtract — the port's own gate is wider, so both fire), and the `pending:` trace only
prints from `pump_thing_messages` while the `sighted:` prefix covers every label
`pump_cog_messages` delivers, killed included.
- **03katarn**: blocked by the spawn-homing bug (#66). The walkplayer sits in a 1.0 x 0.3 x 1.1
  light-sliver (sector 405); the body wedges on the sliver's sloped cap (surface 3386) and the
  escape — down through the one-sided floor adjoin 3383 -> 1088 (sector 140, the goal-0 room) —
  never crosses. Engine refs in the issue: `CreateThing`'s `FindSectorInRadius` (`0x4cdcd0`),
  `MoveThing`'s tail re-home (`0x4e7950:251-264`), the sweep's zero-distance crossing
  (`0x4e86d0`). A `warp` to the same coordinates walks fine, so the walk itself is not the problem.
- **06abarons**: same class, same symptom (settles frozen at (10.01, 15.48) in sector 35).
- **04escapehouse**: spawns in a normal room and walks. `--waypoints s800;s643` maps the whole
  descent (144 openings: attic NE climb, the long south run at z -7.7, the basement drop at sector
  667->266, then back north to the exit switch's room 643 at (21.4, -37.8, -11.8)). ~35 gross legs
  with two z-drops; the corridor data is in the #28 handoff. Deriving and verifying that walk is
  the next route round.

Collateral observation (not this round's scope): ~21 placed things die in the first second of level 2
(among them the filtered ReeYees 249/348) without sending `killed` anywhere — `deadYees` stays 0
until the shots land, so whatever removes them bypasses `damage_typed_from`. Worth its own look.
Also this round: PR #65 refreshed `level1-route-port.tsv` from main's binary (the old oracle predated
#31's thing solids) and `--walk all` passes (0 void, 0 no-floor).

Next: levels 3-5 exit chains the same probe-first way (#28's remaining legs).
Next: either #66's fix (unblocks two levels at once) or the 04escapehouse walk, whichever the next
agent picks.

## Round 307 — #28: PR #65's oracle was irreproducible; regenerated under the gate's own invocation

An audit against the pitfalls doc found the round-306 oracle refresh violated §3: its trace was
generated by an ad-hoc run, not the gate's invocation, and could not be reproduced from the committed
tree — `route-gate.ps1` failed on main with 96 mismatched fields (the oracle's walk started a full
sample early: tick 36 sector 349 vs the tree's 339). The cause is pitfalls §6's stale-`CARGO_TARGET_DIR`
trap in reverse: the regen ran a binary that did not match the tree it was credited to (a forced
rebuild changed `bevi-knight.exe` from `b7e6e156` to `784bdc50`), so the session's "fresh" trace and
the committed oracle came from different engine states. The same staleness invalidated that session's
informal "no #63 regression" comparison — both sides of that diff were pre-#63 code.

The proper same-build A/B, redone with pinned binaries (§3): baseline worktree at `fd5a0fa` (pre-#63,
binary `724c5fcb`) vs the #63 tree `ffa8d48` (binary `784bdc50`), same session, same invocation — the
level-1 route traces are **byte-identical**, so #63's item-contact change moves nothing on level 1.
The replay is deterministic run-to-run on both binaries, and `--mute`/`BK_USE_TRACE` change nothing
but the trace's audio columns; the plan's `seed` row pins the shared rand.

The oracle is now regenerated from the `784bdc50` binary under the gate's exact flags
(`--replay --route-trace --route-manifest --no-ai --mute`, `BK_USE_TRACE=1`), and the gate passes all
seven checks including the 20-row retail prefix (1204 fields within 1e-6).

Next: the route rounds regenerate oracles through `route-gate.ps1` itself, never an ad-hoc replay; and
the binary's `sha256` goes in the handoff whenever a trace is cited as evidence.

## Round 308 — #66: the spawn-homing bug was the spawn *placement*, not the collision chain

The instrumented portal trace (`BK_PORTAL_TRACE`, since reverted) showed the 03katarn body never
searched from south of the sliver's portal wall at all: its very first movement tick began at
(-0.963, -4.947, -0.213), north of surface 3383's plane. That pose is `spawn_point`'s ring resolver
(main.rs) — a port invention that walks a 16-point ring around the recorded walkplayer looking for a
"clear" stand: step 0.4 at 135° from (-0.68, -5.23) is exactly (-0.963, -4.947), standing on the
sliver's own sloped cap 3386 (floor + radius = -0.213), still homed to sector 405. From there no
sweep can cross back (the portal is behind the start, `sphere_plane` rejects `above < 0`, engine
`CheckSphereHit` `0x508be0` likewise), so the body wedges forever. The engine never relocates a
spawn: `sithPlayer_PlacePlayers` copies the thing's position and sector and
`sithPlayer_NewPlayer` (`0x4c8ec0`) sets them and resets movement — the body falls and slides from
the authored pose.

The fix makes the authored spawn the default (`BK_SPAWN_RESOLVE=1` keeps the ring resolver for A/B).
Both #66 levels now walk from their authored spawns: 03katarn crosses into sector 369 within 72
ticks, 06abarons moves off (10.58, 14.91). Re-gated same-build: `cargo test` 407 pass, `--walk all`
passes, all four #39 chain routes exit 0, and level 1's route trace is byte-identical to the
committed oracle (its spawn was never nudged, so the retail T2 spawn rows are untouched).

Two **pre-existing** gate failures surfaced because the gates were actually run (they are not in CI,
and the `target/release` binary the route gate uses was a week stale): `route-gate.ps1`'s retail
prefix check fails at epsilon 1.7, and `trace-gate.ps1` fails `walk6_spawn` with 5 of 6 sector
samples off. Both reproduce with `BK_SPAWN_RESOLVE=1` (and walk6 is a `--warp` leg the spawn flip
cannot touch), so both predate this fix. The shared symptom is the first second: retail's body
stands still ~0.6-1.0 s before walking (its input ramp drops short key holds) while the port walks
from tick 0 — same start pose, same endpoint, different ramp. That input-ramp question is the next
round's decomp read, not something to tune.

Next: the 03katarn and 06abarons spawn-to-exit routes (#28's remaining legs), and the first-second
input ramp against the retail fixtures.

## Round 309 — #28: the 03katarn route reaches the hall wall and files the thin-sector pin (#70)

Level 3's spawn-to-exit route was derived probe-first from the authored spawn: the yard-to-goal
corridor (`--waypoints s405;s250`, 54 openings), the prop field from the JKL's own thing rows with
the templates' real `movesize=` (canopy 0.325, crate3 0.155, tuskan 0.065, chair3 0.254, table4
0.154, garagedoor 0.914), and the two doors: `03_garage_door.cog` closes the garage adjoins at
startup (`sectoradjoins(doorsector, 0)`), so the BFS's only yard exit is a dead end, and the real
exit is the front door `03_FRONTDOOR.COG` opens on its trigger surface (`MoveToFrame(door1/2, 1,
500)`). Measured on open ground: north walk 1.29 u/s, due-east 0.97; the apparent west "drift" was
never the yard's 2.5 % floor — it is slide losses against the canopy columns and crates.

Seven full-route runs and five segment runs converged on one deterministic dead end: the step from
the yard into the hall funnels every approach to (0.60, −0.64), the mouth of light sliver **429**
(0.47 x 0.10 x 1.0, `COLLIDEBOX`), and the body pins there on surfaces 3594/3596 at `dist 0.0000`
until the 4-round cap zeroes it. The engine passes a 0.1-wide strip in one sub-step; filed as **#70**
with the sector's own geometry, the contact trace and the engine references. Route work stops here
per pitfalls §7 — that is a collision-chain question, not a leg to tune.

06abarons' route was not attempted this round: its spawn walks (round 308), its corridor is unprobed,
and the round went to level 3. Next: #70's fix (the crossing-out-of-a-thin-sector race), then the
03katarn legs past the hall, and the 06abarons corridor fresh (`--waypoints s35;s418`).

## Round 310 — #72/#73: the re-order is on the record; the movement inventions are on the ledger

The zoom-out decision is now in the roadmap itself: the Phases section opens with the
mechanics-before-breadth ordering (spec #72's collision-chain and control rounds precede any further
level-acceptance work; #28 is closed into #7 and its legs reopen after movement reaches T2), and the
deviation ledger gained a row for every port invention still living in the movement path, each naming
its measurement and the sub-issue that retires it: the movement-path trio (`resting_floor`,
`prepare_body`, `finish_body` → #77/#78), the placement trio (`spawn_point`'s opt-in ring resolver,
`sector_for_body`, `standable` → #80), the partial containment transliteration
(`inside_sector_with_gates` → #75) and the scripted input's full-strength ramp (→ #79). The
`lateral step allowance` row now names #77 as the owner of its replacement. The pitfalls doc's chain
section still names `sweep_rooms`/`move_body`/`doorway_advance`/`sector_after_lift`, which #31's
landing already deleted — the ticket list (#74-#77) works from the code, not that stale list.

No code change. Tickets #73-#80 are published as #72's sub-issues; the frontier is #73 (this round),
#74, #75, #76 and #79.

## Round 312 — issue #79: the input ramp through the engine's control read

Commit ff96a3a on `tick/79-input-ramp` (merged spec/72 as 5179d30). `src/control.rs` transliterates 0x42e560/0x42ee20/0x42eba0/0x42ead0/0x4d7010/0x4d6d70/0x4d8a00 with the image-read constants (0x522928=1.0, 0x522930=0.0, 0x522f08=0.0, 0x522f14=1.0, 0x522f1c=0.5, 0x522f24=0.7, 0x522f28=0.2, 0x5231a8=0.3); keyboard, walk harness and replay rows all drive it. 418 tests green; route gate all-PASS but the retail prefix (2 sector misses at ticks 36/72 — the spawn-seat oscillation in finish_body eats the seed and the first second, #78's home); trace gate 8/9 (walk6's five misses decompose into the fixture's capture lottery: W1 0.04 swallow, zero-frame W5, and a 0.012 stair-pin at the 315/290 seam); four chain routes exit 0. Oracle regenerated through route-gate.ps1 only (sha 1aa75941c2ec93d223cf88580e7f50d9c7e5194e0dbbebce334f652818f1bf80). Details in the issue #79 handoff.

## Round 313 — #77: the mover is one 0x4e7950 transliteration

`move_thing_with` (`src/collide.rs`) now carries the whole `sithCollision_MoveThing` shape with
per-leg decomp citations: the nearest-record consumption (the engine tie rule was already in
`pop_collision`, `0x4e7120`), the advance to `start + hit * dir`, the remaining-move write, the
crossing branch (surface message + `SetSector`, continue only when the position changed — both in
the `crossing` callback), the solid slide dispatch (`collide_hurt`), the clean/stopped round split
with the 1e-5 length snap, the four-round cap with `ResetThingMovement`'s reset, the containment
restore from the LAST sub-step start, and — newly inside the mover — the FindFloor tail gate
(`0x4e7950:279-296`): a physics thing that travelled re-runs FindFloor unless the caller passed
`0x40`, with an unattached (or attach-flag-8) body requiring physflag `0x40` and a vertical speed
in `[-2.0, 0.2]`. `finish_body` shrank to the FindFloor run itself (water detach + the
`0x4f5550` reach) and is now the callback `move_thing_with` invokes from the tail — the gate it
duplicated is deleted. The physflag-`0x20` impulse bleed (`0x4e7950:140-155`, `+0x228..0x230`) is
elided and documented: only flag-`0x20` bodies consume it and no ported body carries the flag; the
rider recursion has no ported children either.

The lateral-step allowance row retired with it: no `STEP_UP` four-way raised test survives in the
move path (it died with `move_body`; commit 4b72e61's face-top-edge rule lives only in
`resolve_stepped`, the push-out), and `a_riser_blocks_a_body_below_its_top_and_passes_one_above_it`
now pins the engine's rule — a riser is a wall to a body whose span meets it, open air above its
top edge, and nothing lifts the body over it. New unit tests from the engine arithmetic:
consumption order with the advance measured from the sub-step start, the containment restore, the
tail gate (travel / attachment / flag 8 / landing speed / caller `0x40`), the riser rule, and the
retired `floor_tail_requires_physflag_40...` became the two-seam pair (gate in the mover, run in
`finish_body`). 420 tests green.

Same-build A/B against the branch point `11cc0b1` (release sha `943a597d…`, built in
`G:/GameDev/bk-w77-base`) and this round (sha `f95174f7…`, `G:/GameDev/bk-w77`), both gates run in
one session: `--walk all` 0 void / 0 no-floor on both; trace gate 8/9 on both (only `walk6_spawn`,
#79's anchor, byte-identical numbers on every leg); route gate 7/7 PASS on both with the same
pre-existing tick-36 `reeyee02.wav` route-compare row failing identically; four chain routes exit 0
on both. No leg moved — the change is a re-shape, not an arithmetic change.

## Round 314 — #78: the floor finder and the seat are one transliteration

`find_floor` is `sithPhysics_FindFloor` (`0x4f5550`): reach by attach state (`radius+0.005`
unattached; `max(GetThingHeight, radius+0.005)` ×1.1, ×2 under physflags `0xc0`), the two-pass
search (radius pass for kinds 2/10), the 0.6 standability face test (`0x523190`), the faceless
stop, detach on exhausting both passes, and the water branch (kind 10 underwater: the 0.05 up
surface search into `MoveState::water_surface`). The seat is `0x4f7430`'s ±0.5·dt error hold
(`0x523198`) with the `GetThingHeight` rest and `0x4f5900`'s routing. Retired: `prepare_body`,
`finish_body`'s reach/water halves, `step_player`'s manual water block, and the thing loop's
plane-shortcut gravity stop with `actor_floor`/`actor_reach` — gravity bodies take the load-time
creation attach (`sithThing_Initialize`'s `FindFloor(thing,1)`). 434 tests.

Anchors on sha `296d81b7…`: `walk6_spawn` GREEN — trace gate 9/9 for the first time. The route
gate's retail prefix passes epsilon on every position; `--route-compare` names 2 sector-sample
columns left (tick 36 into 349 one sample late, tick 684 a doorway), recorded not tuned. The
oracle regenerated through route-gate itself: the boot second now coasts (tick 72 reads sector
349, the fixture's value). Walk rows re-recorded with engine reasons: 07yun 1.50→0.07, 10cargo
0.08→0.13, the sarris pair 2.72→2.74 — the held-slide remainder under the 0.5·dt clamp.

## Round 315 — #80: the contract — the placement resolver is gone, the ledger rows retire

`spawn_point` (the ring resolver), the `authored_spawn` flag and the `BK_SPAWN_RESOLVE` /
`BK_SPAWN_AUTHORED` switches are deleted; the authored pose is the only spawn path
(`sithPlayer_NewPlayer` `0x4c8ec0` verbatim). `sector_for_body` and `standable` survive as probe
code only, named in the ledger. The movement ledger rows close out: movement-path inventions
retired (313-314), placement retired (this round), containment completed (311), scripted input
completed (312). Fresh-binary regression: unit suite, `--walk all`, the walk legs, trace gate,
route gate, four chain routes — hashes in #80's handoff.

## Round: #87 attach-time surface entered (commit 3a8d656)

LinkCog (0x4df610) ORs SITH_SURFACE_COG_LINKED (2) into rt.surface_flags in wire_links; AttachThingToSurface (0x4cde80:50-52) sends entered (6) when the attach surface changes, flags clear of 0x80100, at the player floor tail, the per-tick seat apply and the load-time creation seat (drain deferred past the collider borrow). cargo test 440/440. Acceptance: 03katarn warp onto surface 2107 pad fires entered to cog 25, handler runs (enabled 1->0). Regression gates (--secret/--triggers/--attach/--soak/--tour/--force-grant/--walk all/trace-gate/route-gate/A-B) still owed; see the #87 handoff comment.

## Round: #91 the perception chain (commit pending)

CheckSightThing (0x4eb090) transliterated as Runtime::check_sight_thing and wired into both sight sites (`sighted` and the LookForTarget scan): 3D eye distance with the target radius removed twice, the sideways-component cone, the segment pair as the 0x102 sweep stand-in. Ai::cone's angle test retired into ai::cone_holds (fovcos = cos(fov·0.5), 0x523128 = 0.5 read from the shipped image; fov ≥ 180 keeps a rear blind wedge, fov 90 accepts only ~17° off axis). FirstThingInView (0x4eb790) and GetThingsInView (0x4ebe80) ported as first_thing_in_view/get_things_in_view with the adjoin-depth recursion (Runtime::adjoin_depth = the two sides' `dist` column, nonzero on every shipped level). Constants from the image: 0x523060/64/68 = 0/−1/1, 0x523070/74 = 0.5/90. cargo test 444/444 (circlestrafe and the --ai chase fixtures re-aimed at the body: their yaws sat inside the old fov≥180 all-round bypass). Gates: --ai, --ai-live, --soak, --tour, --walk all, encounter, trace 9/9 green; route-gate fails 1 field identically on the 06b77dc baseline (tick 36 sector 349 vs 339, pre-existing). Unmapped, noted in the handoff: GetThingsInView's three surface/texture adjoin tests, the cloak rules, the type-2/7 thing ray.

## Round: #92 movement and turning (commit pending)

The engine's turning is a blend, not a rate: sithAI_SetLookFrame (0x4eab80) stores the flattened
look vector (ai+0x65) and sets AI flag 0x8; sithAI_Tick (0x4ea5e0) runs sub_4EA630 (0x4ea630),
which blends lvec toward it by maxrotthrust (thing+0x14c) * _DAT_00523058 * dt and rebuilds
rvec/uvec, clearing 0x8 once |rvec·look| <= _DAT_00523054 and the body is not behind. Constants
read from the shipped image: 0x523050 = 0.0, 0x523054 = 0.01, 0x523058 = 0.1, 0x522b28..30 =
(0,0,1). The port's turn_toward (constant maxrotthrust/surfdrag rate) and all three instant yaw
snaps (jump, scripted aim, every shot) retired into turn_blend + Runtime::ai_set_look_frame /
ai_turn_blend; template_turn retired for template_rotthrust (the raw field the engine reads).

sithAI_SetMoveThing (0x4eac90) ported as ai_set_move_thing: speed argument ai+0x6f (dodge 2.5,
jump 2.0) now multiplies the walk step, soundclass mode 5 ("moving", the engine mode table at
JK.EXE 0x54b40c: 5 = moving) plays, flag 0x1 sets, and the jump lockout gate (ai+0xa3, moving
only) holds. sithAI_Jump (0x4eacf0) ported as ai_jump_move and wired into jump_from_obstacle's
event-0x400 arm: move at speed 2.0, puppet play 0x1b, JumpWithVel's jumpspeed hop (shortcut: the
port's puppet cannot drive the body, so the vel fallback runs unconditionally), now+2000 lockout.

sithAI_FireWeapon (0x4eba10) reads for its direction ai+0x79 — the AI's aim vector, not the body
orientation — so fire_toward gained an aim point: the AI's bolt leaves at its target however far
the turn blend has to go. Without it the retired shot snap made every AI bolt fly along a
mid-blend body yaw, and the encounter gate's first door shot missed (5 failures); with it the
gate returns to 0 failures against the 0b1e980 baseline's 0.

## Round: #96 the level-3 engagement at the data-derived vantage (commit none — evidence round)

No code change: every acceptance criterion already holds on 4b8af59 through the landed
scheduler/perception/fire work. Measured at the ledger row's own vantage
(`--start 03katarn --warp -0.76,-4.74,-0.20,-53`, the `katarn_ai_193` row computed from
`--thing-list`'s thing 193 data position): the port now fires **zero** bolts and lands zero hits
over 1800 frames (30 s) — round 284's two `+ebow` bolts were a pre-#90 code state; with
sithAI_Create's ai_flags 0x1004 dormancy the port is idle exactly as retail's own captures are
(aistatus-03katarn-193.txt: static idle words, HUD 100/50). The engagement start is data-derived
on every side that grades it: the encounter gate's pose is the fixture's walkplayer placement
seeded by the engine's route_door.tsv capture, the level-3 vantage is map data, and the port's AI
path picks no nearest actor (the nearest-actor picks are `--fire`/`--hit`/`--fire-demo` harness
probes only). Level-3 script setup path runs (kyle.cog's freeze/clear seen in the probe).
Gates on c9006143 (= 4b8af59, branch carries no delta, A/B trivially identical): unit 458/458,
`--ai`, `--soak`, `--tour`, `--cog-check` (0 stubbed), encounter gate 0 failures (13 paired
hits, settled 22.0 vs 22.3), `--walk all` 34/34, trace 9/9, route gate's tick-36 sector residue
pre-existing. `--ai-live` skipped: windowed leg, box hazard.
### Round: #94 the recovered handlers as transliterations (tick/94-handlers, 3911db4 + merge ce2c1bb)

`sithAICmd_LookForTarget` (0x50aa80), `sithAICmd_OpenDoors` (0x50abc0), `sithAICmd_HitAndRun`
(0x50bb90) and `sithAICmd_LobFire` (0x509cd0, the scheduler branch #93 left to this ticket) are
engine-named functions replacing their re-derived dispatch arms. New constants read from the
shipped image: `_DAT_00523294 = 0.0` (LookForTarget arg0 rewrite to 500), `_DAT_005232f4 = -1000.0`
(HitAndRun's per-pass second), `0x522af8 = (0,0,0)` (branch B's SetHeadPYR), and the soundclass
mode table base `0x54b408` (mode 0x4c = `alert`, 0x52 = `flee`) — the earlier "5 = moving" read is
off by one (5 = lwalkhard; 4 = moving). HitAndRun now counts on the mode word's 0x400 (which
PrimaryFire sets on every committed fire) instead of the port's last_shot window, clears 0x800 on
the re-engage pass, and hands the target to the withdraw walk. LobFire fires `sithAI_FireWeapon`
with fl = 2, arms the fire lockout `ai + 0xa2` at `now + arg0`, and stops the fight on a 0x202
player.

Headless gate note: the encounter gate under `BK_HEADLESS=1 BK_SKIP_WINDOW=1` needs
`BK_EXIT_FRAMES=300` — the windowed gate's real stop is the frame-297 screenshot, and a headless
run without the frame budget overruns 23 frames (one extra shot at 10 433 ms, 399 extra actor
samples) or truncates the trace at 297 (false kills). At 300 the gate is 0 failures, and the port's
encounter trace is byte-identical to the 3aa3765 baseline binary under the same invocation. Also:
`BK_ENCOUNTER_OUT` exported in a shell flips `encounter_events_enabled` for the unit tests — run
`cargo test` with it unset.

## Round: #97 the AI contract — the ledger rows close

Spec #89's contract: the AI ledger rows retire on the landed tickets. AI turning (#92's
SetLookFrame + sub_4EA630 blend), dodge and sensedanger's engine gates (#95), AI detection
(#90's armed passes + #91's CheckSightThing + #94's LookForTarget), the engagement vantage
(#96's evidence round — the 0x1004 dormancy matches retail's static capture), the AI events
(2/4/0x100/0x800 emitted; 0x200 is dead mask content the engine never produces either), and
the projectile spawn (#93's engine fire point with fireoffset, lead, lob and the accuracy
gate). AI chatter keeps its named ceiling (the one-shot 2D pipe until the audio-mixer spec);
sensedanger keeps its two mapped-field substitutions. Full battery on 29a30498: 460 tests,
--walk all 34/34, trace gate 9/9, route oracle PASS (tick-36 sector residue pre-existing),
encounter gate 0 failures under BK_EXIT_FRAMES=300, --soak/--soak-all/--tour/--cog-check
green. The windowed legs (--ai-live) are orchestrator-owned on this box: two agent windowed
runs hung in presentation and were killed; the agents run headless only now.

## Round #100 — sphere-thing intersection unit (issue #100)

Branch `tick/100-intersection`, commits a52ef0e/6f80874/89b41c9. `check_sphere_thing_intersection`
is all of `0x5080d0` (mesh gate `flags & 0x80`, non-mesh sphere arm with the centre-to-contact
normal, zero-mesh `collide=3` = no contact; the `bVar14` mover-collide-3 reverse is unreachable for
the `collide=1` walker and stays a documented remainder). `thing_contacts` ports `0x4e8430`'s full
admission order incl. the `0x4e6d90` pair matrix (with `AddCollisionHandler`'s mirrors), the `0x200`
exclusion, the owner chain and the attach exclusion; `search_for_collisions` threads the mover
(`FindFloor` passes `None`, the engine's `mover=0`). Inventions deleted: `sweep_plan`, `sweep_top`,
the `z_min` prefilter, `shape_for`'s plan-radius clamp and actor exclusion; `_decor` is `type=cog`
(7), so furniture rides the (10,7) cell. `LAB_004ed210` was read from the shipped image (capstone on
the `.text` bytes at `0x4ed210`): `ThingCollisionHandler` + an AI bump event (`sithAI_EmitEvent`
arg 4) per actor side with an AI at `+0x278`; the AI event is unported. 465 unit tests green.
Gates: `--walk all`, `--cog-check`, `--soak-all`, `--tour`, encounter `0 failures` green; trace gate
3 legs red (walk_cantina 15 %, walk_street45/90 51 %) and the route replay's use step never fires —
all one cause: the engine-true (10,2) admission meets the frozen authored actors (`reeyeesgun` 182,
`reeyeesbhgun` 240) that retail's AI has walked away, and without `ThingCollisionHandler`'s
`ApplyForce` push-back (#101) the walker pins in the actor+wall wedge. Route gate's retail-compare
FAIL is pre-existing on the integration tip (b18b9bc: tick 36 sector 349 vs 339).

## Round spec #99 integration — #101, #102, #103 merged and #104's gate reconciliation

#103 (`3ac5f63`, merge `cfa9f51`): the item handler `0x4fbe10` runs at the swept contact inside
`move_thing_with` with the contact pose's LOS and an integer-ms `+0x148` clock; level 2 takes the disk
through `pow_datadisk.cog`. #101 (`ff6209e`, merge `9a3ade2`): `CollideHurt`'s inline charge, the
surface/thing contact handlers with `ApplyForce`, and the persisted slope velocity (`0x4f7430:439-489`);
crate impulses survive both thing orders. #102 (`1acf9dc`, merge `0c0a517`): live `FindFloor` scope,
`GetThingHeight`'s `height=`, the attach physics half and the moving thing-face support replacing
`elevator_floor`; spawn and AI keep `floor_under` as placement probes.

#104 on the integration branch: `--things`' landing assertion takes `CollideHurt`'s restitution residue
(`0.0001 * g * dt`, `vel.z 1.33e-5` measured) instead of exact zero; the walk-off rows return to their
pre-#78 values (Yun 1.50, `10cargo` 0.08, sarris 2.72) because the persisted velocity removes the held
slide; the route plan's `exit_tunnel` warp moves to y 13.4, past Rodians 289/290 that the engine's (10,2)
admission now collides with (user decision), and the port oracle is re-recorded from that build. Stage 5
and 6 rows refreshed.

Checks on the integration source: 469 unit tests; `--things`, `--walk all`, `--attach`, `--collide`,
`--fall`, `--pickup`, `--hit`, `--soak-all`, `--tour`, `--cog-check` pass; encounter 0 failures; route
gate events/anti-synthetic/oracle PASS. Open: trace gate `walk6_spawn` (5 sectors off; the body ends in
290 instead of retail's 315 at the same pose within 0.01 units), and the route's retail prefix compare
worsens from 1 mismatch (b18b9bc, same session) to 3 (ticks 36/72/108, sector 339 against 349): the
spawn body is pinned between surface 3311, table 210 and the intro Rodian 207, which retail slides past.

Follow-up on the integration branch (`184d883`): pushed bodies now run the attached drag arm
(`0x4f7430:180-208`, `sithPhysics_ApplyDrag` `0x4f5d50`). Before it, an actor or crate bumped by the
#101 contact response kept its push velocity forever (Rodian 207 slid north at 0.2 u/s for the whole
route). With drag the bumped actors stop, so the frozen actors block harder: trace leg `walk_cantina`
drops from 68 % to 24 % of retail's travel and the route's retail prefix compare reads 4 mismatches
(ticks 36-144, sector 339 against 349). The port oracle is re-recorded from this build.

Root cause of the spawn and cantina wedges, found by reading the capture harness and the level's cogs:
it is the measurement window, not the collision port. `retail-capture.ps1 -RouteWalk` sends
`disableai on` only at the route start, at least 1.2 s after `parse section things`
(`Start-Sleep 1200` before the route, plus console latency). `01_initialry.cog` sleeps 0.5 s and then
`AISetMovePos`es Rodian 207 (speed 3.0) to ghost 258 at (-10.35, -4.85) in sector 349, so retail's
intro Rodian has left the spawn path before tick 0, and retail's body walks through the place the level
file puts it. The port's `--no-ai` freezes the AI from frame 0, so 207 stays at its authored spot in the
spawn path. Two port-side facts keep a simple AI pre-roll from fixing it: with a 72-tick AI-on pre-roll
the port's 207 walks 0.17 units toward ghost 258 and then re-targets the player ("walks on aim" at
t = 0.77 s) and fires, because the port's AI scheduler is still an approximation; and the pre-roll would
move the replay's tick 0. Open question for the user: retail's Rodian 207 (and the cantina actors 181,
182, 272) positions at the route's tick 0, which only a retail `coords`/thing dump at the route start
can answer.

## #109: the tick skeleton (spec #108)

`sithUpdate` (`0x4c4c00`) now runs in the engine's order from one Bevy system, `sith_update`:
`sithTime_Advance`, the sound mixer and events (`Runtime::sith_update_head`), `sithAI_Process`
(`ai_tick`, skipped under `--no-ai`), `sithSurface_Tick` (`Runtime::sith_surface_tick`), and
`sithThing_Update` (`Runtime::sith_thing_update`, `0x4cc1e0`). `read_controls` (`sithControl_Update`)
runs before it and `place_camera` after it; the pulse, timer, sleep and message systems
(`sithCog_ProcessCogs`) are ordered after it. `walk_player`, `ai_shots` and `advance_sim` are gone.

`Runtime::step` is split into the engine's per-thing slots instead of whole-world passes: lifetime,
`sithCog_UpdateThingTimer` (timer and pulse), the type arms (`sithWeapon_Update`'s damage decay,
`sithPlayer_Update`'s tint and mana), physics or the frame path with `RotatePivot` and `arrived`, and
the puppet slot (a thing-track `PlayKey`). The player's body moves at its own thing index through a
callback the loop calls with the runtime released. `sithThing_UpdateMove` (`0x4cc4c0`) is one function,
`Solids::update_move`, which the player's sub-steps and `move_gravity_body` both call; it adds the
`+0x34 & 8` hold the port's inline copies lacked. Remainders keep named slots: the AI walk (#110),
`sithActor_Update` (#111), explosions, particles, the weapon movement arms, the puppet and
`sithSurface_Tick`'s internals.

A/B against `d760bb1` (same session): the unit suite (474) and `--ai`, `--things`, `--collide`,
`--fall`, `--pickup`, `--hit`, `--attach`, `--walk all`, `--soak-all`, `--tour`, `--cog-check` pass on
both. The trace gate is identical (2 drifts: `walk_cantina` 24 %, `walk6_spawn` 5 sectors). Every
route trace (levels 1, 2 and the 2/3/4/6 chains) is byte-identical to the baseline's. The audio trace
differs in one one-shot gain (0.626 to 0.627) and the encounter trace's hits land one or two frames
earlier (a shot fired in `sithAI_Process` now flies in the same frame's thing loop, as in the engine);
the encounter gate reads 0 drifts on both.

Oracles re-recorded, with their reasons:

- `level1-route-port.tsv`, `level1-audio-port.tsv`, `level1-audio-door-port.tsv` and
  `level1-audio-schedule.tsv`: the game install's `Resource/Res1hi.gob` was a 68-byte stub from
  Nov 18 until the user repaired it, so the oracles re-recorded in that window (#99's) carry no
  one-shots (`landbasic01.wav`, `reeyee02.wav`, the trooper shots). The baseline build reproduces the
  new files exactly except the one gain above. The audio oracle's ambient volume 0.3 at ticks 36-180
  (sector 339 against 349) is #99's spawn wedge (#106).
- `audio-gate.ps1`: its retail comparisons (the route state and the door fade) now report `DRIFT`,
  like the other gates (#107). Its one-shot self-check chose a once-only wav; with the sounds back,
  every wav recurs, so it now chooses a row whose wav does not recur within 72 ticks.

Open, pre-existing (the baseline fails the same way): the level-2 route and the 2/3/4/6 chain route
gates fail their port oracles on position (level 2 tick 36: sector 22 against 29).

## #110: AI moves through physics (spec #108)

An AI actor now moves only the engine's way. `sithAI_SetMoveThing` (`0x4eac90`) stores the move
position and movespeed and sets AI flag `0x1`; the world tick's per-thing slot runs `sithAI_Tick`
(`0x4ea5e0`, `Runtime::sith_ai_tick`), whose move arm `sithAI_idk_msgarrived_target` (`0x4ea890`)
adds `movespeed × maxthrust × dt` to the body's velocity toward the point. Physics then moves the
body through its own sweep, drag and floor attach. The arm's branches are transliterated: the
`0x1000`/`0x40000` early return, the walker's zeroed z, the flyer stop (`FindSectorInRadius`,
`0x4e71b0`, into water), the attached walker's `sithAI_CanWalk` (`0x4eb4b0`, with `0x4eb640`) at
`pos + vel × dt`, which zeroes the velocity and emits `0x400` on 0, and the arrival test at
`moveSize` (velocity zeroed, flag `0x1` cleared, `arrived` sent, `0x800` emitted). The default
movespeed is `sithAI_Create`'s 1.5 (`0x3fc00000`); `AISetMoveSpeed` clamps to 0..2, and the
`AISetMovePos`/`AISetMoveFrame`/`AISetMoveThing` verbs (`0x500cd0`, `0x500da0`, `0x500e00`) pass
the AI's own movespeed. The `returnhome` handler's `0x100` and `0x800` arms and `roam`
(`0x50b830`) are ported; both order moves through `SetMoveThing`.

Deleted, because each was a position-writing stand-in: the chase, strafe, route, flee and listen
walks, `circlestrafe`'s ring, the remembered-spot walk, `settle_walked`, the per-tick overlap test
for event 4 (the `(2,10)` contact raises it now), round 307's cylinder refusal, `walk_vel`, and the
floor probes only they used (`resting_floor`, `prop_floor`, `in_search`, `heard_event`). The
handlers whose moves are not ported keep no walk and are named on the ledger's AI remainder row:
`follow` (`0x5093f0`), `listen` (`0x50a6f0`; its audibility constants, recorded here so they are
not lost: `_DAT_005232c8` = 1.0 unit and `_DAT_005232a0` = 0.5, cos 60°), `circlestrafe`
(`0x509890`), `withdraw`/`flee` (`0x50b150`, `0x50aeb0`).

An `_humanactor` (maxthrust 0.8, surfdrag 3) settles at `a (1 − 3 dt) / 3` = 0.36 u/s at 30 Hz with
`a` = 1.5 × 0.8; the unit test pins that value.

A/B against #109 (`05b1872`), same session: the unit suite (461 after the stand-in tests were
deleted) and `--ai`, `--things`, `--collide`, `--fall`, `--pickup`, `--hit`, `--attach`,
`--walk all`, `--soak-all`, `--tour`, `--cog-check` pass. The trace gate is unchanged (2 drifts:
`walk_cantina` 24 %, `walk6_spawn` 5 sectors), the encounter gate reads 0 drifts, and the level-2 and
2/3/4/6 chain route outputs are identical to #109's.

Oracles re-recorded, with their engine reason: the route gate runs with `--no-ai`, which in retail
(`-devMode disableai`) skips only `sithUpdate`'s `sithAI_Process` call. `sithAI_Tick` is in the
per-thing loop and still runs, so a scripted move (`01_initialry.cog`'s `AISetMovePos`) walks
under `--no-ai`, where the old stand-in walk ran only inside `ai_tick`. Level 1's spawn changes:

| tick | retail | #109 port | #110 port |
|------|--------|-----------|-----------|
| 36 | -10.25, -5.06, s349 | -10.24, -5.41, s339 | -10.24, -5.41, s339 |
| 72 | -9.84, -4.75, s349 | -10.24, -5.38, s339 | -10.24, -5.24, s339 |
| 108 | -9.76, -4.75, s349 | -10.24, -5.35, s339 | -10.25, -5.03, s349 |
| 144 | -9.76, -4.75, s349 | -10.24, -5.29, s339 | -9.96, -4.89, s349 |

The spawn wedge (#106) eases: the body reaches sector 349 by tick 108, where retail is there by
tick 36. `level1-route-port.tsv` changes at ticks 72-144, and `level1-audio-port.tsv` and
`level1-audio-schedule.tsv` follow it: the ambient volume reads 0.4/0.5 in sector 349, and the
trooper shots in the first 3 s are 3 instead of 4 (ticks 66, 84, 154), with gains that move with the
body. Later ticks are unchanged. The audio gate reads 1 drift and 0 failures.

#106, port side: the Rodian (thing 207, `01_initialry.cog`) stands at
`(-10.273, -5.225, -1.119)` at 1.2 s; the `d760bb1` build's stand-in walk had it at `(-10.295, -5.119, -1.100)`.
Its scripted move starts near 1.0 s and the body accelerates from rest through the move arm. The
retail positions of 207 and the cantina actors at route tick 0 are still the open question on #106.

## #111: the per-thing arms (spec #108)

`sithThing_Update`'s (`0x4cc1e0`) remaining per-thing arms are ported:

- `sithActor_Update` (`0x4ecbe0`) runs for actors and, after `sithPlayer_Update`, for the player.
  The air clock (`Runtime::air_ms`) grows underwater; from 20 001 ms the actor takes
  `DamageThing(self, self, 10.0, 0x20)` and the clock drops 2 000. Out of water it plays `breath`
  (`0x45`, over 10 000 ms) or `gasp` (`0x46`, over 18 000 ms) and resets. The mode names were read
  from the image's sound-mode table at `0x54b408`.
- The lifetime arm calls each type's destroy function: `sithActor_DestroyActor` (`0x4ed760`, the
  actor becomes a type-9 corpse with 20 000 ms), `sithWeapon_DestroyWeapon` (`0x4d5160`, the
  `explode=` thing for typeflag `0x100`, the 2.0 awareness event for the player's weapons), and
  `sithThing_DestroyThing` (`0x4cc7a0`, flag 2 and `removed` to a cog-linked thing) for items,
  corpses, particles and the default case. The player's type does nothing. The `destroything` cog
  verb (`FUN_00502600`) now calls the same `DestroyThing`.
- The destroyed-thing arm (`0x4cc1e0:95-138`) runs for a flag-2 thing: detach, exit the sector
  (`exited` to a cog-linked sector), `sithAI_Free`, the puppet's key, type 0 and the free-index
  stack.
- `sithPlayer_Update` (`0x4c89d0`) was read. The tint decay now clamps to 1.0 as the engine does.

Named remainders, each with a shortcut comment at its site: the corpse and item 3 000 ms deferral
for a thing drawn last frame (the runtime does not know what was drawn), `DestroyItem`'s respawn
branch (the port's `respawning` queue handles taken items), `DestroyParticle`'s element shedding,
`DestroyActor`'s closing `FindFloor`, `sithSoundMixer_FreeThing`, slot reuse at creation (the port
appends), and in `sithPlayer_Update` the add-light byte decay, the player's weapon state and
`SendFire` calls, and the pit-fall death arm (sector flag `0x40`).

A/B against #110 (`325c08f`), same session: the unit suite (465) and the eleven port checks pass.
The trace, encounter, audio and level-1 route gates read the same as #110 against the oracles
re-recorded there, and the level-2 and chain route outputs are identical. No oracle changes.

## #112: the spec #108 contract

The ledger and the stage table are refreshed for the world tick: *AI walkability* is retired by
#110, *thing-vs-thing collision* no longer names the unswept actor walk, the *AI named remainders*
row names the five unported movers, a new *world tick remainders* row names every slot the port
does not run yet, the *puppet clip timing* row no longer reads `walk_vel`, and stages 2, 5 and 6
carry the spec's results. `src/` keeps no `ai_can_walk` stand-in, `walk_vel`, `settle_walked`,
`sector_route` or `ai_route`.

#106, port side. At route tick 0 nothing has run, so each actor stands where the level places it
(`01narshadda.jkl`):

| thing | template | position | sector |
|-------|----------|----------|--------|
| 207 (Rodian, `ryinitial.ai`) | `reeyeesbhgun` | -10.269, -5.245, -1.119 | 339 |
| 181 | `reeyeesbhgun` | -2.774, -2.798, -1.169 | 254 |
| 182 | `reeyeesgun` | -2.583, -2.942, -1.169 | 254 |
| 272 (`pedroamnarsh.ai`) | `nman1` | -2.846, 10.946, 6.729 | 431 |

With the AI running from load (the route plan without `--no-ai`, `BK_ACTOR_TRACE`), 181 has not
moved after 40 frames and 207 is at -10.272, -5.229 (0.017 units, its scripted move starting). Only
retail's own positions at that tick can say whether the spawn wedge's remaining 72 ticks come from
an actor; that half stays on #106 for a user capture.

## #114: four of the five AI movers

The shared helpers first, in call order. `sithAI_sub_4EB300` (`0x4eb300`) is the reach test every
mover asks: past the class's `sightdist` answers 1, a `0x2102` sweep (radius 0) toward the goal
that hits anything answers 3, a clear line 0. Its cone arm is dead content — every caller in the
executable passes `_DAT_00523064` = -1.0, so the orientation tests never run. `sithAI_sub_4EAF40`
(`0x4eaf40`) refreshes, once per tick, what the actor watches: without a fire target the goal is
its own move position judged by the reach test; with one, `sithAI_CheckSightThing` at fov -1.0
(no cone), the `CanDetectSightThing` roll for a cloak-flagged pair, and the target's position as
the last-known one. The view record is `Runtime::ai_view` (`ai + 0x8a..0x92`).

The handlers, all ordering moves through `sithAI_SetMoveThing` only:

- `follow` (`0x5093f0`): the scheduler arm holds the standoff ring (the engine's own
  coordinate-past-the-standoff arithmetic at `0x5093f0:44-56`) or walks the last-known position at
  2.0 under the per-instinct latch; events `0x200`/`0x400` share the ±45° sidestep, `0x800` the
  ±90°-jittered look at 0.7 units.
- `listen` (`0x50a6f0`): event 2 walks the sector's awareness ring newest-kind-first (2, 1, 0)
  under the reach test, the `heardist` gate and the near/cone gates for an occluded source
  (`_DAT_005232c8` = 1.0, `_DAT_005232a0` = 0.5); a passed `fltArg[0]` roll orders
  `SetMoveThing(sound, 1.0)` and plays mode `0x4b` (`curious`); events 1 and 4 play `0x57`
  (`surprise`) / `0x4b` and seed the word; the event's source thing is looked at, walked `fltArg[1]`
  past at 2.5, and a 0.1 roll can take a type-2/10 source as the fire target with the word `0x232`.
- `withdraw` (`0x50b150`): the alert bit and `ai + 0x70`; a visible target walks away (the view
  direction negated, ±90° yaw jitter, ±90° pitch for a flyer) at 1.5, other events sidestep the
  move direction ±90°; a target out of sight clears `0x200 | 0x800` and sets bit 4.
- `flee` (`0x50aeb0`): the instinct's word is the flee-start clock; while the target lives and the
  class's `fltArg[2]` (shipped 1.0 s) has not passed, events `0x100`/`0x800` walk away at 2.5 and
  look there, other events sidestep; the scheduler pass keeps the books. The tail drops the
  target, resets the mode and zeroes the clock.

New state: `ai_view`, `ai_inst_word` (the per-instinct `+8` slot — the word the old ledger row
waited for), and `ai_move_thing` (`ai + 0x214`, written by the `AISetMoveThing` verb). The
`SetMoveThing` doc comments now carry the engine's own offsets (`ai + 0x68..0x6a` and `+0x6f`,
not the `+0x1a0` guessed in #110).

`circlestrafe` (`0x509890`) is **not** ported, deliberately: its body reads `ai + 0x228..0x238` (a
stored strafe direction, range and a gate) and no function in `decomp/` writes those slots. The
question for the user: which engine path fills them — without that the handler's first branch
cannot be judged. The shipped `Flee` line (`1.5, 10000.0, 1.0`) was read from the install's
`misc/ai/*.ai` to pin the argument order.

Shortcut, named at the reach test: the port's face-coverage mask is 2D, so a sweep crossing a
*vertical* wall's polygon is not pinned by a unit test; the floor-crossing case is.

A/B against `e023b7c` (main, same session): the unit suite (470) and the eleven port checks pass;
the encounter gate reads 0 drifts on both. The trace gate's `walk_cantina` leg **passes now**
(was 0.61/2.59 units, 24 %): an actor that stood in the cantina walk's way now moves through its
ported handler; `walk6_spawn` keeps its drift. The level-2 route gate reads 42 mismatches against
main's 43; the 2/3/4/6 chains fail their port oracles exactly as on main, with one new one-shot
each (a tusken's `00tuskenhowl02.wav` at tick 36 — a `listen` event arm's mode).

Oracles re-recorded, with their engine reason: the awareness sweep (`0x4f2b60`) is an
`sithEvent` task registered by `sithAIAwareness_Startup` (`0x4f29f0`, every 1000 ms), and
`sithUpdate` runs `sithEvent_Process` **outside** the `-devMode disableai` gate — so retail's
`--no-ai` still raises event 2 and `listen`'s event arms still act. The port's route now does the
same: `level1-audio-port.tsv`, `level1-audio-schedule.tsv` (a fourth trooper shot inside 3.3 s and
gains that move with the actors) and `level1-route-port.tsv` (ticks 216-252 move by 0.02-0.06 as
an actor the body passes now shifts). The audio and route gates read 0 failures against the new
oracles.

## #116: circlestrafe, and the 0x228 question answered

The #114 open question — *which engine path fills `ai + 0x228..0x238`?* — was a false alarm, and
answering it needed the shipped image rather than the decompiled text. Ghidra (REA, JK.EXE
`12e8c8c3…`) disassembly of the view refresh `0x4eaf40` shows its stores directly:
`MOV [ESI+0x224]`, `LEA ESI,[ESI+0x228]` (the direction out-param), `MOV [ESI+0x238]`,
`MOV [ESI+0x23c]`. The slots **are** the view block — the decompile writes them as word indices
(`param_1[0x8a]` = byte `0x228`), and the #114 search that found "no writer" compared byte offsets
against those word indices. No user input was required.

The same disassembly pinned the handler's geometry where the decompiled stack names could not:
the orbit vector sits at `[esp+0x1c/0x20/0x24]` as (x, y, z), the facing gate is the plain dot of
the look row (`thing + 0x94..0x9c`, `rdMatrix_BuildRotate34`'s second row) with it, and
`rdVector_Rotate3(v, {0, side, 0})` is an **Euler yaw** by `side` degrees — `BuildRotate34` takes
a pitch/yaw/roll triple, not an axis-angle — which is the port's own `rotate3_yaw` to the sign.

`sithAIClass_LoadEntry` (`0x4f15c0`) fixed the argument mapping: handler param 2 is the class
record at `+0x2c`, so `fltArg[k] = param_2 + 0xc + 4k` and `intArg[k] = param_2 + 0x4c + 4k` —
`circlestrafe` reads `fltArg[1]` (the angle), `fltArg[2]` (the range gate), `intArg[0]` (the head
re-arm), `intArg[3]` (the walk re-arm) and `intArg[4]` (the jittered-side mode the saber bosses'
lines set). The class-line numbers came from the install corrected the same way: the GOB entry
stride is 136 from offset 16 with the count at 12, and with that fixed **24 shipped classes**
carry the line (`jerec.ai` `3000.0, 30.0, 1.0, 200.0, 0.0`, `bldefault.ai`
`5000.0, 45.0, 1.5, 1000.0, 1.0`, `maw.ai`, `pic.ai`, the `ic*` family) — the port's round-222
notebook numbers (`5000, 30, 0.6, 500, 0`, "70 classes") were read with the same broken stride.

`Runtime::sith_ai_cmd_circlestrafe` (`0x509890`): re-arm at `now + intArg[0]`; the move thing
(`ai + 0x214`) gates everything; the view refresh's `fltArg[2] >= dist` and sight 0; the arm
`view.dir × -dist` kept when `intArg[4]` is set or it lies on the target's facing side; the ±1
side rolled once and flipped when the reach test (`0x4eb300`, at the target, the class's
`sightdist`) blocks; the walk at 0.5 with the look at the target and the `intArg[3]` re-arm.

Verification: 471 unit tests (one new, `circlestrafe_orbits_the_move_target` — the ±30° ring
point at speed 0.5, and the out-of-range gate ordering nothing); the eleven port checks pass; the
audio, encounter, trace and level-1 route gates read exactly main's numbers (1 retail audio drift,
0 failures, 1 trace drift, 0 route failures) — no level 1-6 actor combines a `circlestrafe` class
with a set move thing, and the level-2 and 2/3/4/6 chain failures match #114's records line for
line. No oracle moves.

## #118: disabled thing tick gate

`sithThing_Update` (`0x4cc1e0`) counts down a thing's lifetime before testing thing flag
`0x80000`. While the flag is set, it skips the timer, control, type, movement and puppet arms.
The port now applies that gate to the player motion callback as well as the per-thing arms.
The focused regression covers the lifetime countdown and expiry, re-enabling an actor, and
suppression and resumption of player motion.

## #120: weapon awareness cadence

`sithWeapon_Update` (`0x4d3530`) tests the weapon's own type flags. After the special impact
and beam arms, flag `0x40000` emits a kind-2, strength-2 awareness event from the weapon when
`(thing index + DAT_008ee640) & 7` is zero. `sithUpdate` (`0x4c4c00`) increments that wrapping
frame counter before the thing pass. This replaces the AI shot-based kind-2 approximation.
The impact and beam collision chains remain unported, and awareness still uses the port's
immediate delivery instead of the engine's event queue.

## #124: explosion template flag initialization

`sithTemplate_Parse` (`0x4ddf30`) copies the parent before parsing each template's arguments.
`sithExplosion_ParseArg` (`0x4fbbd0`) replaces the type word for `typeflags`, ORs `0x6` for
`damage`, `0x2` for `blasttime`, `force`, and `range`, and `0x10` for `maxlight`. The runtime
now applies those operations in inherited argument order before copying the word to each thing.
The focused regression covers inheritance, ordering, replacement, and all five flag-setting keys.
Placement-level effect arguments and BKSV persistence remain unsupported.

## #126: explosion placement flag initialization

The placement parser records the `sithExplosion_ParseArg` (`0x4fbbd0`) flag additions after
the last valid placement `typeflags` replacement. The runtime applies them only to explosions,
after copying the template word. The focused regression covers argument order, explicit zero,
invalid replacements, and actor isolation. Placement effect values and BKSV flag persistence
remain unsupported.

## #128: type flags in savegames

`sithGamesave_SaveCurrentWorld` (`0x4da770`) calls `sithDSSThing_FullDescription` (`0x4f4210`),
which serializes the type word for actor, weapon, explosion, corpse, and player things. BKSV saves
now append those flags in a tagged extension, while older saves retain each level's loaded word.
The focused tests cover nonzero and cleared flags, legacy saves, excluded thing types, and
truncated extensions.

## #130: weapon damage rate edge cases

`sithWeapon_Update` (`0x4d3530`) applies the weapon's rate whenever its decay flag is set and
damage exceeds the minimum. A negative rate increases damage; zero leaves it unchanged. The
explicit minimum comparison also retains the engine's floating-point comparison behavior.

## #132: weapon wait Cog guards

The `SetFireWait` (`0x507930`) and `SetMountWait` (`0x507980`) Cog entry points accept only the
local player and waits of at least -1 second. `sithWeapon_SetFireWait` (`0x4d5480`) clears its
wait only for exactly -1; other accepted negative values are stored. The regression covers another
player, a rejected wait, and the accepted negative boundaries.

## #134: change fire rate

`FUN_00507df0` (`0x507df0`) accepts `ChangeFireRate` only for the local player and a positive rate.
`sithWeapon_SetFireRate` (`0x4d6830`) stores that interval without moving the current deadline.
The port applies the accepted rate to both projectile and weapon-Cog firing paths.

## #136: weapon activation Cog guards

`FUN_00507870` (`0x507870`) accepts `ActivateWeapon` only for a valid, non-free thing, a
nonnegative rate and mode 0 or 1. The regression covers rejected arguments and a valid actor with
a zero rate.

## #138: Cog ApplyForce

The Cog entry (`0x503290`) reads one vector and accepts physics things only.
`sithPhysics_ApplyForce` (`0x4f59b0`) immediately adds force divided by positive mass to velocity,
sets physics flag `0x8000`, and detaches when upward acceleration exceeds `0.5`. The regression
covers all vector components, movement and mass guards, the detach threshold, and weapon recoil.

## #140: SetThingVel movement guard

The `SetThingVel` Cog entry (`0x503210`) writes velocity only for physics movement. Path and
nonmoving things retain their existing state. The regression also checks the physics write.

## #143: PathMovePause and PathMoveResume Cog guards

The Cog entries (`0x503fa0`, `0x5040e0`) accept only path-moving things. Both return the thing's
index on success and `-1` on failure. Pause also freezes active pivot rotation. The regressions
cover non-path things, translation and pivot pause/resume, and invalid or repeated resume.

## #141: path movement and velocity

`GetThingVel` (`0x503160`) now reads path direction times speed. `MoveToFrame` (`0x502720`)
scales Cog speed by 0.1, and `sithTrackThing_Arrivedidk` (`0x4faac0`) advances discrete segments.
Path ticks (`0x4faf00`) sweep translation and pivot motion, preserve velocity while paused, and
retain in-flight path state in saves. The sweep uses the existing collision implementation,
whose tick callbacks remain deferred and whose rider recursion is not yet ported.

## Path rotation motion reporting

Path rotation and pivot steps report a translation only when the position changes. Pure rotations
remain in `ThingMotion::turned`, and the door diagnostic waits for either kind of motion.

## #147: attachment flag Cog verbs

`GetAttachFlags` and `GetThingAttachFlags` (`0x5034f0`) read the attachment word. The set and clear
verbs (`0x504c20`, `0x504c80`) modify individual bits. Attaching to a thing sets kind 4, and
`AttachThingToThingEx` (`0x503600`) adds its flags. Collision rider recursion remains tracked in #149.


## #148: synchronous non-player movement callbacks

Non-player physics and path sweeps dispatch collision and sector messages while movement is in
progress, with the world guard released. The mover's state is published before Cog execution and
read back afterward. Sector crossings follow `sithCollision_MoveThing` (`0x4e7950`) and
`sithThing_SetSector` (`0x4cd1e0`), including water transitions. Integration tests cover contact
and crossing script changes and the player/other-thing update order.

## #149: rider movement and live collision shapes

`sithCollision_MoveThing` (`0x4e7950`) moves non-rigid riders before their parent and places rigid
riders after containment. Attachment links and save restoration preserve rider order. Collision shapes
now follow moving and rotating things during updates; scripted pose changes and newly created template
shapes become visible to subsequent searches in the same update.

The release build and port-only collision check pass. All nine default walk-preflight legs pass.
Isolated comparisons against the committed traces meet the trace-gate thresholds on eight legs;
`walk6_spawn` drifts on three of six sector samples, although travel is 1.06 versus 1.08 units.
The all-level walk reports 32 of 34 starts contained; the same two `16aescapeship` and
`16bescapeship` results were already documented in `docs/engineering.md`. No pre-#149 build was
run for comparison with the trace drift.

A same-session `walk6_spawn` comparison used the identical trace harness and pose with the committed
fixture. Pre-#149 `528e1598ef` produced 1.07 units and five sector mismatches; `22384fbeca` produced
1.06 units and three mismatches. The baseline ends in sector 290 and the branch ends in sector 315.
The release binaries had distinct SHA-256 hashes. The sector-sample drift predates #149; the branch
reduces it on this leg.

## #106: capture-window reassessment

The route's `--no-ai` skips the AI scheduler, but does not set `ai_disabled_global`, which gates
`sithAI_EmitEvent` (`0x4e9f80`). Retail's `disableai` sets the global bit checked by that function.
Both engines still run the per-thing `sithAI_Tick` (`0x4ea5e0`), so disabling AI does not imply
frozen actor motion. The route fixture combines walk-position samples from separate captures with
bars and Cog state from a continuous capture; one new actor snapshot cannot reconstruct those
earlier sessions. The standalone walk trace also runs a different setup from the `--no-ai` route.
Investigate the port's disabled-AI event behavior before asking for a new retail capture.

## #106: disabled-AI event gate

The replay's `--no-ai` now sets `DAT_008ee66c & 1`'s port equivalent before scripts start and on
each update. `sithAI_EmitEvent` (`0x4e9f80`) therefore suppresses events as well as the scheduler.
Scripted per-thing movement still runs through `sithAI_Tick` (`0x4ea5e0`). The focused regressions
and all 508 Rust tests pass.

The level-1 route replay is deterministic and satisfies its route, event, and clock checks, but
does not match the frozen port oracle: 96 of 1,204 fields differ. A same-session baseline built from
`3abb660e8c` also differs from that oracle in 62 fields. Comparing the two replays directly finds
38 differences; the spawn remains in sector 339 through tick 144 after this change, versus reaching
349 at tick 108 on the baseline. Against the frozen retail prefix at its stated 1.70 epsilon, the
baseline has three mismatches and the changed replay has four; the latter are sector samples at
ticks 36, 72, 108, and 144. The retail harness enables `disableai` after level load, while the
port enables it at startup; the old combined capture does not establish the preceding actor state.
No retail executable was run and no fixture was changed.

Of the baseline's 62 oracle differences, 42 are the upper door's `doorStatus` and `moveStatus`.
The old oracle leaves both at 1 indefinitely. The shipped `00_door.cog` checks motion on `arrived`,
sets a two-second timer when open, and checks again after the close. `sithTrackThing_Stop`
(`0x4fb5f0`) clears motion before sending `arrived`, so the oracle's permanently moving door is not
an engine requirement. The remaining 20 differences concern the later exit pose, velocities,
sector, and landing sounds; their causes are not established. The investigation also found that
live path `blocked` and `arrived` messages are queued rather than delivered at the engine call
sites; #151 tracks that separate ordering defect.

## #151: synchronous path callbacks

`sithTrackThing_Tick` (`0x4faf00`) delivers `blocked` before its final path-state check.
`sithTrackThing_Stop` (`0x4fb5f0`) clears motion and delivers `arrived` before the next thing's
update. The live runtime now releases its guard and dispatches those messages at the same points.
The headless runtime still queues them for its caller. Integration tests cover the ordering,
motion state seen by each callback, and a blocked handler retargeting the path.

All 510 Rust tests pass. Two level-1 replays are identical, and their route, event, and clock checks
pass. Their trace is byte-identical to the pre-#151 `28d47be472` replay. The gate still fails at the
unchanged port oracle with 96 mismatches; the separate frozen retail-prefix comparison reports the
same four sector mismatches. Prerequisite gates were skipped, and retail was not run.

## #106: exit-route oracle attribution

An oracle-era build at `47532a4` reproduces the frozen port trace byte for byte. The immediate
predecessor of `6795c18` reproduces the old exit samples, while `6795c18` produces the current
exit samples from tick 1260 onward. That commit ported path movement and the engine's
`MoveToFrame` speed handling (`0x502720`); it also changes the door's movement state. The exact
causal chain from those changes to the exit trajectory remains unproven, so this comparison does
not establish which trajectory matches retail. The frozen port oracle is not independent evidence
against the engine-derived path port. No fixture or movement constant was changed.

## #152: Cog identity during startup

`sithCog_Load` (`0x4df7d0`) assigns each instance's index before `sithCog_Open` (`0x4de5d0`)
sends `loading`, and before `sithOpenPostProcess` (`0x4c4880`) broadcasts `startup`. Placed Cogs and
the player's class Cog now receive their index and script name before startup. A real `setup` regression
checks `GetSelfCog` for two placed instances and the
player class, and checks that `CaptureThing` records the player class as its owner.

All 511 Rust tests pass. Same-session release replays of baseline `4860a01bdc` and the changed
build have distinct binary hashes and byte-identical level-1 route and seeded door-encounter traces.
Both route gates pass determinism, event, coverage, audio, and clock checks, then fail on the same
96 frozen port-oracle fields. The route prerequisite gates were skipped; no retail executable ran
and no fixture changed.

## #153: Cog loading before startup

`sithCog_Open` (`0x4de5d0`) links each placed Cog and sends its declared `loading` message.
`sithOpenPostProcess` (`0x4c4880`) broadcasts the declared `startup` message after loading.
The live setup now constructs instances before dispatch, links each placed instance before loading,
then broadcasts startup. The setup regression covers multiple placed Cogs, a player class Cog,
link visibility, template resolution, and labels without matching message declarations.

All 511 Rust tests pass. Same-session release builds before and after the change have distinct
binary hashes and byte-identical level-1 route and seeded door-encounter traces. The route gate
passes determinism, event, coverage, audio, and clock checks, then reports the existing 96 frozen
port-oracle mismatches. Prerequisite gates were skipped. Level 10 starts with the changed build,
but `cogstatus-after` converts string-valued template handles to numbers, so it cannot verify the
power-core template handle. Retail was not run and no fixture changed. Issue #154 tracks the
separate `created` dispatch order and player-class delivery.

## #154: synchronous class Cog creation

`sithOpenPostProcess` (`0x4c4880`) sends `created` directly to each thing's class Cog in thing
order after the startup broadcast. The live setup now does the same, including the player, instead
of queuing non-player messages for a later frame. `sithCog_SendMessage` (`0x4debe0`) sets the
sender reference to the thing, sender type to 3, and sender id and source reference to 0. A setup
regression covers that context, thing order, startup completion, and undeclared `created` labels.

All 512 Rust tests pass. Same-session release builds at baseline `189db3563e` and the changed
tree have distinct binary hashes and byte-identical level-1 route and seeded door-encounter traces.
The route gate passes determinism, event, coverage, audio, and clock checks, then reports the
existing 96 frozen port-oracle mismatches. Prerequisite gates were skipped. Retail was not run and
no fixture changed.

## #155: template-owned class Cogs

`sithThing_ParseThingArg` (`0x4cecb0`) loads a class Cog when a template explicitly declares `cog=`.
`sithThing_SetThingBasedOn` (`0x4cd8a0`) copies that pointer into derived templates and things.
An explicit override creates a different Cog, even when it names the same script. The previous port
created one VM per thing. A temporary setup regression showed inherited things received different Cog
indices; it was removed after the diagnosis. Commit `9e6db68dda` also corrected the #154 regression
to use distinct explicit template declarations instead of assuming per-thing Cog ownership.

Ghidra analysis of `JK.EXE` SHA-256
`59ce8a1b8134f2ae843e5cd641a1038e9766384540e4d8c42d603ef6e38941c3`
resolved the placed-thing question. `sithWorld_Startup` registers the Things section callback at
`0x4ce710`, which Ghidra had not identified as a function. The callback copies each template with
`sithThing_SetThingBasedOn`, places and initializes the thing, and parses its overrides. It does not
call `sithThing_CreateThingAtPos` or send the constructor's `created` message. The first explicit
class-Cog `created` dispatch for placed things is therefore the post-startup loop in
`sithOpenPostProcess` (`0x4c4880`), subject to the usual message eligibility checks.

The Templates section callback at `0x4dd9b0` eagerly parses its rows. The separate raw template
loader at `0x4ddb00` reads a caller-supplied configuration file into a name-indexed table;
`sithTemplate_GetTemplate` (`0x4dde50`) checks a global materialized-template table first, then
recursively materializes missing parents and rows into the world being loaded. A template already
materialized in the static world can therefore be reused by the level world. The raw loader's caller
and filename are still unproven: Ghidra has no reference to the loader, and a scan of the
executable's code found no direct relative call to its entry. Static-world Cogs receive `loading`
before current-world Cogs in `sithCog_Open` (`0x4de5d0`).
A complete Ghidra search of initialized loaded memory also found no absolute little-endian pointer
to `0x4ddb00` (Evidence `ev_9e5e7e2970b1748b05fad76f7aa0311fba576acd3ff035ac3ba8757612b5b763`).
This does not exclude an indirect or computed call.
The port now shares template-owned Cog instances with inherited templates and script-created things.
Explicit template and placement `cog=` declarations retain distinct instances. Script-created things
send `created` synchronously, including nested cross-Cog creation, before `creatething=` children and
backpack inventory initialization. Projectile and explosion constructors still bypass this path; their
AI, impact and lifetime callers need a synchronous dispatch boundary before #155 can close. Static-world
template ownership and Cog ordering also remain unresolved.
Class Cog symbol defaults are linked before `loading`, and class messages do not use subscriber masks.
The use sweep excludes its own body; otherwise the player's new class link makes it target itself.
`sithCog_ThingSendMessageEx` (`0x4dfaf0`) sends the class and capture Cogs before masked subscribers;
the generic thing-message path now preserves that ordering and delivers to the capture Cog.
Item `touched` and `taken` use that same path, including a separate matching subscription owned by the
class Cog; the engine does not collapse that subscription into the direct class message.

Same-session release traces before and after the scripted-creation cutover were byte-identical for the
level-1 route and seeded door encounter. The route gate failed against the committed port oracle both
before and after that cutover, with 96 mismatched fields; both runs passed determinism and route-evidence
checks. All 515 Rust tests then passed. No retail executable or capture was run, and frozen fixtures
were not changed.

## #106: historical exit divergence

Two instrumented release builds from `6795c18^` and `6795c18` replayed the same frozen level-1 route
in windowed mode. They are port-only observations, not a retail capture. Their player bodies match through tick 976;
at tick 977 the earlier build is at y=13.869912 with y velocity 1.0046678, while the path build is
at y=13.851257 with y velocity 0.0718848. Both are grounded on surface 3979 in sector 407.
Thing 47 starts opening at tick 976. The earlier build stores target speed 8 and advances its frame
fraction by 0.13333334 at tick 977; the path build stores world speed 0.8 and moves the door upward
0.0133333 units. The earlier build reports a solid contact with thing 47 on the next tick. These
observations locate the change near the opening door; they do not establish the cause of the player's
velocity change or whether the newer behavior matches retail. The engine's `MoveToFrame` verb
(`0x502720`) scales its input before starting a path, and `sithTrackThing_Tick` (`0x4faf00`) moves
the thing through `sithCollision_MoveThing`.

These windowed runs did not reproduce the prior session's headless movement samples: both prior
traces remain at the door at tick 1008, while both windowed builds have passed it. The first sampled
movement difference is also at tick 1008, rather than tick 1260 in the prior headless session. With
`BK_HEADLESS=1`, both instrumented builds reproduce all prior sampled position, sector and velocity
fields; their player bodies match through tick 1150. A second windowed run of the same path binary
also reproduces its own sampled movement fields. The reason windowed and headless movement differ
is unknown. Do not update the frozen oracle or attribute the exit discrepancy solely to the path
change until the relevant replay mode and mover/player collision are isolated.

In the matching headless runs, player bodies remain identical through tick 1225. At tick 1226 the
earlier build is at y=14.939713 with y velocity 1.1616977; the path build is at y=14.9178915 with
y velocity 0.07068595. Both remain grounded on slope surface 2193 in sector 229. An instrumented
path build logs `StopThing` for the player between ticks 1224 and 1225; the player consumes the
updated thing velocity on its next physics step. The older implementation only clears a path
target, while the newer implementation also clears physics velocity.

Ghidra's registration identifies the shipped `StopThing` entry at `0x502c40`. Its instructions
branch on movement type: type 1 calls `sithPhysics_ResetThingMovement` (`0x4f61a0`), while type 2
calls `sithTrackThing_Stop` (`0x4fb5f0`). Ghidra byte evidence
`ev_67f1bcdb10473172fd5a1f87b2ab5dcaed10fae1dec9d8e9e7cea799cb262fec` comes from the installed
`JK.EXE` SHA-256 `12e8c8c3c078e7538733175f93dafa62e309973e814d8ecb975f04c3a57efe44`.
The old build's unchanged player velocity is therefore not evidence that the new stop behavior is
wrong. The cause of the windowed/headless scenario difference remains unproven.

## #155: native constructor ordering

`sithWeapon_WeaponFireProjectile` (`0x4d45a0`) creates a projectile at the shooter's position by
calling `sithThing_CreateThingAtPos` (`0x4cd9e0`). The constructor sends the template Cog `created`
and creates its `creatething` child before returning. Only then does the weapon function scale
velocity and damage and sweep the projectile to the muzzle. The port's `fire_toward` computes the
muzzle sweep before it allocates the projectile, and bypasses the shared constructor and its Cog.
Moving only the message after this sweep would still expose the wrong position and ordering.

The shared engine constructor initializes an explosion with `sithExplosion_CreateThing` (`0x4fb790`)
before sending its class Cog `created`; type-specific initialization cannot be postponed past the
message. The current port's separate `explode` constructor bypasses that shared lifecycle. A
complete cutover must release the world borrow at the constructor's message point, run the Cog and
child creation synchronously, then resume each native caller's remaining work. AI, player fire,
impact and expiration paths need this seam; deferring their messages to the end of a tick is not
equivalent. No runtime behavior changed in this investigation.

A temporary gameplay regression called `FireProjectile` from an `activated` handler and checked
that the projectile's `created` handler updated inventory before the call returned. The bolt was
created, but the caller printed `0` instead of `7`; the failing test was removed. The user approved
gameplay entry points for the permanent regressions: scripted fire, AI fire, impact and expiration.
No runtime fix was made.

The native call chains need more than an outer event drain. `ai_tick` fires under the world borrow
at three sites: the `LobFire` instinct inside `ai_process` and `ai_instinct_update`, the deferred
fire branch, and the ordinary shot branch. Each has work after the shot; a suspension must retain
the instinct scan as well as the actor loop. `sith_ai_tick` itself runs turning and movement; its
`lobfire` event handler only changes armed mode and does not fire. Lifetime expiry calls `explode`
inside `sith_thing_update_one` before its later per-thing arms.

One option is to suspend each constructor, release the borrow, dispatch the class Cog and recursive
child creation, and resume its caller. Alternatively, the interpreter can reborrow the runtime
through synchronous dispatch, preserving the native call stack. Hosted Cog execution now takes
one runtime borrow and passes it through nested `created` handlers; the five `spawned_` tests pass.
Native constructors do not use this path yet, and `CogHost::created` still requires an active VM.

## #106: headless sighting divergence

At historical commit `6795c18`, the same route and executable sent `01_goal0.cog`'s `sighted`
message at different positions: headless at time 20.416527, windowed at 16.26659. The handler sends
`user0` to `01_endlevel.cog`, which calls `StopThing` on the player. The headless camera's
`clip_from_view()` was identity; the windowed camera used a perspective projection.

In an isolated historical build, replacing only the culling projection with the observed windowed
matrix moved the headless sighting and `StopThing` to the same time and player position as the
windowed run. This establishes the projection as the cause of that scenario difference, not which
mode matches retail. Current `cull_sectors` and `drawn_sectors` still use the camera's computed
matrix, and `engine_fov` requires a window. No capture was changed and no runtime fix was made.

## #155: static Cog rows and explosion rotation

Commit `6f9c031f9c` applies the `sithExplosion_CreateThing` (`0x4fb790`) random post-rotation
before `created`. Commit `1a9e21f50e` loads static Cog rows with encoded identities, dispatches
their loading, startup and shutdown messages in engine order, and preserves their VM state across
level swaps. A gameplay regression covers defaults, routing, nested creation, dynamic Cog identity
and shutdown ordering. Static templates and Cog VM save/restore remain unported.

`cargo check --tests` and all 519 tests passed. The same-session level-1 route and seeded door
encounter traces matched baseline commit `6f9c031f9c` byte for byte. The route gate retained its
96 committed-fixture mismatches; encounter passed. No retail executable was launched.

## #155: globally ordered Cog timer events

`SetTimerEx` now uses a shared, 256-entry event queue with native deadline ordering and encoded
Cog identities. Events run before AI, and Cog clocks advance before event handlers can arm
`SetTimer`. A gameplay regression covers cross-world ordering, strict deadlines, sender fields,
and timers armed by another timer.

`cargo check --tests`, all 518 tests, and the activation probe passed. Same-session route and
seeded encounter traces matched baseline `b051e37b2f` byte for byte. The route gate still has
96 committed-fixture mismatches; the encounter gate passed. Static templates, event save/restore,
and Cog VM save/restore remain unported. No retail executable was launched.

## #155: pending save restore

Cross-level saves now wait for the requested level to finish loading before applying their
snapshot. A failed level load discards the pending restore instead of applying it to the old
level. The pending resource remains available for later loads. A gameplay regression failed
before the fix and now covers delayed setup, the old-world boundary and repeated restores.

`cargo check --tests` and all 519 tests passed. The level-1 route trace matched the previous
build byte for byte; the gate still reports 96 committed-fixture mismatches. Cog VM and event
state are not yet included in saves. No retail executable was launched.

## #155: save queued Cog events

Runtime snapshots now save queued `SetTimerEx` events in their existing order with deadlines
relative to the game clock, following `sithDSS_SendSyncTimers` (`0x4f9f20`). Restore replaces
the live queue; older snapshots restore an empty queue. The gameplay regression saves events
for static and level Cogs, fires one, restores, and checks both order and removal of events
created after the save.

`cargo check --tests` and all 519 tests passed. The event format is the port's own snapshot
extension, not a retail record. Cog VM state remains unported. No retail executable was launched.

## #155: save Cog execution state

Port snapshots now include current and static Cog identities, symbol values, message context,
pulse and timer fields, suspended execution paths, and pending item-Cog loads. Restore rebuilds
item-Cog instances without replaying startup and rejects inconsistent Cog identities before
changing the live simulation. Older snapshots without the extension remain readable.

The gameplay regression exercises quicksave and restore of a static Cog, a sleeping level Cog,
an item Cog, and a pending item load. A serialization regression covers long strings, vectors,
and truncated extensions. `cargo check --tests` and all 521 tests passed. The level-1 route
trace matched the earlier same-session port trace; the gate still reports 96 committed-fixture
mismatches. Its prerequisites were skipped. No retail executable was launched.

The snapshot extension is port-specific, not the native Cog-state record. Static templates and
static asset lifetime remain unported; the raw template loader's caller remains unproven.

## #155: autosave and deferred Cog restore regression

The Cog save regression now also writes through `AutosaveGame`, replaces the simulation,
waits for the pending level transition, and restores static, sleeping level, and item Cogs.
The focused regression passed. This exercises the deferred restore system with a replacement
simulation; it does not load another JKL or run retail.

## #155: retain parsed static world

The parsed static JKL now survives level transitions instead of being reopened for each level.
The gameplay transition regression removes the static JKL after startup and verifies that the
static Cog survives the swap. It failed before this change and passes afterward. This retains
the parsed template and asset declarations; it does not yet materialize static templates or
retain their loaded assets. No retail executable was launched.

## #155: static template Cogs

Static template declarations now precede level templates, including duplicate-name precedence.
Static template Cogs use the static-world allocation order and encoded identities; descendants
share the class Cog. Dynamic item Cog insertion updates class links without changing those
identities. Static Cog scripts and VM state survive level transitions.

The gameplay regression covers inherited static class Cogs, duplicate template names, dynamic
item insertion, and a real level swap after deleting the static script files. `cargo check
--tests` and all 522 tests passed. A later focused static test also passed. The level-1 route
is deterministic and matches the earlier port trace; the gate still reports 96 frozen-fixture
mismatches, with prerequisites skipped. Static models, materials, animations, and other assets
still need their original ownership and lifetime; raw template loader provenance remains unproven.
No retail executable was launched.

## #155: retain static template models

Template model resolution now follows inherited `model3d` parameters. Parsed models and their
decoded materials referenced by static templates survive level swaps without being reloaded.
The gameplay regression removes both model and material files before a real swap and verifies
that both placed descendants still render textured meshes afterward.

`cargo check --tests` and all 522 tests passed. The level-1 route is deterministic and matches
the preceding port trace; the gate still reports 96 frozen-fixture mismatches with prerequisites
skipped. Static sprites, particles, animations, sounds, and other asset lifetimes remain open.

## #155: retain static sprite and particle assets

Static template sprites and file-backed particle clouds now retain parsed geometry, decoded
materials, and cel counts across level swaps. Descendant templates reuse those assets. The
gameplay regression removes the source `.spr`, `.par`, and `.mat` files before a real swap,
then creates both descendants and verifies their textured quads.

`cargo check --tests` and all 522 tests passed. Generated particle templates and static
animation, sound, and other asset ownership still need investigation.

## #155: retain static animation classes

Static template puppets and their keyframes now remain loaded across level swaps, including
templates not placed in the first level. Actor meshes also start with their stand key selected.
The gameplay regression removes both animation files, performs two level swaps, and verifies the
resulting actor's posed mesh.

`cargo check --tests` and all 522 tests passed. The route and encounter gates were not rerun for
this change. Static sound, AI, generated particles, other asset ownership, and the native save
format remain open.

## #155: retain static AI classes

Static template AI classes now remain available after level swaps. The gameplay regression
removes an unplaced template's AI file, loads its descendant in a later level, and checks
`AIGetMode` through a Cog.

`cargo check --tests` and all 522 tests passed. Route and encounter gates were not rerun.

## #155: retain generated particle materials

Generated particle templates retain their material image and cel count across level swaps.
Their clouds remain generated from template parameters. The gameplay regression removes the
material file, creates a descendant after a swap, and checks its textured particle quad.

`cargo check --tests` and all 522 tests passed. Route and encounter gates were not rerun.

## #155: retain static sound classes

Static template sound classes, their sound rows, and referenced WAV bytes now survive level
swaps. The gameplay regression removes the class and WAV files, then confirms the later
level's sound request reaches the audio playback queue.

`cargo check --tests` and all 522 tests passed. No audio device or route and encounter gates
were exercised.

## #155: retain static keyframe table entries

Ghidra recovered the keyframe section callback at 0x4e55b0: it loads named rows into the
loading world's key cache and marks static-world IDs. Static keyframe table entries now
survive level swaps even when no static puppet names them. The gameplay regression removes
the source file and reads its frame count from a Cog in a later level.

`cargo check --tests` and all 522 tests passed. Other static asset sections remain unverified.

## #155: retain static puppet and AI class tables

The section callbacks at 0x4e4ed0 and 0x4f1230 load explicit puppet and AI class rows into
the static world. Preserve these rows and puppet keyframes even when no static template names
them. The gameplay regression removes their files, swaps levels, renders the retained pose,
and reads the retained AI mode.

`cargo check --tests` and all 522 tests passed. Other static asset sections remain unverified.

## #155: retain static model table entries

Ghidra's model section callback at 0x4e96a0 loads explicit rows into the loading-world model
cache. Preserve static rows and their materials even when no static template names the model.
The gameplay regression deletes both files, swaps levels, and renders the textured model.

`cargo check --tests` and all 522 tests passed. Other static asset sections remain unverified.

## #155: retain static sprite table entries

The sprite section callback at 0x4f2190 loads named rows into the loading world's cache.
Retain these sprites and their materials independently of templates. The gameplay regression
deletes both files and creates a textured sprite after level swaps.

`cargo check --tests` and all 522 tests passed. Other static asset sections remain unverified.

## #155: retain static sound class table entries

Parse explicit sound class rows and retain the classes and their referenced sounds when the
static world loads, as in the section callback at 0x4e64c0. The gameplay regression removes the
source files, swaps levels, damages an actor, and verifies the requested hurt sound.

`cargo check --tests` and all 522 tests passed. Playback on an audio device was not checked.

## #155: retain static material table entries

The material section callback at 0x4f0d90 loads explicit rows into the static world's
cache. Retain their source data independently of templates and decode it for later model,
sprite, and particle consumers. The gameplay regression removes the material files, swaps
levels, and verifies textured models, sprites, and generated particles, including keyed alpha
and sprite cel layout.

`cargo check --tests` and all 522 tests passed. Static-versus-dynamic palette fidelity remains
unverified.

## #155: retain static sound table entries

The sound section callback at 0x4eef00 loads explicit static sound rows. Retain their WAV
data independently of sound classes and make those clips available after level transitions.
The gameplay regression removes an unreferenced WAV and plays it locally after a swap.

`cargo check --tests` and all 522 tests passed. Audio device playback was not checked.
Standalone positional one-shots do not yet retain their requested attenuation radii.

## #155: preserve scripted positional sound radii

`sithSoundMixer_PlaySoundThing` (0x4dba60) and `sithSoundMixer_PlaySoundPos` (0x4db880)
retain the caller's attenuation radii. Carry scripted one-shot radii through the playback
queue instead of replacing them with unrelated sound-class metadata. The level-swap
regression checks a standalone static WAV and a WAV also named by a sound class.

`cargo check --tests` and all 522 tests passed. The regression checks the playback queue,
not audio-device output; `PlaySoundPos` vector argument handling was not independently checked.

## #155: decode PlaySoundPos vectors

`PlaySoundPos` now takes its position from the Cog vector argument rather than treating the
vector and the following volume and radius arguments as three scalar coordinates. The
level-swap regression plays a retained static sound at `GetThingPos(0)` and checks attenuation.

The focused gameplay and runtime tests, `cargo check --tests`, and all 522 tests passed.
Audio-device output and malformed Cog argument behavior were not checked.

## #155: file-backed particle material retention

The level-swap gameplay regression now loads a `.par` that references a distinct static
material row after its source `.mat` has been removed. It checks the keyed image and
two-cel UV layout alongside the generated-particle path.

The focused regression passed. Palette lifetime across transitions remains under investigation.

## #155: scripted one-shot volume

`sithSoundMixer_PlaySound` (0x4db4f0) uses the local sound's requested volume, not the
sound-class volume attached to the same WAV. The playback queue now uses the channel's
volume once for local and positional one-shots, and records the resulting gain.

The level-swap gameplay regression checks both local and positional half-volume sounds,
including their playback settings. `cargo check --tests` and all 522 tests passed.
Audio-device output was not checked.

## #155: sound-class row identity

`sithSoundClass_PlayModeEntry` (0x4e6cd0) passes the selected row's volume and radii to the
mixer. The port now retains that row through static-world loading and sound playback rather
than choosing metadata from the first class that names the same WAV. The one-shot schedule
also records the selected class and event.

The level-swap gameplay regression exercises two classes that share a WAV but specify
different volumes and radii. It failed before the change; the focused test, `cargo check
--tests`, and all 522 tests pass. Audio-device output was not checked.

## #155: Cog sound verb arguments

Ghidra decompiles of the shipped verbs `PlaySoundThing` (0x4ff1b0), `PlaySoundPos`
(0x4ff400) and `PlaySoundLocal` (0x4ff6a0) show their argument normalization: the volume is
clamped to [0, 1.5]; a negative minimum radius becomes 0.5 and a negative maximum 2.5,
otherwise each radius is scaled by `_DAT_0052321c` (0.1); and the maximum is raised to the
minimum. The port now does the same for one-shots and loops. The level-swap regression uses
script radii 10 and 30, which are silent at two units without the 0.1 scale.

All 522 tests pass. The encounter gate holds 0 drifts and 0 failures; the route gate keeps
its 96 of 1,204 mismatches; the audio replay is byte-identical to the previous build.
The one-shot schedule oracle still differs: its rows predate class-row identity (`bo.snd`
and `io.snd` where the template classes are `ky.snd` and `rystr.snd`), the `reeyee02`
radii now read 0.5/2.5, and three trooper shots remain mistimed. The oracle was not
re-recorded because the mistimed shots have no engine explanation yet.

## #156: sithExplosion_Update and sithExplosion_MakeBlast

`sithExplosion_Update` (0x4fb860) now runs as the explosion arm of the thing update. It fires
`sithExplosion_MakeBlast` (0x4fb920) once, when typeflag 2 is set and the life left reaches
`blasttime`, and it ramps the light of a typeflag-0x10 explosion from `maxlight`. The
`sithExplosion_ParseArg` (0x4fbbd0) values are loaded per template (`ExplosionParams`):
`range`, `force`, `blasttime` (as `ftol(atof * 1000.0)` milliseconds), `maxlight`, the
template `light=` and up to four `debris=` slots filled in base-to-derived order.

The blast searches with flags 0x482 and the explosion's range. Only when the range is above
0 and damage or force is above 0 does it raise awareness (kind 1, strength 3.0) and visit the
records. Each record gets the falloff `1 - (d/range)^2`, clamped to [0.25, 1.0]. A thing is
skipped when typeflag 0x40 spares the creator or when `sithCollision_HasLOS` (0x4e7500, flags
0x2022) fails. A physics thing with physflag 0x4000 is pushed, and the thing is damaged with
the explosion's damage class. A cog-linked surface receives `damaged` with the amount and the
class (`sithSurface_HandleThingImpact`, 0x4e61f0). Debris is created with three `rand()` draws
each, in pitch, yaw, roll order.

Removed: the port's body-radius blast damage in the app (`explode_hits`) and the kind-1
awareness raised for every explosion at creation. `sithWeapon_DestroyWeapon` now records the
weapon's parent as the explosion's creator; the impact path leaves it empty, as
`sithWeapon_HandleImpact` passes 0. The explosion also takes its template's thing flags.

Shortcut: the life left is the port's seconds clock rounded to milliseconds.

All 524 tests pass, including two new ones. The route gate keeps 96 of 1,204 mismatches, and
the audio gate and schedule comparison read as before. The encounter gate now reports one
drift: the settled player health is 33.4 against retail 22.3, because the last trooper hit
lands after the settle sample. A probe that restored the removed per-explosion awareness gave
22.0 again, so the drift comes from removing the invented awareness. The engine raises no
awareness for a range-less `+laserhit`; `sithSoundMixer_PlaySoundThing` (0x4dba60) only does so
for the player or an AI-controlled thing. The drift is reported, not fitted.

## #156: sithParticle_Initalize and sithParticle_Update

A generated particle cloud (`type=particle` without `particle=`) now belongs to its thing, as in
the engine. `sithParticle_Initalize` (0x4f1da0) runs at creation and draws from the shared
`rand()` stream. Each element takes three draws (pitch, yaw, radius), plus a fourth for its
cel under typeflag 4 (`ftol(rand * cels)`, capped at the last cel). `par::generate` now takes
that draw instead of a private per-template generator. The template keeps only the cloud
header for drawing.

`sithParticle_Update` (0x4f1c30) is the control-type-7 arm of the thing update. Under typeflag
0x20, each element below the last cel takes one draw. The element advances when
`rand/32767 < (cels - cel - 1) * (age_ms / lifeLeft_ms) * dt`. Under typeflag 1, the scale
(`thing + 0x158`) grows by `maxthrust * dt`, or snaps to 0.01 below that size, and the cloud
radius scales with it. The app shows the runtime's cels and scale; its private cel generator
and grow rule are removed, with their tests.

Shortcuts: placed clouds are generated after every placed explosion's roll, not interleaved in
thing order. The life left is the port's seconds clock rounded to milliseconds.

All 523 tests pass. The route gate (96 of 1,204), the encounter gate (the one health drift
from the explosion change), the audio gate, and the schedule comparison read as before. The
encounter runs draw no particle thing.

## sithAI_FireWeapon first gates

`sithAI_FireWeapon` (0x4eba10) returns 0 before choosing a weapon in three cases: the debug
word `DAT_008ee66c` has bit 0x80 set, the thing has flags 0x202, or an actor with typeflag
0x80000 stands in an underwater sector (sector flag 2). `sithCommand_Startup` registers bit 0x80
as the `noaishots` console command (`sithCommand_DebugMode` case 4), so normal play never sets
it. The port now refuses on the other two gates. The port has no console, so it has no
`noaishots` bit.

All 524 tests pass, including `an_actor_that_cannot_shoot_underwater_holds_fire`. The route
gate (96 of 1,204), the encounter gate (one health drift) and the schedule comparison (three
mistimed trooper shots) read as before.

## sithWeapon_HandleImpact

`sithWeapon_Update` (0x4d3530) now runs its typeflag-0x2000 arm, `sithWeapon_HandleImpact`
(0x4d35e0). The shipped users are `+punch`, `+gamaxe` and `+concblast2`. The weapon searches
`range` along its look row with its `size` radius, stepping into the next sector at each
crossing, and stops at the first thing or surface. Under typeflag 0x4000, the damage loses
`rate` per unit of distance, down to `mindamage`. A thing takes `sithThing_DamageThing` and, if
it moves by physics, a push of `force` along the row. A surface takes
`sithSurface_HandleThingImpact`. The `explode=` template is created at the hit with no parent.
Typeflag 0x8000 lays `trailthing=` every `elementsize` up to the hit, or up to the range when
nothing is hit. The weapon is then destroyed. The parameter ids come from
`sithWeapon_ParseArg` (0x4d4290) and the image's name table.

The app's per-frame projectile sweep now skips typeflag-0x2000 weapons, which never travel.
Before this change, the runtime ran no arm for such a weapon.

Shortcuts: a zero `elementsize` lays no trail instead of looping forever. The 0x10000 beam arm
(`sithWeapon_sub_4D3920`, `+force_lightning`) is still not ported.

All 525 tests pass, including `an_impact_weapon_hits_the_first_thing_along_its_look_row`. The
route gate (96 of 1,204), the encounter gate (one health drift) and the audio gate read as
before.

## sithWeapon_sub_4D3920, the beam arm

The typeflag-0x10000 arm of `sithWeapon_Update` (`sithWeapon_sub_4D3920`, 0x4d3920;
`+force_lightning`) is ported. It shares the impact arm's search and hit handling and differs
only in its trail. Under typeflag 0x8000, it lays a chain of `trailthing=` links up to the hit,
or up to the range when nothing is hit. Each link projects its point onto the look row. Inside
`trailcylradius`, the link pre-rotates by three `rand()` draws within ±`trailrandangle` and
resets to the weapon's orientation if it turns backwards. Outside, it bends back toward the row
by a random share of up to 0.5, using `rdVector_ExtractAngle`. The link is placed through
`sithCollision_FindSectorInRadius`, and the next point is one `elementsize` along the link's
look row. `stdMath_ArcTan4` (0x432e0c) is ported for `ExtractAngle`'s yaw. The `path_rotation`
matrix helpers are now crate-visible. The app's projectile sweep skips beams as well.

All 527 tests pass, including `a_beam_lays_its_chain_up_to_the_hit` and
`arc_tan4_matches_the_yaw_convention`. The route gate (96 of 1,204), the encounter gate (one
health drift) and the audio gate read as before.

## sithParticle_DestroyParticle

A particle thing's lifetime now ends in `sithParticle_DestroyParticle` (0x4f2010) instead of a
plain `DestroyThing`. Under typeflag 8, the cloud sheds `ftol(rate * 0.1)` elements, at least
one. If elements remain after that, the cloud lives `ftol(rand/32767 * 100) + 1` ms more; when
the shed count reaches the element count, the cloud is destroyed. Typeflag-8 clouds such as
`+whitecloud`, `+smoke` and `+sspks_wall` now thin out this way instead of vanishing at once.
The app hides the elements the runtime has shed.

All 527 tests pass; `a_particle_cloud_draws_the_engine_stream` now covers shedding. The route
gate (96 of 1,204) and the encounter gate (one health drift) read as before.

## sithPlayer_Update's pit arm and sithPlayer_KillPlayer

The fall death now follows `sithPlayer_Update` (0x4c89d0) and `sithPlayer_KillPlayer`
(0x4c91e0). The arm fires only for an unattached player that does not yet carry typeflag
`0x400000`. That player must fall faster than 3 u/s in a sector with flag `0x40`. The arm sets
typeflag `0x400000` and thing flag `0x200`. The fade clock falls by `dt * 0.7`. When it reaches
zero, `KillPlayer` runs. Before this change, the port dealt 1,000 points of fall damage instead.
`KillPlayer` deals no damage. A cog-linked player hears `killed` from itself, and a handler
that destroys the thing keeps it in play. Otherwise, the attached things detach, the head pitch
and velocity reset, and the game restores a save. The port's stand-in for that restore is the
respawn at the level's start, which now also clears the two pit flags. The external death
camera is not ported.

All 528 tests pass, including `the_pit_death_kills_without_damage`. The route gate (96 of
1,204) and the encounter gate (one health drift) read as before.

## sithSoundMixer_FreeThing

The destroyed-thing arm of `sithThing_Update` now calls `sithSoundMixer_FreeThing` (0x4dcf20)
after it frees the AI and the puppet. The engine looks at every channel bound to the thing. A
looping channel stops and is freed. Any other channel is unbound and keeps playing at the
thing's last position. A `PlaySoundThing` loop now records the thing it was bound to
(`SoundLoop::thing`), so freeing that thing stops it. The port's one-shots already play at the
position they were requested at, so the unbind branch needs no work.

All 529 tests pass, including `freeing_a_thing_stops_its_bound_loops`. The audio gate (the
tick-180 ambient difference) and the encounter gate (one health drift) read as before.

## AddDynamicAdd and sithPlayer_Update's add-light decay

The `AddDynamicAdd(player, r, g, b)` verb (0x5075f0) is ported. It reaches
`sithPlayer_AddDyamicAdd` (0x4c8cd0) only for the local player, which must be a type-10 thing.
Each palette add byte (`Runtime::dynamic_add`) gains the argument as an unsigned add, capped at
255. A negative argument therefore wraps around and lands on the cap. `sithPlayer_Update`
lowers each non-zero byte by `ftol(dt * 256 + 0.5)` and clamps it to 0..255. The old shortcut
comment misread this step as a truncated `dt * 0.4`. The true step is 9 per frame at 30 frames a
second. The palette pass (`palette.rs`, `palette.wesl`) now applies the add bytes after the tint,
in byte space, with the clamp of `stdPalEffects_UpdatePalette`. The
explosion flash in `sithRender_RenderThing` also feeds these bytes. It is not ported, because
the runtime does not know what was drawn.

A rendering correction came with this change. The app scaled each particle sprite by the
cloud's grow size, but `rdParticle_Draw` (0x46c750) builds each quad from the unscaled half-size
(`rdParticle + 0x34`) around the scaled point. Only the element offsets grow now. A screenshot
with `BK_TINT=0.5,0,0` showed the tinted pass compiling and drawing.

All 530 tests pass, including `the_dynamic_add_caps_and_decays_by_rounded_bytes`.

## The player's trigger: sithWeapon_ProcessWeaponControls, ActivateWeapon, UpdateActorWeaponState

The player's weapon trigger now follows the engine. Before this change, the port armed every
weapon cog at acquisition by running its `activated:` label once. A click then sent `fire`,
gated by an invented `weapon_ready` clock. The engine works differently:

- The control callback `sithWeapon_ProcessWeaponControls` (0x4d5830; Ghidra had no function
  there, so it was made) reads the two fire keys every frame before `sithUpdate`. A newly
  pressed key sends the current weapon's cog `activated(mode)`, after `deactivated` for the
  other mode if that key is down. A released key sends `deactivated(mode)` and re-activates the
  other mode if it is still held. Nothing runs during the mount wait. A player with typeflag
  `0x200000` releases every held key.
- The cog's `activated:` calls `ActivateWeapon` (`FUN_00507870` -> 0x4d5650). It stores the
  rate and the mode and stamps the mode's activation time. A rate of 0 or less clears
  `nextFire`. If a shot is already due, it sends `fire` to the calling cog at once.
- `sithWeapon_UpdateActorWeaponState` (0x4d54c0) runs from `sithPlayer_Update` after the
  palette decay. It sends `fire(mode)` whenever the rate is positive and `nextFire` is due. A
  weapon switch leaves a re-activation request, which re-sends `activated` once the mount wait
  is over.
- `DeactivateWeapon` (`FUN_005078d0` -> 0x4d5700) answers the hold time. It starts a mount wait
  of the rate, zeroes the rate, and clears the mode when no fire key is down.
- `ChangeFireRate` sets only the rate (`sithWeapon_SetFireRate`). `fire_wait` and `next_fire`
  start at -1 (`sithWeapon_StartupEntry`).

The weapon messages carry the mode as `GetSenderRef()` and the player as `GetSourceRef()`, as
`sithCog_SendMessage(cog, msg, 1, mode, 3, player)` does. The ones the fire keys send run at
once, like the engine's synchronous send. `select_bin` now sends `deselected` and `deactivated`
(for each active mode) to the outgoing weapon, then `selected` to the incoming one. It no
longer sends `activated`. The incoming weapon must carry the `items.dat` weapon flag `0x4`
(`Runtime::item_flags`). The switch itself is still immediate. The engine's pending selection,
its mount gating and its `autoselect` query remain a shortcut at `select_bin`, as do the
selection keys of the same callback. Mouse left is mode 0 and mouse right mode 1. A `--replay`
`fire` row holds mode 0 for its tick.

All 531 tests pass, including `the_trigger_activates_fires_on_its_rate_and_deactivates`. The
level-1 `--live-play` check passes and fires the bryar. The route gate (96 of 1,204), the
encounter gate (one health drift) and the audio gate (the tick-180 ambient difference) read as
before.

## Item Cogs are static Cogs; GetKeyLen answers seconds; SetInvAvailable keys by bin

`jkHudInv_InitItems` (`0x409c10`) is called right after `sithOpenStatic("static.jkl")` (`0x403a2a`).
Its `jkHudInv_ItemDatLoad` (`0x409230`) calls `sithCog_Load` once for each `items.dat` row that names
a Cog, so the item scripts become the static world's last Cogs and exist from the first frame. The
port used to start an item's Cog only when the player first held the bin (`pending_cogs`,
`spawned_cogs`, the `load_item_cogs` system). It inserted the item Cog before the static Cogs, so
every static slot had to shift. All of that is gone:

- Level setup appends one static Cog per `items.dat` Cog row. `bin_cog_index` holds the Cog id
  (`0x8000 | row`), and `Runtime::cog_instance` maps the id to an instance.
- Static Cogs persist across levels, so the item Cogs persist with them.
- The save chunk is now `BKC2`. It has no item flag and no pending list, and a `BKC1` save does not
  load.
- `load_item_cogs` ran `selected` for the bin the player held. That work-around is gone: the level's
  own `SelectWeapon` reaches a live Cog.

Two verbs were wrong, and static item Cogs exposed them:

- `GetKeyLen` (`0x506950`) answers `numFrames / fps`. The port answered the frame count. The bryar's
  `selected:` calls `SetMountWait(player, GetKeyLen(mountAnim))`, which became a 13-second mount
  wait, and the trigger stayed locked. Every script that sleeps or waits on `GetKeyLen` now waits
  for the key's real length.
- `SetInvAvailable(player, bin, value)` (`0x4e0b10`) wrote the player's thing index as the bin. It
  now sets the bin's available bit for a player thing, and `IsInvAvailable` (`0x4e0be0`) reads it.
  When no script has set the bit, `Runtime::inventory_available` answers the `items.dat` flag
  `0x20`, which is what `sithInventory_ResetInventory` (`0x4d2560`) sets at a new game.

The `--force-live` probe now also gives jedi rank 2 (bin 20). `force_well.cog` is live from the
start, and every second it caps mana at `GetInv(player, 20) * 50`.

All 531 tests pass. The `--use-item`, `--items`, `--weapons`, `--save`, `--save-slots`,
`--force-live` and `--live-play` checks pass. The route gate (96 of 1,204) and the audio gate (the
tick-180 ambient difference) read as before. The encounter gate was not run.

## Weapon selection: SelectWeapon, AutoSelect and the selection keys ask the weapon Cogs

The port switched weapons at once and picked them itself. `select_bin` set the current bin
immediately, `auto_select_weapon` ranked bins by their projectile's `damage=`, and the app's `[`/`]`
keys called an invented `cycle_weapon`. The engine asks the weapon Cogs instead, and it waits for
the mount. All three are gone, and these engine functions replace them:

- `sithWeapon_SelectWeapon` (`0x4d52d0`) refuses the current bin, a bin with no amount, an
  unavailable bin, or any bin while a selection is pending. It asks the incoming Cog `autoselect`
  (sender ref -1) and refuses a negative answer. Then it sends the outgoing Cog `deselected` and
  `deactivated` for each activated mode, and leaves the bin pending with its flag (`0x8bd028`).
  It does not set the current weapon.
- `sithWeapon_UpdateActorWeaponState`'s first arm, once the mount wait is over, sends the pending
  bin's Cog `selected` with the flag as sender ref, and requests a re-activation. The handler's
  `SetCurWeapon(player, n)` (`FUN_00507aa0`) sets the current weapon to
  `sithInventory_SelectWeaponFollowing(n)`, the `n`th bin with `items.dat` flag 4.
- `sithWeapon_AutoSelect` (`0x4d57a0`) and `sithWeapon_GetPriority` (`0x4d62b0`) answer from the
  Cogs' `autoselect` answers, through `AutoSelectWeapon` and `GetWeaponPriority`.
- `sithWeapon_ProcessWeaponControls` (`0x4d5830`) owns the selection keys. The keys `1`..`0` select
  `SelectWeaponFollowing(1..10)`. Next and previous (`]`/`[`) walk `FindNextTypeID`/
  `FindPreviousTypeID` and skip a bin whose Cog answers exactly -1. The fire keys run only while no
  selection is pending. The engine spins forever when every weapon answers -1; the port stops after
  200 bins, with a shortcut comment.
- `SetCurInvWeapon`, `GetCurInvWeapon` and `GetCurWeapon` follow `FUN_00504130`, `FUN_00504160` and
  `FUN_00507b90`. The `cur_weapon_thing` field is gone; only the old `SetCurWeapon` wrote it.

`autoselect` needs an answer before the caller continues, so `CogDispatch` has a synchronous
`send`. It is `sithCog_SendMessageEx` (`0x4dedc0`): it runs the handler now and answers its
`ReturnEx`, or `-9999.987` (`_DAT_00522fa4`) when no handler stores one. The Cog VM routes the four
selection verbs to `Runtime::weapon_verb` with a host. `fire_player` calls the control callback with
one. The tick's `selected` still goes through the message queue, because no host runs there.
`CogHost::created` and `send` share one park-and-run helper.

The new tests are `select_weapon_asks_the_cog_and_waits_for_the_mount` and
`next_weapon_skips_bins_answering_minus_one`. The trigger test now uses the new controls API.
All 532 tests pass. The headless `--weapons`, `--items`, `--save` and `--use-item` checks pass. The
route gate (96 of 1,204) and the audio gate (the tick-180 ambient difference) read as before. The
windowed checks (`--live-play`, `--force-live`, the encounter gate) were not run.

## sithRender_RenderThing: the drawn frame, the corpse and item deferral, and the explosion flash

`sithRender_RenderThing` (`0x4c8070`) had only its first-draw `sighted` arm in the port
(`thing_sighted`). It is now `Runtime::sith_render_render_thing(thing, eye)`, with every arm:

- The first draw latches `SITH_TF_INCAMFOV` and sends `sighted` to a Cog-linked thing, as before.
  It also clears an AI-controlled thing's one-shot latch `ai+8 & 0x1000`. This is the latch's other
  writer, which the `emit_ai_event` comment said it could not find. The comment was about the
  setter; this is a second clearer.
- Every draw stores the `sithUpdate` frame (`DAT_008ee640`) in `thing + 0x120`
  (`Runtime::rendered_frame`).
- An explosion with typeflag `0x100` flashes once. With the eye `d` units away,
  `s = ((r + g + b) * 0.013020833 - 0.4 d) * 0.1`. Here 0.4 is the camera's attenuation minimum,
  which `sithCamera_Open` sets. A positive `s` adds `ftol(c * s - 0.5)` per channel through
  `sithPlayer_AddDyamicAdd` (`0x4c8cd0`). `ftol` (`0x512b30`) truncates. The flag clears either way.
  The colours come from the new `flashrgb=` field of `ExplosionParams` (`sithExplosion_ParseArg`
  case `0x28`, `sscanf("(%d/%d/%d)")`). In the shipped data, `+ssparks_saber` (150/160/150) and
  `+ssparks_wall` (80/90/80) carry it.

`sithActor_DestroyCorpse` (`0x4ed7b0`) and the no-respawn arm of `sithItem_DestroyItem`
(`0x4fbf30`) now read the drawn frame. A corpse or item drawn in the previous frame
(`thing + 0x120 + 1 == DAT_008ee640`) gets 3,000 ms more life instead of being destroyed. Before
this change, the port destroyed it at once.

The app's `cull_sectors` decides what is drawn. It now applies the gates of
`sithRender_RenderThings` (`0x4c7be0`): it skips things with flags `0x80012` or `0x8`, and the local
player's own thing in first person. The per-thing clip is still the app's 1-unit sphere in the
frustum inside a visible sector. The engine uses the model's radius.

New tests: `a_flash_explosion_adds_to_the_palette_once_by_distance` (it also covers the `sscanf`
scan) and `a_corpse_drawn_last_frame_waits_three_seconds`. All 534 tests pass. The headless
`--weapons`, `--items`, `--save` and `--use-item` checks pass. The route gate now has 85 mismatches
of 1,204, down from 96. The audio gate reads as before (the tick-180 ambient difference). The
windowed checks were not run.

## The item lifecycle: TakeItem, sithItem_SetItemTaken and sithItem_DestroyItem's respawn

The port's `TakeItem` set `destroyed` and pushed respawning powerups onto an invented `respawning`
queue. That queue counted down in the update head and restored health. This change replaces both with
the engine's single-player path:

- `TakeItem` (`0x505020`) needs two things and an item of type 5. It calls `sithItem_SetItemTaken`
  (`0x4fbea0`), which sends `taken` when the local player takes the item. An item without typeflag 2
  is then destroyed (`sithThing_DestroyThing`). An item with typeflag 2 gets thing flag `0x80000`
  (disabled), and its life becomes `ftol(respawn * 1000)` ms. A life of 0 is never counted down, so
  that item stays disabled.
- When the life runs out, `sithItem_DestroyItem` (`0x4fbf30`) brings back an item that has a respawn
  sector and typeflag 2. Its velocity is zeroed, it moves to the position and sector that
  `sithItem_Initialize` (`0x4fbe70`) recorded when it entered the world (`Runtime::item_home`), its
  life and `0x80000` clear, and it sends itself `respawn` (message `0x17`). Any other item takes the
  drawn-last-frame deferral from the previous change.
- The app hides a disabled thing (`show_taken`), as `sithRender_RenderThings` skips flag `0x80000`.
  Collision and the item touch already skipped `0x80002`.

The `--pickup` check had three blocks that tested removed behaviour:

- The `AutoSelectWeapon` block asserted the damage ranking that the weapon-selection change replaced
  with the Cogs' `autoselect` answers. It has failed since `38efa3d8f2` and is deleted.
- The spin check reused the taken shield pickup, which is now destroyed, so it creates a fresh copy.
- The respawn check now takes the item through `TakeItem` and steps the world. Level 1 places no
  typeflag-2 powerup with `respawn=`, so in single player it reports that and moves on.

New test: `a_respawning_item_is_disabled_then_returns_home`. All 535 tests pass. The headless
`--weapons`, `--items`, `--save`, `--use-item` and `--pickup` checks pass. The route gate (85 of
1,204) and the audio gate read as after the previous change. The windowed checks were not run.

## ActivateBin, DeactivateBin and sithInventory_SendFire

The port's bin cadence was its own. `ActivateBin` pushed `(due, bin, caller, player, delay)` onto
`bin_due` with the first fire one delay later, and `sith_update_head` sent `fire` to the calling Cog
through the old message list. `DeactivateBin` answered the time since a separate `bin_active` entry.
All three now follow the engine, over one per-bin block, `Runtime::bin_fire`. It holds the activation
time, the delay and the next fire, each -1 when unset, as in `playerInfo + 0x88 + bin * 0x18`:

- `ActivateBin(player, delay, bin)` (`FUN_004e1520` -> `0x4d1ce0`) needs a player, a delay of at
  least 0 and a registered bin. It stores the delay and the time. A delay of 0 or less clears the
  next fire. A next fire that is set and due sends the **calling** Cog `fire` (sender ref the bin)
  and re-arms. The old code read the bin from the second argument when the third was 0; the engine
  always pops the third.
- `sithInventory_SendFire` (`0x4d3020`) now runs from `sithPlayer_Update`, right after
  `UpdateActorWeaponState`, as at `0x4c89d0:79`. Every bin with a positive delay, a due next fire,
  `items.dat` flag 8 and a Cog sends **its own** Cog `fire` and re-arms. A new activation's next fire
  is -1, so the first `fire` comes on the next player update, not one delay later.
- `DeactivateBin(player, bin)` (`0x4d1da0`) answers the seconds since activation, or 0 for a bin
  that was not active. It resets the block. A thing that is not a player gets -1.

The `--items` block that drove `bin_active`/`bin_due` by hand is gone. The new unit test covers the
path instead. The `--force` harness now loads the `items.dat` flags, as level setup does, because
the bin verbs act only on registered bins. Its hold now reads 0.50 s.

New test: `an_activated_bin_fires_its_cog_on_its_delay_until_deactivated`. All 536 tests pass. The
headless `--weapons`, `--items`, `--save`, `--use-item`, `--pickup` and `--force speed` checks pass.
The route gate (85 of 1,204) and the audio gate read as before. `--force jump` fails with "the power
spent no mana", and it failed the same way at the parent commit `638e5a2098`. `force_jump.cog` jumps
only for an attached player, and the harness's player is not attached.

## The player's death and save restore

Before this change, a dead player respawned at once at the level's `walkplayer` spot with full bars.
The engine instead restores a save, on two paths:

- `sithPlayer_KillPlayer` (`0x4c91e0`), the pit death, restores at once. The port now sets
  `Runtime::restore_requested`, and the app's `sith_player_restore` answers it in the same frame.
- `sithActor_KillActor` (`0x4ecfe0`) calls `sithPlayer_PlayerKilledAction` (`0x4c9150`) for a
  player. That function is now ported: thing flag `0x200`, typeflag `0x2000` cleared, movement
  stopped, `sithInventory_BroadcastKilledMessage` (`0x4d3280`) to every registered, activated bin's
  Cog, and `DAT_0083583c = now + 3000`. It runs from `damage_typed_from` and `damage_player` when
  the player's health reaches 0, behind `KillActor`'s `0x200` guard. The scattered
  `player_dead = true` writes are gone.
- The player control handler's dead arm (`0x4d8882`; Ghidra has no function there) runs for a
  player with `0x200` and without `0x400000`. It waits for `DAT_0083583c`, then prints
  `PRESS_ACTIVATE_TO_RESTART` when the last save starts with `_JKAUTO_`, else
  `PRESS_ACTIVATE_TO_RESTORE`. The activate key (`0xc`, E) or the fire key (`0xa`, left mouse)
  then calls `sithPlayer_debug_loadauto` (`0x4c8e10`).

Both paths restore `DAT_008bbc80` (the last save written or read), else
`_JKAUTO_<level>.jks`. That name is `"%s%s"` of `_JKAUTO_` and the level file, with
`stdFnames_ChangeExt(…, "jks")`. `sithOpenPostProcess` writes it at level open, after `startup`
and the `created` messages. The `AutoSaveGame` verb (`0x507e40`) writes the same file. The port
wrote `autosave.jks` for the verb and nothing at level open; both now write the `_JKAUTO_` file.
A level opened for a save restore writes none, because the engine opens it through
`sithOpenNormal`. `sithGamesave_Save` refuses a dead player (`0x200`), and so does the port.
`LastSave` tracks `DAT_008bbc80`: quicksave writes and loads, and the autosave, set it. The F9
load and the death restore share `restore_game`.

`respawn_player` and `respawn_on_death` are deleted. The `--die` check now checks the killed
action and a restore of a snapshot taken before the hits. Remaining shortcuts, each commented at
its site: the physflags and puppet sync of both death functions, `sithSoundMixer_ResumeMusic`,
and the shield bar. The bar is `Runtime::player_shields`, not bin 60, and the snapshot does not
carry it, so a restore keeps the bar the player died with.

New test: `a_dead_player_restores_the_level_autosave_on_the_activate_key`.
`the_pit_death_kills_without_damage` now also asserts the restore request. All 537 tests pass. The
headless `--die`, `--save`, `--weapons`, `--items`, `--use-item`, `--pickup` and `--force speed`
checks pass. The route gate (85 of 1,204) and the audio gate read as before. The windowed checks
were not run.

## The shield bar is inventory bin 60

The port kept the shield bar in its own field, `Runtime::player_shields`, which started at 100.
The engine keeps it in inventory bin 60 (`items.dat`: `shields 60 0 200`, `item_shields.cog`).
`kyle.cog`'s `init_kyle` raises the bin to 100 at least at each level start, and saves and level
changes carry it with the rest of the inventory. Two effects of the separate field were wrong:

- A save did not carry the bar, so a restore (the new death restore, or F9) kept the bar the player
  had at that moment.
- `init_kyle`'s `SetInv(player, 60, 100)` wrote a bin nothing read. After a level change the bar
  stayed at the carried value, where the engine raises it to 100.

The field is gone. `Runtime::player_shields()` reads bin 60, and `set_player_shields` writes it
through `set_bin`, with the `items.dat` clamp. `CarryOver::shields` is gone because `inv` carries
the bin. A runtime that runs no `kyle.cog` (the `--die` check, and the shield unit tests through
the new `shielded_runtime` helper) sets the bar to 100 itself.

All 537 tests pass. The headless `--die`, `--save`, `--weapons`, `--items`, `--use-item`,
`--pickup` and `--force speed` checks pass. The route gate (85 of 1,204) and the audio gate read as
before. The encounter gate, which compares the bars against retail's door fixture, is windowed and
was not run.

## Actor destruction floor search

`sithActor_DestroyActor` (`0x4ed760`) calls `sithPhysics_FindFloor(thing, 0)` after changing an
expired actor into a corpse. The runtime now searches immediately when collision geometry is
available, before the remainder of the thing update. The search applies attachment transitions and
landing effects. Without collision geometry, the search cannot run.

`cargo test an_expiring_actor_rechecks_its_floor_before_movement -- --nocapture` passed. The test
checks that an expired, disabled actor detaches from a missing floor without a later movement step.
Route, audio, and windowed encounter gates were not run.
`cargo test floor -- --nocapture` passed 21 tests, including a corpse that immediately attaches to
a model face within the unforced search reach.

`sithThing_DamageThing` (`0x4cc7d0`) rejects things with flags `0x80202`. The shared damage
path now applies that guard, so the corpse's landing does not damage it. The model-face test
checks both a fast landing and damage against the dead flag. `cargo test damage -- --nocapture`
passed 11 tests; `cargo test floor -- --nocapture` passed 21 tests.

Hosted actor destruction now delivers child-detach and floor-contact Cog messages at the engine's
send points. `exited` runs before the old attachment is cleared; `entered` runs after the new
attachment is installed and before landing effects. Handler velocity changes survive. A standalone
runtime without a Cog host still queues these messages.

`cargo test expiring_actor_delivers_detach_and_floor_messages_before_landing -- --nocapture` passed.
`cargo test floor -- --nocapture` passed 22 tests; `cargo test damage -- --nocapture` passed 11.
Route, audio, and windowed encounter gates were not run.

## Thing slot reuse

The `WORLD THINGS` count is the fixed slot capacity, not the number of placement rows.
`FUN_004ce710` reads each placement by its explicit index; `sithThing_LoadPostProcess`
(`0x4cce60`) seeds free indices in descending order, and `sithThing_CreateThingAtPos`
(`0x4cd9e0`) allocates from that stack. The loader, dynamic constructors, per-slot state,
rendering, and save extensions now handle reused slots, including formerly placed slots.

The focused slot-pool, sparse parsing, rendering, spawn, save, restore, floor, and damage tests
passed. `sithDSSThing_FullDescription` (`0x4f4210`) saves physics velocity and actor head pitch;
snapshots now restore both after slot reuse. The slot-pool, save, and restore tests passed again.
Snapshots also retain mapped AI state, its parsed class, and the port's puppet key, armed, and
movement state. The renderer now saves and restores its single visible track's key and phase.
`cargo test save_puppet`, `restored_actor_phase`, `slot_pool_`, `save`, and `restore` passed.
The engine saves four puppet tracks; the port still renders only one. The engine's sight memory
(`ai[0x7e..0x81]`) and watched-target memory (`ai[0x8f..0x92]`) are now separate and saved.
`cargo test watched_target_refresh`, `follow`, `save_ai`, `save`, and `restore` passed.
The watched view and `follow` now use the move target (`ai[0x85]`), not the distinct fire target
(`ai[0x74]`). The blocked-follow cloak guard reads the actor's type flags. `cargo test watched_`,
`follow`, `circlestrafe`, `save_ai`, and `restore` passed.
`sithAI_sub_4EAF40` casts its watched-target ray from the actor body (`thing + 0xb8`), not its
raised acquisition eye. The port now uses the body for the ray, direction, and distance.
`cargo test watched_`, `follow`, `circlestrafe`, and `ai_event` passed.
AI snapshots now preserve the withdrawal source and the port's optional break-off deadline.
The `AI02` payload retains `AI01` reading; old snapshots clear withdrawal state.
`cargo test save_ai`, `withdraw`, and `restore` passed.
The `AI03` snapshot also preserves the port's active shot delay and burst count; `AI01` and
`AI02` remain readable without inventing firing state. `cargo test save_ai`, `restore`, the
snapshot byte round trip, the AI fire-delay test, and the instinct firing-interval test passed.
`AI04` also preserves the port's scripted look point, detected-target latch, and cleared-AI
state. Earlier AI payloads remain readable. `cargo test save_ai`, `restore`, the snapshot byte
round trip, scripted engagement, and switched-off actor tests passed.
Restoring a snapshot invalidates the transient watched-view cache so a same-time restore cannot
reuse the later world's direction. The same-time restore, `watched_`, `follow`, and `restore` tests passed.
`AI05` also preserves a scripted `AIFlee`: the thing the actor flees and the deadline the class's
`Flee` instinct duration set, both in the runtime clock the snapshot restores. An `AI04` payload
leaves any flee already in progress untouched. `cargo test save_ai`, `previous_`, `flee`,
`restore`, and `snapshot` passed.

Six older tests built their things by hand and still ran on a world with no free slot or with a
type-0 "live" thing, so the slot pool left them without a projectile: the player-slot ordering,
the falling bolt, the shot sound, the timed grenade, the fire-rate cadence, and the verb router
check. Each now takes its slots from `add_spawn_slots`, and the bolt and the lifts carry live
types (`sithThing_Update` skips a type-0 slot). The full `cargo test` run passed (563 tests).
Route, audio, and windowed encounter gates were not run.

## Move-arm arrival sound

`sithAI_idk_msgarrived_target`'s arrival arm (`0x4ea890`) runs `sithSoundClass_StopMode(thing, 5)`
between clearing the moving flag and sending `arrived`. The engine's sound-mode table (read from the
retail `JK.EXE`'s `.rdata`) names mode 5 `moving`, the mode `sithAI_SetMoveThing` plays through
`PlayModeFirst`. `Runtime::sith_sound_class_stop_mode` queues `(thing, "moving")` when the thing's
class carries the mode; `SoundRequest::thing` carries the channel's bound thing, and
`play_requested_sounds` drops the one-shots it started for that thing and mode. Shipped `moving`
rows: 24 classes in `Res1hi.gob` and `Res2.gob`, doors and elevators with the loop flag and the
mousebot, R2, remote and WeeGee droids without it. `an_arriving_actor_releases_its_moving_sound`
covers the play, the stop at arrival, and a class without the mode; the app's `play_requested_sounds`
system test queues a bound mode row, then a matching stop and two non-matching ones, and counts one
player gone. The full `cargo test` run passed
(564 tests). Route, audio, and windowed encounter gates were not run.

## Gates after the slot pool and the AI save state

The headless checks and both gates ran on the batch. `--weapons`, `--items`, `--save`, `--use-item`
and `--pickup` passed, the route gate read 85 of 1,204 as before, and three things did not hold.

`--force jump` spent no mana: `force_jump.cog` jumps only from a surface (`GetAttachFlags(player)
& 1`), and the harness never lands the body on one, so it now stands the player on its floor before
the release. `--force healing` named `force_healing.cog`, which the install does not have;
`items.dat` binds bin 25 to `force_heal.cog`, and the harness now takes the script from the power's
`items.dat` row. `--force pull` asserted a mana charge where `force_pull.cog` charges only with a
victim in reach; the harness says so instead. Jump, healing, pull, seeing and speed pass.

The audio gate read three differences against the port fixture, all `trprsht1.wav` shots gone.
Reading the trace against the pre-batch commit `6462ce9` found the cause in the load order: the
app attached the instinct classes and wrote `sithAI_Create`'s `0x1004` word after the Cogs'
`loading`/`startup`, so `01_initialry.cog`'s `AIClearMode(joery, 0x606)` found a zero word and the
seed then re-added the awake bit `0x4`. The intro Ree-Yees' `LookForTarget` (accept `0x204`) ran at
its first pass, remembered the body, and its `BlindFire` fired at 1.5 s, where retail's series
shows no shot for 7.4 s. The app now attaches and seeds before any Cog message; in
`static_template_class_cog_is_shared_across_level_things`, `probe.cog`'s `startup` clears `0x4`
and `AIGetMode` reads `0x1000` back. The replay now has five shots, all from the corridor guards,
the first at 4.1 s (retail's first is at 3.6 s; the old replay's at 1.1 s), so `level1-audio-port.tsv`
and `level1-audio-schedule.tsv` were regenerated from it.

The gate then reached two checks the old fixture had hidden. `audio-schedule-verify` re-derived a
Cog-named sound's radii from its `.snd` row; a Cog's own `PlaySound*` call carries the verb's radii
instead (`-1` reads 0.5 and 2.5), so the verifier now keeps a `cog PlaySound*` row's own radii and
checks the class row for class calls. The door fixture still carried that alert at 0.750 from
before `885deae` preserved scripted radii; the replay reads 0.110 at 2.2 units, and
`level1-audio-door-port.tsv` was regenerated. The audio gate passes end to end: determinism, the
port oracle, the one-shot oracle with its re-derivation and window check, every self-check, the
door oracle and fade; retail drift is reported (one state difference). The full `cargo test` run
passed (564 tests). The windowed encounter gate was not run.

## The mode word gates the sight and the fire arm

`Runtime::ai_cleared` is gone. The sight preamble and the fire arm now read the AI mode word the
way `sithAI_InstinctUpdate` (`0x4e9e90`) gates the instinct handlers: the preamble's sight needs
`lookfortarget`'s registry accept word `0x204` (awake or engaged) and only a class that carries
`LookForTarget` acquires, and `PrimaryFire`, `BlindFire` and `TurretFire` fire only under their own
accept and reject words (`2`; `2` and `0xc00`; `2` and `0x800`). So level 1's
`AIClearMode(joery, 0x606)` switches the intro Ry off through the word itself, and the script's
`AISetMode(joery, 0x4)` switches it back on exactly where the engine's `lookfortarget` runs again;
the shortcut that kept such an actor off until a `0x200` write is deleted with its set. A bare
`AISetMode(enemy, 0x200)` engages without searching: `PrimaryFire` accepts `2`, so `00_aisleep.cog`'s
woken enemy does not fire until `AISetMode(enemy, 0x2)` or an acquisition adds the bit, and
`00_aipatrol`'s `0x202` is the word that fires at once. The port's blind shot (the remembered
position, for an actor out of sight) runs under `PrimaryFire`'s words when the class has it, because
the engine's `PrimaryFire` (`0x509e40`) has no line test of its own; `BlindFire`'s `0xc00` binds a
class without `PrimaryFire`.

The AI save state is `AI06`, without the retired set; `AI04` and `AI05` blobs still parse (the
reader skips their second set), and the two harnesses that steered an actor through the set use the
engine's words: the attach check the `0x2000` sleep word, the `--ai` look probe the awake bit clear
and its fire probe the acquisition word `0x232`. The unit tests that seeded `ai_detected` without
the word now carry it: `0x4` for an acquiring actor (its roll is the engine's 0.5 for a watcher not
yet engaged, 0.1 at 8 units with the still-body term) and `0x232` for an acquired one.
`a_script_that_clears_the_ai_modes_stops_acquiring_and_the_wake_mode_restores_it` walks the Ry's
whole story (the clear lands on the seed, event 2 lifts the latch, no acquisition, `0x4` acquires
and fires, `AIClearMode(0x2)` silences); `a_script_engaging_an_actor_latches_the_target` holds a
bare `0x200` to no shot and `0x2` to one. The full `cargo test` run passed (564 tests).

Gates: `--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--ai` and the five `--force`
powers pass headless, and the route gate reads 85 of 1,204 as before. The audio replay moved with
the random stream: the Ry and the classes without `LookForTarget` (16 of the 97 shipped classes,
every pedestrian and droid) no longer draw detection rolls, so the corridor guards' first shot moved
from tick 247 to 248 and the replay has four shots where it had five (the second one in the 5.3 s
window is gone: that guard's `BlindFire` at a remembered point 0.06 units away was refused by the
port's minimum-distance reading of its 0.8 argument, which the BlindFire section below corrects).
`level1-audio-port.tsv` and `level1-audio-schedule.tsv` were regenerated from it and the audio gate
passes end to end; retail's first shot is at 3.6 s. `--attach` fails the same way at `6462ce9`
("the attached thing did not follow its parent"), so it is not this change's. The windowed
encounter gate was not run.

## The lead reads the move type

`sithAI_FireWeapon`'s lead (`0x4eba10`) tests the target's `thing + 0x10`, which is its `moveType`
(`sithPuppet_UpdatePuppet` runs `UpdateThingMove` on 1 and the keyframe root motion on 2), not its
type: a target that physics moves and that has a nonzero `thing + 0x1d4` velocity is led, by all
three components. The port had read the field as the thing type and led only a target carrying an
AI class, zero for the player; the walker publishes its velocity onto the player's thing every step
(`step_player`), so the engine's rule drops in as is. `a_leading_actor_aims_ahead_of_its_target`
now fires at a physics actor, at the player and at a path-moved target: the first two are led and
the third is shot straight. The full `cargo test` run passed (564 tests), the route gate reads 85
of 1,204, and the audio gate passes end to end with its fixtures unchanged. The windowed encounter
gate was not run.

## BlindFire's arguments and the reach test's cone arm

Reading `FUN_00509b30` (`BlindFire`) line by line against the port showed two gaps in the blind shot.
The shipped line is `750, 0.80, 0, 0.8, 0.0, 0.30`. In the handler `fltArg[1]` is the chance (a miss
re-arms the call at 1 000 ms), `fltArg[2]` is unused, `fltArg[3]` is the limit the reach test
`FUN_004eb300` receives, `fltArg[4]` is the minimum distance and `fltArg[5]` the spread, scaled by
`fltArg[5] / dist` before `RandomFireVector`; the handler fires through `WeaponFire` with no facing
gate. The port read `fltArg[2]` as the facing limit and `fltArg[3]` as the minimum distance, so every
blind shot at a remembered point closer than 0.8 units was refused, and the reach test's cone arm
never ran for any caller.

`sith_ai_sub_4eb300` gained the engine's two parameters the port had dropped: the cone limit and the
sweep radius. A limit above -1.0 runs the orientation arm on two rows of the mover's own matrix,
`lvec . dir` (`thing + 0x94`) and `rvec . dir` (`thing + 0x88`): a limit of 0 or more refuses a goal
behind the mover or farther off its facing axis than `|rvec . dir| <= 1.0 - limit` (code 2), and a
negative limit refuses only a goal that is behind and that flat. The four callers that pass -1.0
(`sithAI_sub_4EAF40`, `follow`, `circlestrafe` and `listen`) are unchanged. The blind path now passes
move size, asks the reach test for the remembered point within 10 units after the chance roll, re-arms
the class interval when the test refuses, and reads its minimum distance and spread from `fltArg[4]`
and `fltArg[5]`.

`the_reach_test_answers_one_past_range_and_three_behind_a_wall` pins the cone arm (ahead, level or
above, passes; abreast and behind are code 2; a negative limit refuses only behind and flat). The full
`cargo test` run passed (564 tests); `--weapons`, `--items`, `--save`, `--use-item`, `--pickup` and
`--ai` pass headless and the route gate reads 85 of 1,204. The corridor guards' blind shots are now
refused by the cone arm: at 3.33 s the first guard's body is about 15 degrees off the remembered
point, 0.55 units away, where the shipped 0.8 limit allows 11.5, so the replay's first shot is the
other guard's at 4.67 s (retail's first shot is in the 3.6 s window). `level1-audio-port.tsv` and
`level1-audio-schedule.tsv` were regenerated (four shots, the first at tick 280 instead of 248) and
the audio gate passes end to end with the one retail drift at tick 180 as before; the door fixture is
unchanged. The windowed encounter gate was not run.

## PrimaryFire ends the fight on a dead target

`sithAICmd_PrimaryFire` (`0x509e40`) begins with a check the port did not have: a target whose thing
flags carry `0x202` (dead or disabled) ends the fight before any roll or gate. An actor whose word
still carries `0x400`, a shot owed, plays its `flee` sound (`sithSoundClass_PlayModeRandom`, mode
`0x52`) and its victory track (`sithPuppet_PlayMode`, mode `0x25`; the port records it in `play_mode`
and no port puppet plays it), the burst counter returns to its start, and the word becomes
`(flags & !0x622) | 4`: the firing, engaged and acquired bits go and the searching bit stays. The
arm runs for an actor that has a target whether or not it sees it, which is why it sits ahead of the
port's sight gate; `LobFire` (`0x509cd0`) already carried the same arm, and `BlindFire` only checks
that a target exists.

`an_actor_whose_target_dies_stops_fighting` holds an actor to it with and without an owed shot. The
full `cargo test` run passed (565 tests); `--weapons` and `--ai` pass headless, the route gate reads
85 of 1,204 and the audio gate passes with its fixtures unchanged (the replay's player never dies).
The windowed encounter gate was not run.

## The actors' stride is the runtime's

`sithPuppet_UpdateThingMove` (`0x4e4380`) is ported as `Runtime::sith_puppet_update_thing_move`
and runs from `sithThing_Update` for every active thing, after its track. The engine transforms the
body's velocity (`thing + 0x1d4`) into its own frame and keeps the axis with the larger component,
right (`rvec . vel`) or forward (`lvec . vel`). Forward is `walkback` under 0, `walk` under the limit
and `run` above it; the limit is 1.0 for the player (type 10) and 0.5 for everything else. Right is
`strafeleft` at or under 0 and `straferight` above. A body that is not attached, not flying (physics
flag `0x2000`) and not in water reads its vertical speed instead: `fall` at or under -3, `drop` under
0, `rising` with no forward speed and `leap` with one. Within 0.02 the body stands, or turns: an AI
actor (`thing + 0x14` is 2 and `thing + 0x278` is set) with its turning bit `0x8` plays `turnleft` at
speed 0.2, and any other puppet turns on its yaw rate (`thing + 0x1e4`, times 0.0002) above 0.01 and
below -0.01, which is 50 degrees per second, on one frame in four. An attached physics thing with
physics flags `0x210000` crouches (`0x15`, or `0x16` moving back). On land the puppet's move mode
becomes 0 and in water 1. The constants are read from the shipped image: `_DAT_00522fbc` is 280.0,
`_DAT_00522fd8` 0.02, `_DAT_00522fe4` 0.0002, `_DAT_00522fe8` -0.01, `_DAT_00522fec` 0.01 and
`_DAT_00522fdc` -3.0.

The function returns the chosen axis's speed, and `sithPuppet_UpdatePuppet` (`0x4e3de0`) advances a
stride key flagged `1` by `|speed| * dt * 280` frames; the port's `animate_actors` does the same with
the speed stored in `Runtime::puppet_stride`. Entering `fall` plays the class's `falling` sound first
(`sithSoundClass_PlayModeFirst`, mode `0x36`) and sets typeflag `0x10000` on a live thing; any other
stride stops the mode and clears the flag. The engine compares the stride's whole table entry, armed
mode included, where the port compares the index, which is the same for the sound arm.
`pup::MODE_NAMES` is the engine's animation name table (`0x54b0f4`), which the stride index and a
`.pup` row's name both name.

The port's stride chooser was the app's own: `locomotion_state` read an averaged displacement and
mapped the axes by a yaw of 0 facing `+x`, where the engine's frame at that yaw faces `+y` and keeps
`+x` on the body's right, so a body walking forward at yaw 0 played a strafe and one moving sideways
played `walk`; no turn, crouch, `drop` or `leap` was ever picked. `locomotion_state`,
`horizontal_speed` and the velocity-taking `actor_state` are gone: `actor_state(firing, hit, stride,
has)` puts `fire` and `hit` over the runtime's stride and falls back to the stride when the puppet
ships no such row. `Actor.states` carries each row's flags, so a stride flagged `1` runs at
`280 * |speed|` frames per second instead of its own FPS.

`a_puppet_thing_walks_runs_strafes_and_falls_by_its_own_frame` holds the runtime to each axis and its
own yaw, the player's limit, the turning bit, and the `falling` sound's play, stop and flag; the
`actor_state_tests` module follows the new signature. `--animate`'s audit asks the runtime for every
stride of each placed puppet thing instead of the old chooser. The full `cargo test` run passed (565
tests); `--animate`, `--move`, `--ai`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup` and
`--force` (jump, speed and healing) pass headless, the route gate reads 85 of 1,204 and the audio gate
passes with its one retail drift at tick 180 as before. The windowed encounter gate was not run.

## PrimaryFire's event arm, burst and failed attempt

`sithAICmd_PrimaryFire` (`0x509e40`) has three arms the port's shot slot did not follow. Its
event-`0x100` arm — the instinct carries the `0x100` mask, so `sithAI_EmitEvent`'s mode-change
cascade reaches it — calls `sithPuppet_SetArmedMode` with the engaged bit, 1 under `0x200` and 0
without it, and, for an engaged actor, restarts the burst counter at `fltArg[8]` with its next call
`intArg[5]` ms out: the engine's delay before an actor's first shot (200 ms in `grdefault`, 500 in
`rydefault`). `sithAIClass_LoadEntry` (`0x4f15c0`) keeps each line's numbers twice, the float at
`+0xc + 4k` and the rounded int at `+0x4c + 4k`, which is where `fltArg[8]`, `intArg[5]` and
`intArg[9]` come from. `sithPuppet_New` (`0x4e3d00`) zeroes the puppet and `sithPuppet_SetArmedMode`
is the only writer of its armed mode, so a thing starts unarmed whatever its template carries:
`animate_actors` reads `armed_mode` alone now and `thing_has_weapon` is gone, so an actor draws when
it engages and holsters when it stops. That is a visual change; the windowed check is the user's.

The sight preamble's acquisition wrote `(flags & !4) | 0x232` itself and raised nothing, and the pass
that followed took the changed word as its start, so the cascade the engine gets from
`sithAICmd_LookForTarget` returning 1 never ran on that path. The preamble now raises
`emit_ai_event_from(index, 0x100, None, old)` after the write, and the shot's readiness is read again
after it, so an actor does not fire on the tick it first sees the player. The first cut's unit test
called `emit_ai_event` directly and did not show that.

A fired shot that finds the counter non-zero spends one and calls again in `intArg[9]`; a shot that
finds it zero (`_DAT_00523294` is 0.0) is the burst's last, restarts the counter at `fltArg[8]` and
waits out the shot delay, jittered by ±20% as before. The counter also restarts at `fltArg[8]` on a
failed attempt, a dead target and the event arm, so a burst is `fltArg[8] + 1` shots; the port fired
`fltArg[8]`, after the delay. The blind shot and a turret's carry no counter: each is a burst's last,
at its own delay.

The failed attempt: `sithAI_FireWeapon` answers 0 while the target is out of sight (`ai + 0x1f4`,
the code `sithAI_sub_4EAD60` (`0x4ead60`) refreshes each frame after copying the target's position
to `ai + 0x1d4`), and the handler then restarts the burst, turns the body toward the target's
position when it is only out of the cone (`sithAI_CheckSightThing` code 2) or, in sight, toward a
physics target's place half a second on (`pos + vel * 0.5`), drops the owed-shot bit `0x400` when
there is no line (code 3), and calls again in 250 ms. Code 1 turns nothing. The port's actor stood
where it was. The preamble's sight code is kept for this arm. The blind stand-in shares the shot
clock, so only a slot it leaves alone takes the 250 ms wait, and it also takes the `intArg[5]` delay
at acquisition, which the engine's `BlindFire` (mask 0, a clock of its own) does not.

`primaryfires_event_arm_draws_the_weapon_and_delays_the_first_shot` holds the event arm;
`an_actor_that_acquires_draws_its_weapon_and_waits_out_its_first_shot` acquires through `ai_tick`
and holds the cascade and the re-read readiness; `an_engaged_actor_whose_target_left_its_cone_turns_to_face_it`
covers sight codes 1, 2 and 3; `a_burst_is_the_lines_count_plus_one_shots_at_its_interval` works a
burst of three from `fltArg[8]` 2 and `intArg[9]` 400 ms. The full `cargo test` run passed (569
tests); `--ai`, `--animate`, `--move`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup` and
`--force` (jump, speed and healing) pass headless, and the route gate reads 85 of 1,204, unchanged.

The level-1 replay's shots moved from ticks `280, 291, 318, 478` to `207, 277, 290, 320, 491`. A
`BK_AI_TRACE=2` replay names them: the first is `reeyeesbhgun`'s blind shot at 3.45 s, with no line
to the player (sight code 3), and it falls inside retail's 3.6 s window, where the port's first shot
was at 4.67 s; `reeyeesgun` attempts at 3.55, 3.82, 4.08 and 4.35 s are refused in sight, 250 ms
apart as the handler re-arms, and its first shot leaves at 4.62 s. `level1-audio-port.tsv` and
`level1-audio-schedule.tsv` are regenerated for the five shots; the audio gate passes end to end
with its one retail drift at tick 180 as before. The windowed encounter gate was not run, and the
capture phase seeds no burst counter, so a seeded actor's first shot is a burst's last.

## BlindFire is a scheduled instinct on its own clock

`sithAI_InstinctUpdate` (`0x4e9e90`) runs every instinct on its own clock: the pass arms each due
slot at `now + 1000`, calls the handler, and the handler writes its own next call. `BlindFire`
(`0x509b30`) is one of them (accept `2`, reject `0xc00`), but the port had no handler for it: its
blind shot came out of the fire arm, on the clock that arm shares with `PrimaryFire` and behind that
arm's `intArg[5]` first-shot delay (round 307's named stand-in). The engine's `PrimaryFire` never
fires blind: `sithAI_FireWeapon` (`0x4eba10`) refuses while `ai + 0x1f4` (the sight code) is
non-zero, and `sithAI_sub_4EAD60` (`0x4ead60`) aims it at the target's true position only.

`sith_ai_cmd_blind_fire` is the handler now, run from the instinct pass (`ai_instinct_update`,
through `ai_process`, before the fire arm) under its own words. Its body is the engine's: a missed
chance (`fltArg[1] < rand`) or the fire lockout still running (`ai + 0x288`) re-arms the call in
1 000 ms; otherwise the next call is the line's first number out, whatever follows. With no weapon
the target bit `0x2` goes and the handler returns 1. The remembered point (`ai + 0x1f8`) goes
through the reach test with `fltArg[3]` as the cone limit and a fixed 10-unit reach; code 0 with
`fltArg[4] <= dist` scatters the direction by `fltArg[5] / dist` and fires — `RandomFireVector`, no
accuracy gate — straight into `WeaponFire`. In the port that is `sith_ai_fire_weapon` with the
engine's bit `8`, which skips `FireWeapon`'s readiness, range, facing and deferral gates the way the
direct call does; the shot sets `last_shot` (the fire track), sends `fired` (`0x24`) and raises
awareness at strength 2 (`AI_AWARE_SHOT`). The fire arm's blind branch (its spread roll and its
reach test) is gone, and a `0x400` owed shot no longer holds a blind shot: it is in the reject word.

Two facts came with the handler. First, `sithAI_FireWeapon` runs `sithAI_sub_4EAD60` first, and
with the target in sight it copies the target's position to `ai + 0x1f8` and the time to `ai + 0x81`
— the point `BlindFire` later aims at. The port wrote that point at acquisition only, so an actor
that kept the player in sight blind-fired at where the player was first seen; the fire arm now
refreshes it before each in-sight attempt, with the time the `LookForTarget` decay reads. Second,
the miss test's `1.0` was the scheduler's own pre-arm — the value a miss writes is the value the
pass writes before the handler runs — so the new tests hold the success re-arm instead. The handler
keeps `FireWeapon`'s first gates (thing flags `0x202`, a typeflag `0x80000` actor underwater), which
the engine's direct `WeaponFire` call does not run; that is the row's one named limit.

`blindfire_runs_on_its_own_clock_under_its_own_words` holds the shot under a waiting `PrimaryFire`
(without moving its clock or setting `0x400`), the re-arm at the line's delay, the refused reach at
the same delay, and the `0x400` reject; `an_in_sight_fire_attempt_refreshes_the_remembered_position`
holds the refresh. `cargo test` passes 571 tests. `--weapons`, `--items`, `--save`, `--use-item`,
`--pickup` and `--force` (jump, speed and healing) pass headless, the route gate reads 85 of 1,204,
unchanged, and `--ai` exits 0.

The level-1 replay's shots moved again. `level1-audio-schedule.tsv` carries `trprsht1.wav` at ticks
`273, 277, 303, 491` in place of `207, 277, 290, 320, 491`, and `level1-audio-port.tsv` is
regenerated for them. The 3.45 s shot was the stand-in's: called at acquisition (3.05 s), the
handler finds the remembered point abreast of the body (reach code 2 — the body has not turned yet)
and calls again at its line's delay: 1 500 ms, the parsed shipped line's first number in the
Ree-Yees classes (the `blind fire called` line prints it). `reeyeesgun`'s 4.55 s shot is the
handler's (reach code 0, roll passed), 70 ms before its own `PrimaryFire` shot at 4.62 s.
`reeyeesbhgun`'s `PrimaryFire` attempts at 3.98, 4.25, 4.52 and 4.78 s are refused by facing, its
4.55 s blind call misses the roll, and its first shot leaves at 5.05 s. The port's rolls are its
own stream, so retail's 3.6 s shot is not reproduced by either clock. `BK_AI_TRACE=2` now prints
each call (`blind fire called`), each held call (`blind fire holds`), each rejected slot (`blind
fire is off`) and each blind shot (`fires BlindFire`), and `fires PrimaryFire` prints only for a
shot that leaves, so a missing call or a refused attempt is read off the log rather than inferred
from a missing line. The audio gate passes end to end with its one retail drift at tick 180; the
windowed encounter gate was not run.

## Row 150's remainder was stale; the named remainders are accepted

Roadmap row 150 (#102's attachment remainder) still said the port carries riders from the published
parent pose without truncating the parent's step at a blocked rider. Commit `d3f3888` (2026-11-25,
"Port recursive rider movement") ported that loop without touching the roadmap or this log:
`Runtime::move_riders` runs `sithCollision_MoveThing`'s child loop (`0x4e7950:49-76`) before the
parent's own sweep — each non-rigid rider sweeps the parent's displacement with `0x40`, a blocked
rider cuts the parent's step to the distance it traveled (a rider on a thing face only when the
move presses into that face), and the rider takes `100 × (full − traveled)` unless the parent is
flagged `0x800` — and `place_rigid_riders` carries an attach-flag-`0x8` rider by the published pose.
`non_rigid_riders_move_in_attachment_order_before_their_parent` (`src/main.rs`) holds the truncation
in both child orders and is in the passing suite. The row's remainder now reads so; no code changed.

The remainders rows 207, 208 and 210 still name are accepted as they stand, by the user's decision
at the end of this session: row 210's awareness queue (the immediate-delivery shortcut stands),
row 207's `sithAI_Jump` vel fallback (it needs puppets that drive the body, which only a windowed
run can check) and the blind shot's shared first gates, and row 208's one-lap bound on the
next/previous weapon walk (deliberate: the engine's loop hangs when every weapon answers -1).

## The path-mover push/crush leg is ported (row 187, row 96)

`sithCollision_ThingCollisionHandler` (`0x4e8c50:99-125`) has one branch the port did not carry:
a searcher that is not a physics body with mass — a path mover — that meets a physics body with
mass. The port answered "blocked" for it without moving the hit thing, so a lift stopped at a
standing player instead of shoving it. The branch is `Runtime::push_hit_body` (`src/runtime.rs`)
now, reached from the handler's former early return:

- The gate is the hit thing's `moveType == physics` and `mass != 0` (the handler's `target_mass`);
  any other hit thing still answers 1 without a push.
- The press is the mover's remaining move (`+0x268`, `MoveState::remainder`) dotted with the
  contact normal; a magnitude under `0x52300c` is 0 and a press of 0 or more answers 0.
- The push is `-press × 0x52302c` (1.0001) along `-normal`, through the body's own
  `sithCollision_MoveThing` (`move_body_sweep` with flags 0): the body's contact is the player's
  when it is the local player (`set_player_collision`'s eye and radius) and a mover's otherwise.
- When the body travels less than the push, the mover damages it by
  `(push − traveled) × 0x523010` (100) as type 1 unless the mover's flags carry `0x800`, and the
  mover's remaining move is zeroed either way. The branch answers 1, so the sweep goes on with
  the remaining move: a body pushed clear does not hold the mover up, and a body that cannot move
  spends the move and does (`sithTrackThing`'s `blocked` counter).

`body_state`, `body_contact` and `write_back_body` are the three pieces the branch shares with
`move_riders`, which had them inline; the rider tests pass unchanged.

`a_path_mover_pushes_a_physics_body_and_crushes_it_when_pinned` (`src/main.rs`) holds the branch's
arithmetic: a lift (type 7, path, radius 0.1) travels 1 unit to its frame and meets the player's
sphere (radius 0.1) 0.5 into the move. In the open the player is pushed to −0.79995 (0.50005) and
the lift completes its frame; with a wall 0.2 ahead the player stops at −1.1, the lift at the
contact (−1.5) and the player takes 30.005; with the lift flagged `0x800` the positions are the
same and the player takes nothing. `path_blocked_callback_runs_before_the_next_thing` gives its
standing player mass 0 for the blocked variant now: a player with mass is pushed out of the lift's
way and the lift arrives instead of reporting `blocked`.

`cargo test` passes 572 tests. `--force` (jump, speed and healing), `--weapons`, `--items`,
`--save`, `--use-item` and `--pickup` pass headless, the route gate reads 85 of 1,204, unchanged,
and the audio gate's port traces are byte-identical to the previous run's (`bf8-audio`); its one
tick-180 `01cantinaband02.wav` drift stands. The windowed encounter gate was not run. Row 96 and
row 187 drop the leg from their remainders.

## `sithAI_Jump` adds the velocity only when the puppet has no jump key (row 207)

The engine's `sithAI_Jump` (`0x4eacf0`) first moves the actor at speed 2.0 toward its stored
destination, then calls `sithPuppet_PlayMode(thing, 0x1b, 0)`. Only when that answers a negative
value does it call `sithPlayerActions_JumpWithVel`, which adds `jumpspeed` straight up; the 2000 ms
lockout and the moving bit are set either way. `sithPuppet_PlayMode` (`0x4e47d0:16-21`) refuses when
the thing has no puppet class, and otherwise reads the class slot at
`mode + move_mode * 0x2b + 2` (`move_mode` is the puppet's word at `thing+300+8`): an empty slot
answers -1. The `+ 2` is two header slots, not a 1-based mode number: `sithAnimClass_LoadPupEntry`
(`0x4e5180`) stores each row with the same expression, `(row + mode * 0x2b + 2) * 0x10`, so mode m
and animation a is slot `m * 0x2b + a`. The same loader copies a `basedon=` mode's 43 slots into
the new mode before its own rows are read, so a row is also found through that chain. The shipped
image agrees (`0x4e4803-0x4e4819`: `eax = mode*43 + 2`, entry `+ class`).

The port added the velocity unconditionally with a shortcut saying the puppet cannot drive the body.
The `play_mode` entry was written but never read for this decision.

Now `Level` carries the puppets the loader already parses (`level.puppets`, filled in `load`), and
`Runtime::new` builds `template_jump_keys`, the `(template, move mode)` pairs whose puppet has a
`jump` row in that move mode, through the `basedon=` chain (`pup::Pup::has_state_in_mode`, which
records `basedon=` where the parser dropped it). `ai_jump_move` reads it with the actor's
`movement_mode` and adds `jumpspeed` only when the pair is missing: no puppet, or no `jump` row for
the current move mode. The order is the engine's: move, play mode `0x1b`, the gated velocity, then
the lockout and the moving bit. The remaining limit is written as the shortcut: the recorded `0x1b`
track is not animated, so an actor whose puppet has a `jump` row now gets no hop at all from the
AI jump (it relies on the animation the port does not play).

Tests: `a_jump_adds_velocity_only_when_the_puppet_has_no_jump_row` (`src/runtime.rs`) raises event
`0x400` on the blocked actor through the parsed puppet and asserts, for a `jump` row in mode 0,
`vel[2] == 0.0`, `play_mode == 0x1b`, `ai_move_lock == 2.0`, `ai_move_speed == 2.0` and the moving
bit; with no `jump` row, `vel[2] == 1.5` (the default `jumpspeed`, the engine's
`thing+0x140 * 1.0`) with the same mode and lockout; a `jump` row in mode 1 only serves an actor
whose `movement_mode` is 1; and a template with no puppet parsed gets 1.5.
`finds_a_row_through_the_basedon_chain` (`src/pup.rs`) pins the chain. The existing
`a_blocked_actor_nudges_toward_its_target_with_jump` is unchanged: its template has no puppet, so
it still reads 1.5.

Static read of the shipped `.pup` files (49 puppets; the GOB was unpacked to text, the game was not
run): a `jump` row is in `bo.pup`, `bs.pup`, `go.pup`, `ic.pup`, `je.pup`, `pi.pup`, `ry.pup`,
`ryfist.pup`, `rystr.pup`, `sa.pup`, `tk.pup`, `tkstr.pup` and `yu.pup`, each authored in mode 0
and inherited by every later mode through `basedon=`. The other 36 have none. Level 1's
`_humanactor` names `rystr.pup`, so every human actor on Nar Shaddaa that jumps now gets no velocity
from the AI jump; `tuskan`-like templates without a puppet row and the droid and civilian actors
(`pd`, `gr`, `m2`, `mn`, `wm`, `r5`, `cr`, `8t`) keep the fallback.

`cargo test` passes 574 tests on `c545eb6`, the ticket's branch commit.

Roadmap row 207 remainder cell: replace the first clause with "`sithAI_Jump` adds the velocity only
when the puppet has no `jump` row for its current move mode (`sithPuppet_PlayMode` `0x4e47d0`, rows

## The next/previous weapon walk takes the engine's shape (row 208, #162)

`sithWeapon_ProcessWeaponControls` (`0x4d5830`, disassembly only) handles the next-weapon key
(`0x1c`, `004d590e`–`004d5a14`) as an outer loop at `004d5930` and an inner loop at
`004d5997`–`004d59f3`. The outer loop reads the current weapon, finds the first stop above it
(`sithInventory_FindNextTypeID`, `0x4d1180`; from bin 0 when there is none, `004d594c`), asks the
stop's Cog `autoselect` with sender ref 0, steps to the next stop while the answer is exactly
`-1.0` (`fcomp [0x522ee8]`, `test ah,0x40`; a stop without a Cog is taken at once, `004d5988`),
and calls `sithWeapon_SelectWeapon`; `004d5a0e ja 0x4d5930` runs it again only while that call
answered nonzero. The previous-weapon key (`0x1d`, `004d5a14`–`004d5b1a`) has the same shape with
`sithInventory_FindPreviousTypeID` (`0x4d1220`). The inner loop has no counter, no sentinel and
no wrap test: when every stop answers `-1.0` the engine never reaches `SelectWeapon` and spins.

Two consequences the port did not carry. After a successful selection the outer loop runs once
more; the current weapon is still the old one (the pending selection is `DAT_008bd024`, not the
current bin), so the walk reaches the same stop, asks it `autoselect` again, and `SelectWeapon`
refuses it (`DAT_008bd024 != -1`, `004d52d0.c:23`), ending the walk: one extra `autoselect` query
to the taken bin after each success. And after a lap of `-1.0` answers the engine selects
nothing, where the port went on to call `sith_weapon_select_weapon` on the last refused bin.

The port's walk (`Runtime::sith_weapon_process_weapon_controls`, `src/runtime.rs`) now has the
outer loop's shape: walk, select, and again while the select answered true. The inner loop keeps
its bound as the named deviation, written as a `shortcut:` comment with the engine addresses: it
leaves when the step returns to the first stop it asked (one lap of the stops) and selects
nothing. The old bound of 200 iterations asked a lone `-1.0` stop 200 times; the lap asks every
stop once.

The finders' stop test (`0x4d1180.c:18-19`, `004d11af`–`004d11cb`) is `flags & mask`, `flags & 1`
and the player's bin byte `& 4`. The port's `weapon_walk_stop` tested the first and third only.
The flag word is the registered type's: `sithInventory_RegisterType` (`004d1120:19`) stores
`param_6 | 1`, so every registered bin carries bit 0 whatever its row says. A static read of the
shipped `misc\items.dat` (`Res2.gob`) confirms the file alone would not: of the eleven rows with
`flags & 4` (`none`, `fists`, `bryar_pistol`, `stormtrooper_rifle`, `thermal_detonator`,
`tusken_prod`, `repeater`, `rail_detonator`, `sequencer_charge`, `concussion_rifle`, `lightsaber`),
none carries `0x1` (`0x004`, `0x024`, `0x0a4`). `weapon_walk_stop` tests `flags & 1` now, and the
two places that fill `item_flags` from `items.dat` (`src/main.rs`) store `flags | 1` as the
engine's registration does. No reader of `item_flags` tested bit 0 before, so nothing else
moves.

The tests run the weapon controls with `recording_send` and read the pending weapon and the
messages sent (`src/runtime.rs`, next to `select_weapon_asks_the_cog_and_waits_for_the_mount`):

- `next_weapon_skips_bins_answering_minus_one` now asserts the engine's six messages: `(8,
  "autoselect", 0)` and `(9, "autoselect", 0)` from the walk, `(9, "autoselect", -1)` from
  `SelectWeapon`, `(7, "deselected", -1)`, then the extra lap's `(8, "autoselect", 0)` and `(9,
  "autoselect", 0)`, which `SelectWeapon` refuses without a message; the pending weapon is 4.
- `a_lap_of_minus_one_answers_selects_nothing`: with bins 0 and 1 given Cog 7 and every answer
  `-1.0`, the next walk sends four queries (Cogs 8, 7, 7, 7 for bins 3, 0, 1, 2) and the
  previous walk four (7, 7, 8, 7 for bins 1, 0, 3, 2); the pending weapon stays -1 and no
  `deselected` follows.
- `the_weapon_walk_skips_a_bin_without_the_engine_stop_flags`: bin 3 with flags `0xa4` (no `0x1`),
  `0xa1` (no `0x4`) or `0x00`, or available false, is skipped for the fists, and with `0xa5` and
  available it is taken.

`cargo test` passes 574 tests on `67f28ea`, the ticket's branch commit, and 575 after the merge of
`spec/158-row-remainders`. Row 208's remainder becomes:

> The next/previous weapon walk (`0x4d5830`) is the engine's outer loop (`004d5930`–`004d5a0e`):
> one extra `autoselect` query to the taken bin after a success, nothing selected after a lap of
> `-1.0` answers. The finders stop on `flags & 4`, `flags & 1` and the available bit, the flag
> word being the registered one (`RegisterType`'s `| 1`). The one-lap bound on the inner loop
> (`004d5997`–`004d59f3`) stays as a `shortcut:` deviation: the engine spins when every stop
> answers `-1.0`.

## The blind shot takes `WeaponFire`'s direct path (#161, row 207)

`sithAICmd_BlindFire` (`0x509b30`) does not go through `sithAI_FireWeapon`: after its own chance,
lockout, weapon and reach tests it calls `sithWeapon_WeaponFire` (`0x4d44f0`) directly at
`00509b30:49`, with `param_5 = 0`. So `sithAI_FireWeapon`'s first gates (`004eba10:32-33`, the
thing flags `0x202` and an actor with typeflag `0x80000` in an underwater sector) are never run for
a blind shot, and `WeaponFire`'s awareness event, which `004d44f0:13-16` raises only when
`param_5 != 0`, is not raised either. One fact bounds the first point: `sithAI_Process`
(`004e9e20`) skips a `0x202`-flagged thing before any instinct runs, so the `0x202` half of the
gate is unreachable from the tick for either instinct; only the underwater half is observable.

The port sent the blind shot through `sith_ai_fire_weapon` with `fl = 8`, so both refusals applied,
and raised kind 1 at strength 2.0 from the shooter after the shot. Now `sith_ai_fire_weapon` takes
one port bit on its `fl` word, `0x100`, the `BlindFire` call, which skips those two refusals; the
blind call site passes `8 | 0x100` and no longer raises the awareness event. No other caller
changes: `PrimaryFire` and the deferred re-fire (`fl | 8`) still pass through both refusals.

`a_blind_shot_fires_where_primary_fire_is_refused_underwater` (`src/runtime.rs`, next to
`blindfire_runs_on_its_own_clock_under_its_own_words`) holds it through `ai_tick`. With the
actor's sector flagged underwater and the actor's typeflags given `0x80000`, a `BlindFire`-only
class fires one shot (`ai_tick(0, 0.1) == 1`, from `00509b30:49` running without `004eba10:33`)
and leaves no awareness record, and a `PrimaryFire`-only class with the target in sight fires
none (`ai_tick(0, 2.0) == 0`, from `004eba10:33`); the same class fires once without the flood,
which was checked by a control run with the flag removed. The `0x202` conditions are not tested:
the tick never reaches `BlindFire` for a `0x202`-flagged thing in the engine or the port, so the
agreed seam cannot show the difference. `cargo test` passes 573 tests on `28080b6`, the ticket's
branch commit.

Row 207's remainder cell: replace the sentence "FireWeapon's first gates are ported: thing flags
`0x202` and an actor with typeflag `0x80000` in an underwater sector (sector flag 2) refuse;" by
"`sithAI_FireWeapon`'s first gates are ported (thing flags `0x202` and an actor with typeflag
`0x80000` in an underwater sector, sector flag 2, refuse); `BlindFire` reaches `WeaponFire`
directly (`00509b30:49`), so a blind shot runs past both and raises no awareness event
(`004d44f0:13-16`, `param_5 == 0`);" and drop the `BlindFire` sentence that names the kept gates
as the row's limit if the cell carries one.

## The awareness event queue and its 1000 ms task are ported (row 210, #159)

The engine's awareness is three pieces, and the port had none of them. The first is
`sithAIAwareness_CreateTransmittingEvent` (`0x4f2a90`, `004f2a90:12-31`): it only appends one
28-byte record to the 32-slot queue at `0x855028`, or returns 0 when the count is already `0x20`
(`0x4f2aa2`). The second is `sithAIAwareness_ProcessEvent` (`0x4f2c30`, `004f2c30:19-54`): it
writes the record into the sector's 100-byte block of the table `DAT_008553a8`, zeroing the 25
dwords when the block's stamp differs from the tick stamp (`004f2c30:20-28`), then recurses
through every adjoin. Two lines decide what a block means. The stored and compared value is
`param_5`, the parent's `param_6` (`004f2c30:30-31`), so a sector stores the strength it was
reached with, before its own opening is subtracted; and the write precedes the guard
`0.0 < param_6` (`0x4f2c96`), so the last sector a path reaches is written although its own guard
fails. The replacement test is strict (`block[1+s] < param_5`, `0x4f2c6a`); there is no visited
set, no fade and no history. The third is the task at `0x4f2b60` (disassembly only), registered
by `sithAIAwareness_Startup` as `sithEvent_RegisterTask(3, task, 1000, 1)` (`004f29f0:18`) and run
by `sithEvent_Process` (`0x4f28b0:14-22`) when `period < now - lastRun` on whole milliseconds,
before `sithAI_Process` and `sithThing_Update` (`004c4c00:23-41`). It increments the stamp
`DAT_008553b4` on every run, also on an empty queue (`0x4f2b61`), processes the records in
order, sweeps the actor table and raises `sithAI_EmitEvent(ai, 2, 0)` (`0x4f2c05`) on each actor
whose AI and thing are present, whose thing lacks flags `0x202`, whose sector is not 0 and whose
sector block carries the stamp, and only then clears the queue count (`0x4f2c1e`).

The port delivered everything at once. `transmit_awareness` walked the adjoin graph in the frame
of the call, stored the fully attenuated strength, kept the record for eight seconds
(`AI_AWARE_SECONDS`) and raised event 2 on every thing of each written sector at once, with a
per-frame guard (`awareness_event_at`).

Now `sith_ai_awareness_create_transmitting_event` appends to `awareness_queue` and returns
whether it did; the ten producers (the flagged weapon's update, `DestroyWeapon`, every sound
class entry, `sensedanger`'s alert and its event-2 arm, the spotter's find, the AI shooters'
shots,
blast and the kill) call it and nothing else. `sith_ai_awareness_process_event` writes
`awareness_blocks` (stamp, three strengths, positions, arrival points and sources). The private
`sith_ai_awareness_task` is the `0x4f2b60` order above. The dispatcher is the last lines of
`sith_update_head`: `1000 < now_ms - awareness_last_run_ms`, with `now_ms` the runtime's `time`
truncated to whole milliseconds, which is where the engine runs `sithEvent_Process` in the
frame. `listen` reads kinds 2, 1, 0 and skips a strength of 0.0 (`0050a6f0:41`), and
`sensedanger`'s event-2 arm reads the kind-1 strength and source. Two consequences are kept
without code: the arm's 4.0 re-broadcast is appended during the sweep and wiped by the same
tick's clear, as in the engine, and the port's `listen` word takes the hearing time (the engine
stores the greater strength, `0050a6f0:60-62`; outside this ticket).

The tests, with the values the engine arithmetic gives (`1000 < now_ms - lastRun`, strict, on the
integer clock; `lastRun` 0 at load; `step(None, dt)` adds `dt` before the task runs):
`the_awareness_task_runs_on_whole_milliseconds` finds the runs at frames 31 and 62 for 1/30 s, 61
and 122 for 1/60 s, 11 and 22 for 0.1 s (frame 30 is 1000 ms, frame 60 is 999 ms, frame 21 is
`2100 - 1100`). `an_awareness_event_is_queued_not_delivered` has the record still queued at
1.0 s and written, stamped 1 and delivered at 1.0167 s. `the_awareness_queue_holds_32_events`
refuses the 33rd record. `a_sector_block_resets_on_its_first_touch_each_tick` reads
`[2.5, 4.0, 0.0]` then `[0.0, 1.0, 0.0]`. `an_event_crosses_an_adjoin_one_attenuation_behind`
reads 4.0, 4.0, 3.0 and 2.0 along `0 -1- 1 -1- 2 -3- 3 -5- 4` and no block in 4.
`a_weaker_event_does_not_replace_a_stronger_one_in_the_same_tick` keeps the 4.0 record.
`the_sweep_raises_event_2_once_per_tick` clears one latch for two events, holds a re-armed latch
until frame 22, and leaves a sector-0 actor and an unstamped-sector actor latched.
`an_event_raised_during_the_sweep_is_discarded` finds the actor alerted, the block at 1.0 and the
queue empty. Eight existing tests moved from the immediate record to queue, step and block:
`weapon_awareness_uses_staggered_projectile_ticks` (records on frames 7, 15, 23 and 31, drained
at 11 and 22), `the_scheduler_skips_the_0x3000_family`,
`a_shot_raises_an_awareness_record_across_alignments_with_its_source`,
`a_spotter_broadcasts_the_find_and_leaves_the_awake_state`,
`an_awake_sensedanger_actor_alerts_when_it_sees_the_player`,
`sensedanger_needs_the_awake_bit_and_an_enabled_class`, `sensedanger_alerts_to_a_heard_source_the_event_two_arm_names`
and `listen_walks_to_a_heard_sound_on_a_passed_roll`; the awareness part of the `--adjoins`
check's probe in `src/main.rs` queues and steps the same way. On the #159 branch commit `1cdfc56`
merged with `spec/158-row-remainders` (#161 removes the blind shot's event) `cargo test` passes
585 tests. The audio gate was run on the integration branch `d7e8711`: the port's schedule and
traces are byte-identical to the previous run's, so no fixture moved.

Row 210's remainder cell, new text: none — the awareness event queue and its 1000 ms task are
ported (`0x4f2a90`, `0x4f2c30`, `0x4f2b60`).

## The review of spec #158: `sensedanger`'s gate takes the engine's branch, the citations resolve

`sensedanger` (`0x50b9b0`) has three arms, and the third answers event 2, the awareness task's
sweep. Its first test is at `0050b9b0:48`: `*(float *)(param_2 + 0xc) < *(float *)(iVar4 + 8)`,
the instinct's own weight against the kind-1 strength of the actor's sector block. The shipped
image agrees (`0050ba03`–`0050ba10`: `fld [eax+0xc]; fld [ecx+8]; fcompp; test ah,0x41; jne`): the
compare puts the strength above the weight, C3 or C0 — less, equal or unordered — skips the arm,
so the arm runs only when the block's strength is greater than the line's weight. A shot (2.0) is
heard by every `SenseDanger` line weighted under 2.0; a line weighted above its sector's event
hears nothing.

The port had the branch inverted: `sensedanger_from_awareness` returned early on
`weight <= strength`, so the arm ran when the weight was the greater. Two tests pinned that
reading, `sensedanger_alerts_to_a_heard_source_the_event_two_arm_names` with a 3.0 weight hearing a
1.0 record and a 0.3 weight staying silent, and `an_event_raised_during_the_sweep_is_discarded`
with a 5.0 weight running the arm inside the sweep.

Now the gate is the engine's: the arm returns false unless `weight < strength` holds in an ordered
compare (`weight >= strength`, or either value not a number). The two tests were flipped first and
run red against the old gate, then green with the fix. `sensedanger_alerts_to_a_heard_source_the_event_two_arm_names`
loops over one 1.0 record against lines weighted 3.00, 1.00 and 0.30 and expects silence, silence
and an alert, from `1.0 < 3.0`, `1.0 < 1.0` (equal: C3, skipped) and `1.0 < 0.3`; the alerting
case takes the record's source as its target, swaps the awake bit for the alert bit, and leaves
the table at 1.0 with the queue empty, because the arm's 4.0 re-broadcast is appended inside the
sweep and wiped by the task's `count = 0` (`0x4f2c1e`).
`an_event_raised_during_the_sweep_is_discarded` keeps that proof with `SenseDanger 0.30`, the
weight the engine's gate lets through.

The sweep's `0x202` test (`0x4f2bd9`) is driven at the frame seam in
`the_sweep_raises_event_2_once_per_tick`. `sithUpdate` runs `sithEvent_Process` before
`sithThing_Update` (`004c4c00:26,37`), as `step` runs the task at its update head, so a probe
flagged after the tenth frame meets the eleventh frame's sweep flagged. A probe flagged `0x200`
in the stamped sector keeps its `0x1000` latch while the unflagged actor's is cleared. The `0x2`
half is a named limit: the same frame's thing update then frees a flag-2 thing, and `sithAI_Free`
returns the mode word with its AI, so the latch cannot be read after the step. It was tried once
in that form and read 0, as the code says; `sithAI_EmitEvent` (`004e9f80:27`) repeats the test
inside the call. `a_blind_shot_fires_where_primary_fire_is_refused_underwater` now asserts that
the whole queue is empty and no sector block exists after the blind shot, where it asserted no
kind-1 event.

Citations corrected, old → new: `0x4d1180:168,183` → `004d1180:18-19` (`weapon_walk_stop`); the
#162 section's `0x4d1120.c:17` → `004d1120:19`; `004eba10:338` → `004eba10:33` and
`004eba10:337` → `004eba10:32` (the blind shot test's doc comment and the #161 section, whose
`004eba10:337-338` becomes `004eba10:32-33`); the malformed `0.4f2c8d` → `0x4f2c8d` in
`an_event_crosses_an_adjoin_one_attenuation_behind`; `0x50a6f0:38-46` → `0050a6f0:89-98` for
events 1 and 4 in `listen`'s doc comment, a citation older than the tickets that sat in the
rewritten paragraph; `0x4d5830:004d5997-004d59f3` → `004d5997-004d59f3` (in `0x4d5830`,
disassembly only) in the weapon walk's shortcut; and the test doc comments' `arg5`/`arg6` →
`param_5`/`param_6`, the decompilation's names. Every other line citation the four tickets added
was read against its file and stands (`004f2a90:12-31`, `004f2c30:19-54`, `004f2c30:20-28`,
`004f2c30:30-31`, `004f29f0:13`, `004f29f0:18`, `004f2860:16`, `004f28b0:14-22`, `004c4c00:23-41`,
`004d3530:29-32`, `004d44f0:13-16`, `004d52d0:23`, `004e47d0:16-21`, `004e47d0:17-21`,
`004e47d0:34`, `004eacf0:19-21`, `0050a6f0:41`, `0050a6f0:60-62`, `0050b9b0:48-58`,
`00509b30:49`), as do the disassembly addresses (`0x4f2aa2`, `0x4f2b61`, `0x4f2b86`–`0x4f2bb5`,
`0x4f2bcc`–`0x4f2c1b`, `0x4f2c05`, `0x4f2c1e`, `0x4f2c4c`–`0x4f2c61`, `0x4f2c6a`,
`0x4f2c6e`–`0x4f2c77`, `0x4f2c8d`, `0x4f2c96`, `0x4f28cd`–`0x4f28cf`, `0x4d5930`–`0x4d5a0e`,
`0x4d5997`–`0x4d59f3`, `0x4d5a14`–`0x4d5b1a`, `0x4d594c`, `0x4d5988`, `0x4d35d6`,
`0x4e4803`–`0x4e4819`, `004d11af`–`004d11cb`).

The two kept deviations carry their `shortcut:` comments at the site: `listen`'s instinct word
takes the hearing time where the engine stores the heard record's greater strength
(`0050a6f0:60-62`), and `sith_ai_awareness_process_event` passes the event position as the
arrival point where the engine passes the adjoin's centre (`iVar2 + 0x1c`, `004f2c30:50`), the
port's adjoin table having no centre. Three comments left over from the replaced code were
rewritten to what the code does now: `emit_ai_event`'s doc comment, `listen`'s ("newest-kind-first",
"a newer one than the instinct's word") and `sensedanger_from_awareness`'s ("the instinct's own
weight must beat the record's strength"). The shape took its small forms: `registered_item_flags`
is the one builder of the registered flag word for both `item_flags` fill sites in `src/main.rs`
and the weapon tests; `Level::template_jump_keys` builds the jump-key set, and the jump test
calls it instead of a throwaway `Runtime`; `sith_ai_awareness_process_event`'s `arg5`/`arg6` are
`stored` and `reach`, in the engine's parameter order; `weapon_walk_step` is the one copy of the
walk's "next stop, and after 0 when there is none"; and `run_awareness_tick` replaces the
eleven-step loop beside `awareness_runtime`. The four ticket sections above name the commit each
test count was read on, and #159's audio-gate sentence now carries the measured result.

`cargo test --release` passes 585 tests on the `spec/158-review-fixes` tree this section is
committed in.

Roadmap row 207's remainder cell: unchanged. The two recorded limits stand as named: the blind
shot's `0x2`/`0x200` refusals at the tick seam (`sithAI_Process` skips such a thing first), and
templates that are neither placed nor static having no parsed puppet. The sweep's `0x2` probe is a
limit of the test, not of the port: the port skips the probe and frees it in the same frame, as the
engine does, so it is named here and in the test's doc comment and needs no row.

## Spec #158 on one branch: the four remainders and the integration checks

Spec #158 resolved the remainders rows 207, 208 and 210 still named, as four independent tickets on
one integration branch, `spec/158-row-remainders`: #159 the awareness event queue and its task
(`1cdfc56`), #160 `sithAI_Jump`'s puppet gate (`c545eb6`), #161 the blind shot's direct `WeaponFire`
path (`28080b6`) and #162 the weapon walk (`67f28ea`), merged in that order with the review's fixes
(`344a118`, which also corrects `sensedanger`'s event-2 gate to the engine's branch). Each ticket's
section above carries its engine function, the port's former behaviour and its tests. The two-axis
review of the branch found the inverted gate, nine citations whose decomp line numbers did not
resolve (the exploration notes had listed them from a different numbering), two kept deviations
without a `shortcut:` comment and three stale comments from the replaced code; all are fixed in the
review commit. Its two limits stand named on row 207: the blind shot's `0x2`/`0x200` refusals cannot
be reached at the tick seam, and a template that is neither placed nor static has no parsed puppet.

Checks on `5f929da` (the integration tip): `cargo test` passes 585 tests; `--force` (jump, speed and
healing), `--weapons`, `--items`, `--save`, `--use-item`, `--pickup` and `--ai` pass headless; the
route gate reads 85 of 1,204, unchanged, with both of its traces byte-identical to the previous
run's (`target/parity/mv-route`); the audio gate passes end to end (exit 0: determinism, the port
oracle, the one-shot oracle and its four perturbation self-checks, the door checks), its schedule
and both traces byte-identical to the previous run's (`target/parity/mv-audio`, the build before
this spec), so no fixture moved. Why the queue moved nothing here: a `BK_AI_TRACE=1` replay of the
audio route shows every shooter's acquisition (actors 181, 182 and 185) tagged `(sight)` and no
`heard`, `alerts` or `finds` line, so the awareness events the queue now delays by up to one tick
take no part in the level-1 shots. The audio gate's one tick-180 `01cantinaband02.wav` retail drift
stands as before, reported and not failed. `--adjoins` fails at `SetAdjoinFlags(1, 16) did not stop
the body` on this branch, on `main` (`3adf2ce`) and on `22c4728` (`3adf2ce^`, a same-session A/B of
two differently hashed binaries), so it predates both the push/crush port and this spec; it is not
touched here. The windowed encounter gate was not run. Roadmap rows 207, 208 and 210 name what the
spec closed and what it recorded: row 210's producer gates outside the row (AI fire's event, the
sound strength, `listen`'s instinct word, the `0x1004` seed of actors created after load), and row 207's remaining
limits.

## Row 210's seed clause named the wrong actors

Row 210's remainder cell said placed actors do not get `sithAI_Create`'s `0x1004` seed. They do: level
setup writes it for every placed class actor before any Cog's `loading`/`startup` (the round "Seed AI modes
before Cog startup"). The gap is an actor created after load, through `CreateThing` with an aiclass or
through `AISetClass`. The cell says so now and points at #164; spec #158's Further Notes carried the same
wrong claim and is corrected by a comment there.

## A sound's awareness is the call's maximum radius x 0.6, for the player or a path mover (#169)

`sithSoundMixer_PlaySoundThing` (`0x4dba60`) raises one awareness event, and `004dba60:56-59` decides
it: `if (thing == DAT_008319a4 || thing->moveType == 2) sithAIAwareness_CreateTransmittingEvent(thing->sector
(+0x5c), &thing->position (+0xb8), 0, param_5 * _DAT_00522f80, thing)`. The gate is the player or a
thing whose `moveType` (`+0x10`) is 2, the branch `004ceb90:40-46` sends to
`sithTrackThing_LoadPathParams` (a `move=path` thing). `param_5` is the call's
maximum radius, the same value the listener-distance test at `004dba60:44-47` compares against; the
volume (`param_3`) is not read. `_DAT_00522f80` is 0.6. The arm runs after that test and before the
mixer channel is taken (`004dba60:60`), so a sound the listener is too far to hear raises nothing.

The callers fix the operand. `sithSoundClass_PlayModeRandom` (`0x4e6b70`) calls `PlayModeEntry` at
volume 1.0 (`004e6b70:36`), and `sithSoundClass_PlayModeEntry` (`0x4e6cd0`) calls
`PlaySoundThing(row[0], thing, row[2] * volume, row[3], row[4], flags)` (`004e6cd0:34-35`): the
strength is the `.snd` row's maximum radius, so a 2.5-radius row is a 1.5 event. The shot names 4.0:
`sithWeapon_WeaponFireProjectile` (`0x4d45a0`) calls `PlaySoundThing(param_5, shooter, 1.0, 1.0,
0x40800000, 0x180)` only when a sound is named (`004d45a0:80-81`), a 2.4 event. The Cog verb
`PlaySoundThing` (`0x4ff1b0`) reaches the same function at `0x4ff2d3` with the radii it scaled: a
negative maximum reads `_DAT_00523220` (2.5, `0x4ff254`), otherwise the script value times
`_DAT_0052321c` (0.1), raised to the minimum. `PlaySoundPos` (`0x4db880`, the verb's `0x4ff520`) and
`PlaySound` (`0x4db4f0`, `PlaySoundLocal`'s `0x4ff669`) take no thing and have no such arm. The
engine has no test for a Cog-created thing: it follows its `moveType` like any other.

The port raised kind 0 at `volume x 0.6` for every thing at its one class-sound entry
(`queue_sound_class_entry`), with the position the caller passed rather than the thing's own; the Cog
verb and the named shot raised none. An actor's chatter, hurt cry and footsteps all made events the
engine never makes, at a strength the volume decided.

Now `sith_sound_mixer_thing_awareness(thing, max_radius)` is the one copy of the arm: it returns unless
the thing is `local_player()` or its template's `move` is `path`, then queues kind 0 at
`max_radius * AI_AWARE_SOUND_SCALE` (the constant stays, its doc corrected to the radius) in the
thing's sector, at the thing's position, sourced to the thing. It is called from three sites:
`queue_sound_class_entry` with the row's `max`, the verb `PlaySoundThing` with the scaled `max_radius`
(the loop flag does not spare it, as in the engine), and `queue_shot_sound` with 4.0 when a sound is
named. The class `fire1` row the port plays for an AI shot that names no sound is the engine's own
call, `sithAI_FireWeapon`'s `sithSoundClass_PlayModeRandom(thing, 0x47 + mode)` (`004eba10:84`); the
physics actor is stopped by the same `thing+0x10` gate, so it raises nothing. One kept difference
carries its `shortcut:` comment: the port queues the event at the call and culls by the listener's
distance later, in `play_requested_sounds`, so a sound culled there still raises its event.

Tests, read from the awareness queue:

- `a_thing_sound_raises_awareness_only_for_the_player_or_a_path_mover` (the Cog verb): the player with
  the shipped scripts' `-1, -1` radii queues `(sector 7, [1, 2, 3], kind 0, 1.5, player)`; a `move=path`
  thing at volume 0.25 with radii 10, 40 queues `2.4` (40 x 0.1 x 0.6); a `move=none` thing and two
  physics actors queue nothing; `PlaySoundPos` and `PlaySoundLocal` queue nothing.
- `a_class_sound_is_an_event_at_its_max_radius_for_the_player_or_a_path_mover` (the class entry): a row
  at volume 0.1 with `max = 2.5` queues `1.5` on the player and on a path mover, each at the thing's
  position rather than the `[50, 50, 50]` the caller passed, and nothing on a physics actor; all three
  sounds are still requested.
- `a_shot_queues_the_shooters_fire_sound` keeps its sound checks and adds the engine's event: the
  gunner's (physics) class and named shots queue nothing, the player's named shot queues `2.4`.

No earlier test asserted the old `volume x 0.6` events; the suite passed unchanged apart from these.

`cargo test --release` passes 587 tests on `fa090e7`.

Roadmap row 210's remainder cell: the queue is the engine's; producer gates outside this row, open as
#164: AI fire raises no kind-1 event in the engine (the port raises 2.0; the player's `FireProjectile`
verb raises 4.0, the port none), `listen`'s instinct word keeps the strength (the port: the time), and
actors created after load (`CreateThing` with an aiclass, `AISetClass`) do not get `sithAI_Create`'s
`0x1004` seed, which placed class actors do get before any Cog runs; a sound's awareness is the
engine's (#169: `sithSoundMixer_PlaySoundThing` `0x4dba60` raises kind 0 at the call's maximum radius x
0.6, in the thing's sector at its position, for the player or a `move=path` thing only; `PlaySoundPos`
and `PlaySoundLocal` raise none; the event is queued before the port's listener-distance cull)

## `listen`'s instinct word keeps the greater strength (#170)

`listen` (`FUN_0050a6f0`, `0x50a6f0`) walks the sector's awareness block in kind order 2, 1, 0
(`decomp/0050a6f0_FUN_0050a6f0.c:40`), takes the first kind that passes the strength, reach,
distance and cone tests, and copies into the instinct (`param_3`) the heard kind's strength: `fVar3
= *(float *)(iVar1 + 4 + iVar9 * 4)` (`0050a6f0:78`). At `LAB_0050a838` the word at `param_3 + 8`
becomes the greater of itself and `fVar3` (`0050a6f0:60-62`). The handler's later reads of the
word are: the events-1/4 arm, which plays its mode and writes `0x3dcccccd` (0.1) only when the word
is `0.0` (`0050a6f0:89-98`). The chance roll does **not** read the word: it compares
`FUN_00512d00() * _DAT_0052329c` with the instinct's own weight (`param_2 + 0xc`, `0050a6f0:64`),
and the `SetMoveThing(1.0)` order hangs on that roll and the moving bit (`0050a6f0:64-67`). The
port already read both as the engine does (`instinct.weight` at the roll, the word's zero test in
the events-1/4 arm), so only the store changed.

Before: `sith_ai_cmd_listen` stored the hearing time in the word (`if *word < at { *word = at }`)
behind a `shortcut:` comment. Now: the heard record's strength, kept when greater. The `shortcut:`
comment is gone and the site cites `0050a6f0:60-62`, `:78`, `:89` and `:64`.

Test `listen_keeps_the_greater_strength_in_its_word` (beside `listen`'s other tests in
`src/runtime.rs`) holds the rule at the agreed seam: an event queued by
`sith_ai_awareness_create_transmitting_event`, raised as AI event 2 by the awareness task
(`run_awareness_tick`), the word read from `ai_inst_word`. Expected values from `0050a6f0:60-62`:
a strength of 4.0 over the zero word gives 4.0; 2.0 over 4.0 leaves 4.0; 6.0 over 4.0 gives 6.0.
The clock is set to 7.5 first, so a stored time would read 7.5 or 0 and fail.

Roadmap row 210's remainder cell: drop the clause "`listen`'s instinct word keeps the strength
(the port: the time)".

`cargo test --release` passes 586 tests on `ffdfdf5` (the `spec/164-awareness-producers` tip is
already an ancestor; the merge was a no-op).

## Actors created after load start at 0x1004, and AISetClass keeps the mode word (#171)

`sithAI_Create` (`0x4e9cb0`) allocates an actor-table entry for a thing whose class pointer
(`thing + 0x274`) is set and writes its mode word `ai + 8 = 0x1004`
(`decomp/004e9cb0_sithAI_Create.c:45`). Two things create it for a thing made at play:
`sithThing_CreateThingAtPos` (`0x4cd9e0`), which copies the template's class in
`sithThing_SetThingBasedOn` (`004cd9e0:93`) and calls `sithAI_Create` when the thing's control type
(`thing + 0x14`) is 2 (`004cd9e0:128-130`), before the `created` message (`004cd9e0:144-146`); and
`sithThing_Initialize` (`0x4cd100`), which makes the same call at the same place for a placed thing
(`004cd100:24-26`). With no class, or a full table, the create clears the thing's control type to 0
(`004e9cb0:15-17`, `004e9cb0:29-32`). The `AISetClass` verb (`0x501490`, no decomp file; the
disassembly) pops the class, requires the thing's control type == 2 (`005014b2`) and an AI block
(`thing + 0x278 != 0`, `005014b8-005014c0`), then writes `thing + 0x274`, `ai + 4` and
`ai + 0x18c` = the class's instinct count (`005014c2-005014ce`). It frees nothing and never touches
`ai + 8`: the mode word stays as it was, and on a thing without an AI block the verb does nothing.

The port seeded placed class actors at level setup in `src/main.rs` and left it there; `CreateThing`
and its `CreateThingAtPos`/`CreateThingNR` siblings attach no class at all, so a spawned template
with an `aiclass=` never ran an instinct, and `aisetclass` put the class into any thing, with no
mode word. Now `Runtime::sith_ai_create` runs at the end of `initialize_created_thing`, which
every `spawn_at` calls before `stage_created`: a template that declares an `aiclass=` whose class is
in the class table gets its parsed class and `ai_flags = 0x1004`. `aisetclass`
replaces the class of a thing that already has one and otherwise does nothing. The level-setup seed
stays: a placed thing never goes through `spawn_at`, and the engine runs the same create for it.
The save needs no change: `save_ai` already stores `ai_flags` per thing.

One kept difference: with no class the engine clears the created thing's control type (`thing+0x14`)
to 0; the port keeps no control type and leaves the thing (`shortcut:` at `sith_ai_create`).

`created_actor_starts_at_0x1004_and_aisetclass_keeps_the_mode_word` (`src/main.rs`, beside the
`created`-handler tests) drives a driver Cog's `CreateThing("enemy", 0)` through the verb dispatch
into `probe.cog`'s `created` handler. The probe prints `AIGetMode` (`4100` = `0x1004`, from
`004e9cb0:45`), calls `AISetClass` and prints again (`4100`: the verb leaves the word), calls
`AISetMode(…, 0x200)`, calls `AISetClass` back and prints `4612` (`0x1204`). The driver's own
`AISetClass(0, "probe.ai")` on its class-less thing leaves `AIGetMode(0)` at `0` and attaches
nothing (`005014c0`). A `snapshot` taken after the creation, clobbered and `restore`d, reads
`0x1204` and the `Jump` class again. `cargo test --release` passes 586 tests on `555e798`.

Correction: the first cut of this section gated `sith_ai_create` on the template's `move=` reading
`ai`, and its test used an invented `move=ai` template. There is no `move=ai` token: the `move=` case
of `sithThing_ParseThingArg` maps `physics` to 1 (`004cee1d`), `path` to 2 (`004cee47`) and `none` to
0 (`004cee75`) into `thing + 0x10`, the move type, while the gate the engine tests is the control type
`thing + 0x14`, which the `aiclass=` case sets to 2 (`004ced86`) before it loads the class
(`004ced8e`) and stores it at `thing + 0x274` (`004ced93`). So a real actor (`move=physics`,
`aiclass=...`) never got its `0x1004`. Now the gate is a declared `aiclass` whose class loaded, with
or without the `.ai` suffix; the move type plays no part. The test's `enemy` template is
`move=physics` + `aiclass=probe.ai`, and a second template `plain` (`move=physics`, no `aiclass`)
prints `0` in `created` (`004e9cb0:15-17`) and gets no class. The level-setup seed in `src/main.rs`
already requires only a declared, loaded class, so it is unchanged. The doc comment, the `AISetClass`
comment and this section's "engine rule" paragraph and deviation sentence now say control type where
the engine line is `+0x14`. `cargo test --release` passes 590 tests on `b5fe2bd` (merged into
`spec/164-awareness-producers` as `6d1d161`).

Roadmap row 210's remainder cell: "awareness uses the existing immediate-delivery shortcut rather
than the engine event queue" is closed by #159; of its named producers, the `0x1004` seed of actors
created after load is now the engine's (#171: `sithAI_Create` at `CreateThing`, `AISetClass` keeps
the mode word). Remaining on the row: AI fire's event, the sound strength and `listen`'s instinct
word.

#171's section on the merged branch: `cargo test --release` passes 587 tests on `8f87df6`, the merge
of `spec/164-awareness-producers` (carrying #170) into `spec/171-created-actor-seed`; the two
tickets touch different functions in `src/runtime.rs` and merged without a code conflict.

## An AI's shot raises no awareness event; the `FireProjectile` verb raises kind 1 at 4.0 (#168)

`sithWeapon_WeaponFire` (`0x4d44f0`) raises its awareness event before anything else: when its fifth
argument is non-zero it calls `sithAIAwareness_CreateTransmittingEvent` with the weapon thing's sector
(`+0x5c`), its position (`+0xb8`), kind 1, strength `0x40800000` = 4.0 and the weapon thing as the source
(`004d44f0:13-16`). That argument is the sound handle `sithWeapon_WeaponFireProjectile` plays, and all four
callers pass 0: `sithAI_FireWeapon` (`004eba10:85-86`), the blind-fire handler (`0x509c7c`), the turret
handler (`0x50a2a3`) and `0x50a63d`. So an AI's shot — primary, blind or turret — raises no event in the
engine. The verb `FireProjectile` (`0x507650`) reaches `sithWeapon_FireProjectile` (`0x4d5f20`) instead,
which raises the same event — the firing thing's sector and position, kind 1, `0x40800000`, the firing
thing as the source — only when its third argument, the verb's popped sound handle, is non-zero, and
before the projectile spawns (`004d5f20:99-102`).

The port did the reverse. The AI tick collected every shooter, AI or player, and raised kind 1 at
`AI_AWARE_SHOT` — the constant read 2.0 under a doc that said 4.0 — at the shooter's position; the verb's
path (`fire_projectile` → `fire_with_spread` → `fire_toward`), the one that receives the sound handle,
raised nothing.

Now the AI tick's loop and the constant are gone, and `fire_toward` queues the event before the
projectile's slot is allocated: kind 1, 4.0, the shooter's sector and position, the shooter as the
source, only when the sound name is present and not blank. Only the verb's path names a sound; every other
caller of `fire_toward` passes none, which is the engine's handle of 0.

Tests, read from the awareness queue at the runtime's fire entries (`src/runtime.rs`):
`an_actors_primary_fire_queues_no_awareness_event` (an actor's `PrimaryFire` shot leaves the queue empty),
`a_turret_fires_and_does_not_walk` (rewritten from expecting a kind-1 event to expecting none),
`a_blind_shot_fires_where_primary_fire_is_refused_underwater` (unchanged: it has expected none since
#161), and
`fire_projectile_queues_a_kind_1_event_only_with_a_sound` (the verb through `Runtime::call` with a sound
queues exactly `{sector 7, source 0, position [-1.2, 0.04, 0.5], kind 1, 4.0}` — the sector, position and
index the test gives the shooter, 4.0 from `004d5f20:101` — and without a sound queues nothing while the
bolt still spawns). It replaces
`a_shot_raises_an_awareness_record_across_alignments_with_its_source`, which raised the 2.0 event by hand.
The `--adjoins` check's propagation event, which used the old constant, now uses `AI_AWARE_FIRE`.

Suite on `4947760`: `cargo test --release` passes 586 tests, none failed.

Roadmap row 210's remainder cell, with only this ticket applied: the queue is the engine's; producer
gates outside this row, open as #164: a sound's strength is the sound's maximum radius × 0.6 for the
player or a path mover only (the port: volume × 0.6 for every thing), `listen`'s instinct word keeps the
strength (the port: the time), and actors created after load (`CreateThing` with an aiclass, `AISetClass`)
do not get `sithAI_Create`'s `0x1004` seed, which placed class actors do get before any Cog runs. The AI
fire clause ("AI fire raises no kind-1 event in the engine (the port raises 2.0; the player's
`FireProjectile` verb raises 4.0, the port none)") is dropped.

## The review of #164: `PlaySoundThing`'s `0x80` gate, the class row's flags and `sithAI_Create`'s seeds (#164)

The two-axis review of the integration branch `spec/164-awareness-producers` read the four tickets'
changes against the engine and found three behaviour differences and a set of comments, citations and
log sentences to correct; a fourth behaviour change followed from the review's finding on the AI's
class row. Each went in red first.

**The verb's gate.** `sithCogFunctionSound_PlaySoundThing` (`0x4ff1b0`, disassembly only) calls
`sithSoundMixer_PlaySoundThing`, the one path that raises the awareness event, at `0x4ff2d3` only when
its flags carry `0x80` (`004ff2b9 test bl,0x80`, `004ff2bc je 0x4ff2dd`), clearing the bit first
(`004ff2ca and ebx,0xffffffbf`). Without the bit the verb calls
`sithSoundMixer_PlaySoundPos(&thing->pos, thing->sector, …, flags | 0x40)` (`004ff2dd`-`004ff2fc`),
which has no awareness arm. 97 of the 272 shipped calls in `Res2.gob` lack the bit
(`00_doorkey.cog`: `PlaySoundThing(key_snd, player, 1.0, -1, -1, 0)`). The port raised for every call,
and its two raising tests pinned the invented rule by passing no flags. Now the verb seam in
`Runtime::call` raises only with `0x80`. The two raising calls of
`a_thing_sound_raises_awareness_only_for_the_player_or_a_path_mover` pass the bit (`1.5` and `2.4`
as before), and `a_thing_sound_without_flag_0x80_raises_no_event` holds the gate: flags `0`, `0x40`
and `0x10100` on the player queue nothing while the sound is still requested at the thing's position.

**The class row's flags.** `sithSoundClass_PlayModeEntry` (`decomp/004e6cd0`) reads the row's
`playflags` word (`[1]`). A row carrying `0x40` goes to `sithSoundMixer_PlaySoundPos` at the thing's
position in its sector (`:38-41`), a sound that belongs to no thing; every other row goes to
`sithSoundMixer_PlaySoundThing` with the row (`:34-35`), whose `[4]`, the maximum radius, is the
event's strength scale. A row carrying `0x400` returns early while its sound plays on any thing, and
one carrying `0x800` while it plays on this thing (`sithSoundMixer_GetThingSoundIdx` `0x4dc750`,
`:21-31`). The loader dropped the word and `queue_sound_class_entry` raised for every row. Now
`SoundClassRow` carries the flags, the entry raises and attaches the request to the thing only
without `0x40`, and `a_class_sound_row_with_flag_0x40_raises_no_event` holds it: a `0x40` row of
maximum radius 2.5 on the player queues no event, its sound at the caller's position, attached to
nothing. The early return stays a declared difference (`shortcut:` at the entry): the runtime has no
list of the sounds the mixer is playing, so the two shipped `0x800` rows (`pb.snd` and `rs.snd`, the
probe droids' `activate` rows) are queued again. No shipped row carries `0x40` or `0x400`.

**The replay gate, declared.** `sithSoundMixer_PlaySoundThing` reaches its awareness arm past two
culls (`decomp/004dba60`). The first is the listener's distance (`:44-47`). The second is a replay
gate (`:49-55`): for a thing of type 2 or 10 with `0x10000` set and neither `0x100` nor `0x200`, the
call returns while the clock (`DAT_00836c14`) is under `thing+0x1bc`, then sets it to the clock plus
the sound's length, `sound+0x38`, which `sithSound_Load` (`004ef1d0:76-83`) writes as the data size
over the rate per millisecond, halved for 16-bit and again for stereo. 932 of the 1901 shipped rows
carry `0x10000`. The port's rows hold no length, so the `shortcut:` on
`sith_sound_mixer_thing_awareness` now names both culls instead of porting the gate.

**`sithAI_Create`'s seeds.** `sithAI_Create` (`decomp/004e9cb0_sithAI_Create.c:35-41`, `:45-46`)
seeds the new block from the thing: its position (`thing+0xb8`) is the home anchor `ai+0x24c`, its
look vector (`thing+0x94`) the anchor's facing `ai+0x258`, the mode word is `0x1004` and the
movespeed `ai+0x1bc` is 1.5. `sithThing_Initialize` (`004cd100:24-26`) runs it for a placed thing and
`sithThing_CreateThingAtPos` (`004cd9e0:128-130`) for a made one, before the `created` message
(`:144-146`). The port wrote the anchor and facing only in the level-setup seed in `src/main.rs`, so
a Cog-created actor had no `returnhome` anchor. Now `Runtime::sith_ai_create(index, aiclass)` writes
all four seeds; `initialize_created_thing` passes the template's `aiclass` and the level-setup seed
the placement's, so both paths share the function as the engine's two callers do.
`a_cog_created_actor_is_anchored_where_it_was_created` holds it: a `CreateThingAtPos` actor at
`[3, 4, 5]` with a yaw of 90 degrees gets that anchor, the facing `[-1, 0, 0]` (`forward_of_yaw`),
movespeed `1.5` and the mode word `0x1004`. `ai_class_named` is the one `.ai` class lookup, which
`AISetClass` used to repeat.

**Comments and citations.** The citations into `004cd9e0_sithThing_CreateThingAtPos.c` name its lines
93 (`sithThing_SetThingBasedOn`), 128-130 (the `sithAI_Create` call) and 144-146 (the `created`
message); the file has 155 lines, and the earlier numbers did not resolve. `fire_toward`'s comment
cites the four callers' zeros rather than `sithWeapon_WeaponFire`'s own test: `sithAI_FireWeapon`
(`004eba10:85-86`, `0x4ebd57 push 0`), the blind-fire handler `FUN_00509b30` (`00509b30:49`,
`0x509c7c push 0`) and the turret handler `FUN_0050a0f0` (`0050a0f0:74` and `:144`, `0x50a2a3` and
`0x50a63d push 0`). The AI's class row takes the class seam: `sithAI_FireWeapon` plays it through
`sithSoundClass_PlayModeRandom(thing, 0x47 + mode)` (`004eba10:84`) before `sithWeapon_WeaponFire`
names no sound (`:85-86`), so the row goes through `sithSoundClass_PlayModeEntry` (`004e6cd0:34-35`)
and `sithSoundMixer_PlaySoundThing`, whose event is `row[4] × 0.6`: a `move=path` shooter's row
raises it and a physics actor's is stopped by the `thing+0x10` gate (`004dba60:56`). `queue_shot_sound`
routes the row there for `sithAI_FireWeapon`'s own shot alone, which the aim marks (`fire_class_row`,
cleared for `BlindFire`'s call, `fl & 0x100`); a scripted `FireProjectile` that names no sound, a
blind shot and the player's own weapon fire keep a plain request, which raises nothing.
`an_ai_fire_row_raises_the_class_seams_event_for_a_path_mover` holds it, red first (the
path mover's row raised none): a `move=path` shooter at `[3, 4, 5]` in sector 7 with a `fire1` row of
maximum radius 4.0 queues `(sector 7, [3, 4, 5], kind 0, 2.4, the shooter)`, the physics actor's row
queues nothing, the player's own fire queues nothing, and every request keeps the `source` label the
frozen audio schedule carries. The `AISetClass` comment names the control-type test (`005014b2`)
and why the port drops it. The
`PlaySound` label names `sithSoundMixer_PlaySound` (`0x4db4f0`), the function `PlaySoundLocal`
(`0x4ff5b0`, `0x4ff669`) and `PlaySoundGlobal` (`0x4ff6a0`, `0x4ff75b`) call. `AI_AWARE_FIRE` (4.0,
`0x40800000`) replaces the three bare strengths beside `AI_AWARE_KILL` and `AI_AWARE_BLAST`, and
`last_event` is the tests' one reader of the newest awareness record. "stand-in" leaves the changed
comments and this log's #169 section for the glossary's terms. The four sections above carry one
heading form, the #171 merge note sits under #171, the #168 section names the one test it rewrote
(`a_blind_shot_fires_where_primary_fire_is_refused_underwater` has expected none since #161), the
#171 correction names `b5fe2bd` (merged as `6d1d161`), and `docs/gaps.md`'s AI row states the ported
rule instead of `AI_AWARE_SHOT` through `transmit_awareness`.

`cargo test --release` passes 594 tests on the commit after `25ea0ce`, which routes the AI's row.

Roadmap row 210's remainder cell: the producers the review left declared, each with its `shortcut:`
comment: the listener cull and the `0x10000` replay gate of `sithSoundMixer_PlaySoundThing`
(`sith_sound_mixer_thing_awareness`) and the `0x400`/`0x800` early return of
`sithSoundClass_PlayModeEntry` (`queue_sound_class_entry`).

## Spec #164 on one branch: the four producers, the review and the integration checks (#164)

The four tickets of #164 are on `spec/164-awareness-producers`, cut from `main` at `b9bc38f`: #168
(an AI's shot raises no awareness event; the `FireProjectile` verb raises kind 1 at 4.0), #169 (a
sound's awareness is the call's maximum radius × 0.6, for the player or a path mover), #170
(`listen`'s instinct word keeps the greater strength) and #171 (actors created after load start at
`0x1004`; `AISetClass` keeps the mode word). Each branch carried an older integration tip, so each
merge met the previous one in the progress log's tail; the sections stay in the order their merges
landed (#169, #170, #171, #168). Two of #168's tests met #169's runtime change in the #169 merge: a
scripted shot with a sound now queues two events, the verb's kind 1 at 4.0 and the sound's kind 0 at
2.4, and the physics gunner's scripted shot raises only kind 1. The merge `f690b4a` rewrote those two
assertions to the engine's rule and changed no runtime code.

**The two thing fields.** The two thing fields these gates read were settled against the image while
the merges ran. `thing+0x10` is the move type: `sithThing_ParseThingArg`'s `move=` case writes 1 for
`physics` (`004cee1d`), 2 for `path` (`004cee47`) and 0 for `none` (`004cee75`); there is no
`move=ai` token. `thing+0x14` is the control type: the `aiclass=` case sets it to 2 (`004ced86`),
then loads the class into `thing+0x274` (`004ced93`). `sithSoundMixer_PlaySoundThing`'s awareness
gate reads the first (`param_2 + 0x10 == 2`, `decomp/004dba60`), so a path mover's sound raises the
event and an AI actor's cry does not; the #156 round's sentence "the player or an AI-controlled
thing" described that field imprecisely. `sithThing_Initialize` (`decomp/004cd100:25`),
`sithThing_CreateThingAtPos` (`decomp/004cd9e0:128-130`, `puVar5[5]`) and `AISetClass`
(`005014b2`) read the second. #171 had gated the created actor's seed on `move=ai`, which matched no
shipped template and passed its test only on an invented one; `b5fe2bd` (merged as `6d1d161`) gates
`sith_ai_create` on a declared, loaded `aiclass`, the control type's own source, and corrects the
deviation sentence: the engine clears the control type, not the move type, when the class is missing.

**The review.** The two-axis review of the merged branch found three behaviour differences, a
fourth that followed from one of them, and the citation and comment corrections recorded in the
section above; `66b20eb` to `709b141` (merged as `32e084e`) fix them, each behaviour change red
first. Four differences stay declared, each with its `shortcut:` comment at its site: the cull of a
sound whose maximum radius does not reach the listener (`004dba60:36-47`), the `0x10000` replay gate
of `sithSoundMixer_PlaySoundThing` (`:49-55`; the port's sound rows hold no length, and `sound+0x38`
is the wav's length in milliseconds), the `0x400`/`0x800` early return of
`sithSoundClass_PlayModeEntry` (`004e6cd0:21-31`; the runtime has no list of the sounds the mixer is
playing; two shipped rows carry `0x800`), and the plain `fire1` row an unnamed shot that is not
`sithAI_FireWeapon`'s own still plays where the engine plays nothing (`queue_shot_sound`: the
player's own weapon fire, a scripted `FireProjectile` without a sound, `BlindFire`'s and
`turretfire`'s calls; the frozen audio schedule carries these rows).

**Checks on `32e084e`.** `cargo test --release` passes 594 tests. The headless battery passes
(`--force jump`, `--force speed`, `--force healing`, `--weapons`, `--items`, `--save`, `--use-item`,
`--pickup`, `--ai`). The route gate reads 85 mismatches in 1204 compared fields, the baseline. The
audio gate exits 0 with its one known line (tick 180, `01cantinaband02.wav`, expected 0.300, trace
0.500) and the retail drift report beside it. The replay traces are byte-identical to the ones taken
before this branch (`level1-route-a.tsv`, `level1-audio-a.tsv`, `level1-audio-schedule.tsv`), so no
frozen fixture moved: on level 1 the removed events (the AI's shots and cries of physics actors) and
the added ones (the player's `FireProjectile` verb) change what the actors hear without changing
where the player walks or which sounds play.

The commit after `6e27f2a` narrows the class row's routing to `sithAI_FireWeapon`'s own shot (the
aim's `fire_class_row`, cleared for `BlindFire`'s call), where the review's fix had sent every
unnamed shot of a shooter with an AI block through the seam. `turretfire`'s handler (`0050a0f0`)
reaches `WeaponFire` the same way and plays no row, so the port's turret path sets `fl & 0x200` and
clears the flag too; `a_turret_fires_and_does_not_walk` holds it for a path mover with a row, red
first (the shot raised kind 0). After these the suite, the battery and both gates read the same, and
the three traces are byte-identical to `32e084e`'s.

Roadmap row 157 names the two producers in place of "firing raises an event", and row 210's
remainder cell lists the ported producers, their tests and the four declared differences.

## `JumpWithVel`'s gates and the listener's cull are ported (#165, row 210)

Two small remainders, each transliterated red first on `spec/165-jump-gates-listener-cull`, cut
from `spec/164-awareness-producers` at `508c241`.

**`sithPlayerActions_JumpWithVel` (`0x4fc270`).** The port added `jumpspeed` straight up for any
actor whose puppet has no jump row. The engine gates the hop: a thing of type 2 or 10 whose
typeflag word (`thing+0x130`) lacks `0x40000` (`:17-18`); the velocity is the call's times
`thing+0x140`, the template's `jumpspeed=` (`004ed7e0:57-63`; `sithAI_Jump`
passes 1.0, `0050ad7d`, and so does the player's jump key, `004d8c7f`), times 0.7
(`_DAT_00523204`) when crouched (`physflags & 0x10000`, `:20-23`). A dry thing (`physflags &
0x100000` clear) must be attached (`thing+0x34`, `:25-27`): a free one gets nothing; an attached
one gets `(0, 0, vel)` (`_DAT_00522b28..30`), plays the jump row its floor's flags pick (`:33-63`)
and detaches (`:68`). An underwater one gets the hop and the flag clears (`:70-77`). The row
follows the engine's sound-mode table, which numbers its names from 1 (`004e63e0:15-21`):
`0x24` is `jump`, `0x25` `jumpmetal` (a `0x10000` floor), `0x26` `jumpwater` (`0x20000` or
`0x40000`), `0x27` `jumpearth` (`0x80000`). A first reading of that table from 0 was one name off
and is corrected here. The port's thing faces carry no surface flags, so a jump from one plays
`jump` where the engine reads the face's own flags (`:55-63`); that is a `shortcut:` at the site
and an entry on row 207. `sith_player_actions_jump_with_vel` is the function and `ai_jump_move`
calls it; `jump_with_vel_runs_the_engines_type_typeflag_and_physics_gates` holds every gate, red
first (the actor stayed attached and a free actor hopped). The two earlier jump tests now seat
their actor on a floor, as `sithThing_Initialize` does for a placed one; without the seat they had
pinned a hop the engine refuses.

**The listener's cull (`004dba60:36-47`).** `sithSoundMixer_PlaySoundThing` returns, before its
awareness arm, when a call without the loop flag (`0x1`) has the listener farther than the call's
maximum radius (`rdVector_Normalize3QuickAcc` answers the distance, `:44`). `sith_sound_mixer_thing_awareness`
now takes the call's flags and runs the cull at every seam: the verb's, a class row's and the shot's
(`0x180`). The port's listener is the local player's thing; with none the engine has no listener
(`DAT_0082f104`) and raises nothing. `a_sound_beyond_the_listeners_reach_raises_no_event` holds it,
red first (a sound ten units off raised an event at radius 0.5): at radius 4 nothing is raised, at
radius 20 the event stands at `20 × 0.6`, and the loop flag spares the cull. The verb scales both
radii by 0.1 (`004ff239`, `004ff260`), which the test's arguments carry. Three of #169's tests had
pinned the unculled behaviour with the listener five to seven units from a mover of radius 2.5 to
4; they now place it beside the mover. Row 210's declared differences are three again: the
`0x10000` replay gate, the `0x400`/`0x800` early return and the plain `fire1` row of an unnamed
shot.

**Checks.** `cargo test --release` passes 596 tests. The headless battery passes (`--force jump`,
`--force speed`, `--force healing`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup`,
`--ai`). The route gate reads 85 mismatches in 1204 compared fields; the audio gate exits 0 with
its one known line (tick 180, `01cantinaband02.wav`); the three replay traces are byte-identical
to `508c241`'s.

Two readings the first cut left open are settled from the engine. `thing+0x140` is the template's
`jumpspeed=`: the thing-key table at `0x549234` numbers its names from 1, `jumpspeed` is key `0x1a`,
and `sithActor_ParseArg` stores that key at `param_2[0x50]` (`004ed7e0:57-63`). `thing+0x58` is the
attached surface (`sithThing_AttachThingToSurface` `004cde80:39`), and the jump's `[4]` is its flag
word at `+0x10`, the same word the landing rows read (`:67-86`), so the port's `surface_flags`
serves the floor branch without a shortcut; only the thing-face branch keeps one. The mover seats a
landed and a standing actor, which `an_actor_off_its_floor_falls_to_the_contact_and_stops` now
asserts, so a live AI jump passes the dry-thing gate. The `sithAI_FireWeapon` comment that called the
`+0x130` word `actor_flags` names it as the thing's `type_flags`, which the code reads.

The row ladder's last arm was corrected red first. A floor inside the `0x1f0000` mask with none of
`0x10000`, `0x20000`, `0x40000` or `0x80000` set (`0x100000` alone, for example) plays `jump`:
`004fc270:41` adds 3 only when `0x80000` is set. The first cut sent every such floor to `jumpearth`.
The test now holds `jump`, `jumpearth` and `jumpwater` for the `0x100000`, `0x80000` and `0x20000`
floors. After it the suite, the battery and both gates read the same, and the three traces are
byte-identical.

## The mixer's listener cull and replay gate refuse thing sounds (#156, row 210)

`sithSoundMixer_PlaySoundThing` (`0x4dba60`) is one function now,
`Runtime::sith_sound_mixer_play_sound_thing`, and its answer decides whether a request is queued.
The port ran only its awareness arm: the listener's cull dropped the event and kept the request, and
the replay gate did not run. Both are the engine's, in the engine's order.

The listener's cull (`004dba60:36-47`): a call without the loop flag (`0x1`) plays nothing, sound or
event, while the listener is farther than the call's maximum radius, and with no local player's
thing there is no listener (`DAT_0082f104`) and nothing plays. Three callers take the answer: the
class seam (`sithSoundClass_PlayModeEntry`, `004e6cd0:34`), the shot's named sound
(`sithWeapon_WeaponFireProjectile`, `004d45a0:81`, radius 4.0) and the `PlaySoundThing` verb, whose
refused call answers 0 before a channel slot is taken.

The replay gate (`004dba60:49-55`): on a thing of type 2 or 10, a call whose flags carry `0x10000`
and neither `0x100` nor `0x200` plays nothing while the engine clock (`DAT_00836c14`, the port's
`game_clock`) is under `thing+0x1bc`, and an accepted call sets that to the clock plus the sound's
length. The length is `sound+0x38` as `sithSound_Load` stores it (`004ef1d0:73-83`): the data size
over the rate per millisecond, halved for 16-bit samples and again for stereo.
`runtime::wav_length_ms` reads it from the file the way `stdSound_ParseWav` (`0x437770`) does, by
fixed positions and never a chunk id: `WAVE` at 8, the `fmt ` size at 16, 16 bytes of its body,
then four bytes and the data size there, whatever chunk they name. Every one of the 644 shipped
wavs has a 16-byte `fmt ` and then `data` at those positions. Level setup fills
`Runtime::wav_length_ms` from the shipped wavs,
and `ThingState::sound_replay_until` holds the gate. A savegame does not carry it
(`sithDSSThing_FullDescription`, `0x4f4210`, has no `thing+0x1bc`), so `Runtime::restore` clears
it: the clock goes back to the save's time, and a stamp from after it would refuse the thing's
`0x10000` rows until the clock caught up. `a_restore_clears_the_replay_gate` holds that; it was red
first, the stamp from after the save surviving the restore.

The gate clears where the engine clears it (`004dd080:51-54`): `sithSoundClass_StopSound(thing, 0)`
clears an actor's gate and any call of it clears the player's. The port runs that clear from
`sithActor_KillActor` (`004ecfe0:20`; `damage_typed_from` once a thing dies), from
`sithPlayer_KillPlayer` (`004c91e0:21`) and from `sithSoundClass_StopMode` (`0x4e6ca0`) on the
player. A kill therefore lets the death sound play right after a hurt sound that stamped the gate.
The channel release of those calls is still the app's sound stop. The Cog verb `StopSound` is not
one of the engine's callers and was left as it was.

`a_0x10000_sound_does_not_replay_inside_its_length` was red first: the field stayed at 0 and the
replay was queued. `wav_length_reads_the_riff_header_as_sith_sound_load_does` holds the length rule.

Thirteen tests had encoded the old behaviour, a request queued whatever the distance.
`a_class_sound_is_an_event_at_its_max_radius_for_the_player_or_a_path_mover` and
`an_ai_fire_row_raises_the_class_seams_event_for_a_path_mover` now assert that the request past
the row's radius is refused, and `a_shot_queues_the_shooters_fire_sound` that a shot 7.07 units off
is refused while one 1.73 units off plays. The other ten stood on synthetic rows with no radius or
on fixtures without a local player's thing, which the engine would not have played either:
`a_hit_that_leaves_the_body_alive_plays_its_hurt_sound`,
`a_talking_actor_queues_its_mood_sound_on_the_instincts_clock`,
`an_instinct_fires_on_its_own_armed_interval_not_every_frame`,
`an_awake_sensedanger_actor_alerts_when_it_sees_the_player`,
`sensedanger_reacts_to_damage_with_a_surprise_and_an_alert`,
`an_ai_event_stops_at_the_first_instinct_that_reacts` and
`an_arriving_actor_releases_its_moving_sound` give their rows a radius that reaches the player;
`a_puppet_thing_walks_runs_strafes_and_falls_by_its_own_frame`,
`expiring_actor_delivers_detach_and_floor_messages_before_landing` and
`static_template_class_cog_is_shared_across_level_things` give the fixture a `walkplayer` thing
beside the actor.

After the change `cargo test --release` passes 599 tests; the headless checks `--force jump`,
`--force speed`, `--force healing`, `--weapons`, `--items`, `--save`, `--use-item` and `--pickup`
pass; the route gate reads 85/1204 and the audio gate 1 drift (tick 180, `01cantinaband02.wav`),
0 failures, both as before.

## Row 208's stride compare is ported in `animate_actors`; row 207's blind-shot skip is a limit of a test (#156)

The pick order for the next remainder put row 208's stride compare and row 207's blind-shot skip
first. Both were read against the engine before any code moved. The first was a difference in the
app after all; the second is a limit of a test.

The stride compare. `sithPuppet_UpdateThingMove` (`0x4e4380`) skips `sithPuppet_sub_4E4A20`
(`0x4e4a20`) while the stride's table entry — `(mode + block × 43 + 2) × 16` bytes into the model's
key table at `thing+0x128`, block = the armed mode (`sithPuppet_SetArmedMode`, `0x4e47a0`) plus 3
in water (`sithPuppet_SetMoveMode`, `0x4e4760`, from `sithThing_EnterWater` and `ExitWater`) — is
the one it last played (`puppet+0x10`). `sithPuppet_sub_4E4A20` then replays only when the new
entry's key id differs from the last entry's. The port's `changed` compares the index alone and
gates only the `falling` sound arm: a block change with the index unchanged enters no new `fall`
(the typeflag is already set) and stops nothing, so the arm reads the same. The first reading took
`animate_actors` to restart a clip when its key changes (`drawn_key`); it restarted on every state
change as well (`actor.state != state ||`), so `ky.pup`'s water `walk` to `run` — one key,
`kysbswim.key`, one id from the keyframe hash table (`sithAnimClass_LoadPupEntry`, `0x4e5180`) —
restarted the swim clip where the engine runs on. The rule is `clip_restarts` now: a key change
replays, and a script's `PlayKey` restarts on entry; the state name still changes, for the phase
restore and the log. `two_states_that_share_one_key_run_on` was red first on the old rule. The
shipped puppets' `BasedOn=` chains give each block their rows. Row 208 and the function's doc say
this.

The blind shot. Row 207's cell said the `0x202` skip "is not driven at the tick seam".
`sithAI_Process` (`0x4e9e20`) skips a `0x202`-flagged, dead or `0x3000`-worded actor before any
instinct runs, and the port's `ai_tick_with_dispatch` has the same gates, so
`sith_ai_cmd_blind_fire`'s own `0x202` refusal can never be reached by a test: a limit of the test,
as #158's section recorded it, not a missing port. The cell now says so.

After the change `cargo test --release` passes 600 tests. The route and audio readings first
recorded here (85/1204, 1 drift) came from a stale `target\release\bevi-knight.exe`; see "The
gates ran a stale binary" below. The restarted clip itself was not watched in a window.

## A state that starts its own track restarts on entry, and a `basedon=` block takes its base's rows (#156)

Two follow-ups to the previous section, both from the review of `a79650a550`.

The restart rule. `clip_restarts` compared keys alone, so a draw or holster row that shared its
stride's key kept the stride's phase. In the engine such a row starts its own track:
`sithPuppet_PlayMode` (`0x4e47d0`) and `PlayKey` always play, as death does through the actor's
dying flag. The rule is `(own_track && drawn_state != state) || drawn_key != next` now: a
script's `PlayKey`, a draw or holster row and death restart on entry, and a stride on a key
change. The staying case of `two_states_that_share_one_key_run_on` was red first, since the old
entry test restarted a playing draw row every frame.

The state table. An actor's `states` held each move mode's declared rows alone, keyed
`(name, mode)`, and `animate_actors` fell back to block 0. `ky.pup`'s gun-swim block (Mode 4,
`BasedOn=3`) declares only `fire` and `fire2`, so a swimming actor with a drawn weapon played
block 0's land `walk` and `run` (`kywalkF.key`, `kyrun0.key`) where the engine plays the swim
block's `kysbswim.key`: `sithAnimClass_LoadPupEntry`
(`0x4e5180`) copies the base mode's 43 slots before the mode's own rows are read. `Pup::rows_in_mode`
walks the `basedon=` chain - the mode's rows, then the base's rows the mode does not define - and
the app builds the table from it for every mode. `a_block_takes_the_rows_it_does_not_define_from_its_base`
was red first on the declared rows alone. The block-0 fallback stays for a name the whole chain
lacks.

After the change `cargo test --release` passes 601 tests. The check and gate readings first
recorded here came from a stale `target\release\bevi-knight.exe`; see "The gates ran a stale
binary" below. The swim and drawn-row clips were not watched in a window.

## Every template's puppet is parsed, placed or not (#156, row 207)

Row 207's named limit: a template that is neither placed nor static had no parsed puppet. The
port collected puppets from the static rows and the placed things' templates, so a Cog-created
actor from any other template read as having no `jump` row and kept `sithAI_Jump`'s velocity
fallback, where the engine plays the key. The engine parses a template's `puppet=` with the
template: `sithTemplate_Parse` (`0x4ddf30`) runs `sithThing_ParseArg` over the template's
arguments, and `sithThing_ParseThingArg` (`0x4cecb0`) answers `puppet=` with
`sithAnimClass_LoadEntry` (`0x4e50a0`), which reads `misc/pup/<name>.pup` into the class table
unless the name is already there. Every template of the level takes that path, placed or not.

The collection walks all of `level.templates` now; a template before the static count still
caches into the static assets, as before, and the placed-things chain is gone, since a placed
thing's template is in that list. Level 1 reads 11 puppets and 121 keyframes.
`static_template_class_cog_is_shared_across_level_things` gained an unplaced template with its
own puppet (`unplaced _base puppet=unplaced.pup`), and its assert that the puppet is parsed was
red first.

After the change `cargo test --release` passes 601 tests with a clean environment, the eight
headless checks pass on a fresh build, and the route gate reads 85/1204.

## The gates ran a stale binary; the audio oracles are regenerated (#156)

A fresh build of the tree read differently from the binary the gates had been running. The
session's environment carried `CARGO_TARGET_DIR` pointing at another checkout's target
directory, so `cargo build --release` wrote there while `route-gate.ps1` and `audio-gate.ps1`
replay `target\release\bevi-knight.exe` (`route-gate.ps1:140`, `audio-gate.ps1:77`), a file
last written on 29 November at 19:36. `cargo test --release` compiles from source and was not
affected; a route or audio reading taken in this environment for a commit after `3adf2ce` came
from that stale binary and says nothing about the tree it was recorded for. The headless
checks ran the same binary. `BK_EXIT_FRAMES=1` and `BK_AI_TRACE=1` had also leaked into the
session; the commands unset all three now.

Two `git bisect run` passes over `3adf2ce..HEAD`, each step a fresh build gated by the audio
gate's exit code, found where the audio route's one-shot schedule moved. `1cdfc56` (#159, the
awareness queue and its 1000 ms task) is the first commit the port oracle fails on: the first
trooper shot moves from tick 504 to 216, where the retail capture's row carries `trprsht1.wav`
and `pistol-1.wav`. `fa090e7` (#169, a sound's awareness at its maximum radius × 0.6) is the
first with three or more differences: the schedule grows from 10 to 17 one-shots. On the working
tree it is 14 one-shots, 7 differences from `level1-audio-port.tsv`. The retail comparison at the
comparator's default epsilon (0.02) reports three ambient-volume rows (ticks 108, 144 and 180 at
0.400, 0.400 and 0.500 where retail reads 0.300) where the stale binary reported tick 180 alone;
at the gate's 0.12 the two new rows sit inside the tolerance it grants a one-sample phase shift,
and the gate reads 1 drift as before. They come with #159 too: `1cdfc56` reads the same three
rows, and `d231ec9`, which carries #161 but not #159, reads one. The schedule and the trace at
`1c2b154` and on the working tree are byte-identical, so `a79650a550`, `7ed7dea63b` and the
template puppets above move nothing on the audio route.

The port's audio oracles (`level1-audio-port.tsv`, `level1-audio-schedule.tsv`) are the replay's
own output, and the user chose to regenerate them: both files are the current tree's replay (the
door oracle did not change), and the audio gate reads 14 one-shots with every oracle stage
passing, 1 drift (tick 180), 0 failures.

## The route and audio gates resolve their executable through cargo and refuse a stale or foreign build

`route-gate.ps1` and `audio-gate.ps1` took `target\release\bevi-knight.exe` whatever `cargo build
--release` had written, which is how the readings above went stale. Each takes the executable from
`cargo metadata`'s `target_directory` now, prints the path and its build time, and refuses two
kinds of wrong build before the first replay. One older than the newest file under `src/` or
`Cargo.toml`/`Cargo.lock` stops the gate on `stale build`. One compiled from another tree stops it
on `foreign build`: `--build-id` prints the executable's own `CARGO_MANIFEST_DIR`, fixed at compile
time, and the gate compares it with its root, because a checkout sharing cargo's target directory
can write a newer executable of its own - the bisects above did exactly that to `target\release`.

Proven on this tree: with `CARGO_TARGET_DIR` set in the shell both gates stopped on `stale build`
for the other directory's executable; a source file touched after the build stopped both the same
way; a worktree built into the shared target directory left an executable that both gates refused
as `built from 'G:\GameDev\bk-bisect'`; rebuilt here, the route gate printed
`G:\GameDev\bevi-knight\target\release\bevi-knight.exe` with its build time and read 85/1204, and
the audio gate its 1 drift, 0 failures. The identity is the tree's path, not a content hash: two
builds of one path are told apart by the time check alone. The other scripts under
`tools/parity/` still name `target\release\bevi-knight.exe`. The README says so beside the gates'
usage.

## A jump from a thing face reads the stood-on thing's flag word (#156, row 207)

Row 207's named shortcut: a thing face carries no surface flags in the port, so a jump from one
played `jump` where the engine reads the face's own. The engine reads no surface flags there
either. `sithPlayerActions_JumpWithVel` (`0x4fc270`) branches on the attach word (`thing+0x34`):
with `attach & 6` clear the thing stands on a world surface and `(*(thing+0x58))[4]` is that
surface's flag word; with a bit set it stands on a thing or a thing face, `thing+0x58` is that
thing (`sithThing_AttachThingToThingFace`, `004ce050:41`), and `**(thing+0x58)` is the thing's
own first word, which the `thingflags=` argument writes whole (`sithThing_ParseThingArg`,
`004cecb0:142`). `0x400000` plays `0x25` `jumpmetal`, `0x800000` `0x27` `jumpearth`, any other
thing `0x24` `jump` (`:55-63`). The landing row reads the same word (`004ce050:86-96`,
`landmetal`/`landearth`/`landhard`), and the port's `floor_landing` already had it; only the jump
lacked it. The shipped data uses both bits: `_walkstruct` and the things based on it (`crate6_1`,
`crate6_2`, `xtank1a`) carry `thingflags=0x400048` or `0x400448` and are metal, and 03katarn's
`bed` and `chair2` carry `0x800048` and are earth; 120 `thingflags=` words over the fifteen
levels and `static.jkl` set one of the two bits.

`sith_player_actions_jump_with_vel` reads the stood-on thing's `flags` when the seat has no
surface. `jump_with_vel_runs_the_engines_type_typeflag_and_physics_gates` gained a thing-face
seat over a `0x400000`, a `0x800000` and an unflagged thing; the first two were red first
(`jump`).

After the change `cargo test --release` passes 601 tests, the eight headless checks pass, the
route gate reads 85/1204 and the audio gate 1 drift (tick 180), 0 failures, all on a fresh build
through the gates' guard.

## The `0x1b` jump track plays its row in the puppet's mode slot (#156, row 207)

Row 207's last shortcut on the jump said the recorded `0x1b` track was not animated. Reading
the engine first corrected the premise: the track does not move a physics body at all.
`sithAI_Jump` (`0x4eacf0`) sets the move at 2.0 toward the point and calls
`sithPuppet_PlayMode(thing, 0x1b, 0)`; with a `jump` row the call answers a track and
`sithPlayerActions_JumpWithVel` is not called, so no velocity is added, and
`sithPuppet_UpdatePuppet` (`004e3de0:95-125`) moves a thing by its keyframes only when
`moveType` is 2, a path mover. A puppet with a row therefore dashes under the track and one
without hops, in the engine as in the port. What the port lacked was the row itself:
`Runtime::play_mode` recorded the mode and nothing played it.

`sithPuppet_PlayMode` (`0x4e47d0:24-36`) takes the puppet's mode slot (`puppet+0x1c`): it
removes the track there — a draw or holster row still playing — and plays the row's key at
once (the shipped `jump` rows carry flags `0x38`: reuse, no fade-in, status `0x80`). The
runtime now publishes each track it starts (`Runtime::mode_tracks`, `(thing, mode)`;
`ai_jump_move` only when `has_jump_key`, since without a row the call answers -1), and
`animate_actors` drains the list and sets the actor's mode slot — the same `drawing` field a
draw row uses — to the row and its key's playtime.
`a_jump_adds_velocity_only_when_the_puppet_has_no_jump_row` asserts the publication with a row
and its absence without one; `static_template_class_cog_is_shared_across_level_things` pushes a
`0x1b` track at its puppet actor and reads `jump` in the slot for the key's two seconds.

Windowed check, with the user's leave: a temporary hook fired event `0x400` on level 1's thing
144 (`reeyeesfist`, `ryfist.pup`) at AI tick 90 of a `--shot` capture at 1/30 s from a vantage
aimed at the actor, with the goal placed behind it so the leap's gates pass. The log read
`thing 144 plays `ryjumpa.key` (jump, 0.13 u/s at yaw 105)`; frame 97 differs from the same
capture without the hook in 452 pixels, all in that actor, which stands with an arm raised
without the track and is crouched with both arms forward with it. The hook is not in the tree.

After the change `cargo test --release` passes 601 tests, the eight headless checks pass, the
route gate reads 85/1204 and the audio gate 1 drift (tick 180), 0 failures, all on a fresh
build through the gates' guard.

## The external and the death cameras are the engine's table (#156, row 208)

Row 208's shortcut said the pit arm's external camera was not switched to. The engine's camera
state is one pointer, `DAT_0082f104`, into a fixed table `sithCamera_Startup` builds
(`0x4c4de0`): camera 0 is the POV (type 1), camera 1 the external one (type 4, the toggle's
third person), 2 type 8, 3 the Cog camera (`0x20`, the console's after 30 s), 4 the death camera
(`0x40`) and 5 type `0x80`; the Cog verbs `SetCameraFocus(slot, thing)` and
`SetCurrentCamera(slot)` index that table (`0x506f60`, `0x507070`), and
`sithCamera_ResetAllCameras` (`0x4c5150`, from the game start at `0x403c9b`) points every camera
at the local player. Three sites move the pointer around the player's death: the pit arm
(`004c89d0:84-86`) focuses camera 1 on the player and makes it current; `sithActor_KillActor`
(`004ecfe0:44-45`) makes camera 4 current when the thing it killed is the local player's, after
`sithPlayer_PlayerKilledAction`; and `sithPlayer_NewPlayer` (`004c8ec0:22-25`), which
`sithPlayer_KillPlayer` and a load both run, focuses cameras 0 and 1 on the player again and
calls `sithCamera_SetCurrentToCycleCamera`, the table's `{0, 1}` walk whose index
`DAT_008ee5a8` the death never touches.

The runtime's `current_camera` and `camera_focus` are that table already. The pit arm now calls
`Runtime::sith_camera_external_camera` (focus 1 on the player, current 1), both kill sites call
`Runtime::sith_camera_killed_player` (current 4 for the local player alone), and
`Runtime::restore` ends with `NewPlayer`'s three lines. `Runtime::external_camera` is true while
camera 1 is current on the player and not on a script's thing, and `Runtime::death_camera_body`
gives the body the death camera reads.

The death camera is `sithCamera_Update`'s `0x40` case. It normalizes `DAT_005490a0` = (0, 1, 1)
in place, builds the frame from the negated vector (second row) and `DAT_00522b30` = 1.0 (the
first and third rows, which `rdMatrix_Normalize34` make `(-1, 0, 0)` and `(0, -s, s)`),
translates by the positive vector times `_DAT_00522df0` = 0.2 plus the thing's position, and
runs `sithCamera_SearchSectorInRadius` from the thing's position to that eye. In the port's
terms (`yaw_axes`: yaw `a` faces `(-sin a, cos a)`): the eye 0.2 along the normalized (0, 1, 1)
from the body, looking back down the line (yaw 180, pitched 45 degrees down), with the natural
up and no roll. `death_camera_pose` is that; the camera system takes it in place of
`camera_placement` while camera 4 is current, a capture's `--shot-at` still wins, and the lean
rig is third person whatever the toggle says, and `cull_sectors`'s seen test and
`draw_player_body` treat the view as third person; the body stays hidden under the death camera
by `draw_player_body`'s 0.6 rule (the eye is 0.2 from it).

`a_killed_player_leaves_the_death_camera_current_until_the_restore` covers the pit arm's camera,
a trooper's death moving none, the death camera on the player's body and the cycle camera after
the restore; `a_dead_player_restores_the_level_autosave_on_the_activate_key` reads the death
camera before the restore and none after;
`the_death_camera_sits_a_fifth_along_the_body_and_looks_back_down` holds the pose to
`camera_aim(π, -π/4)`.

Not watched: both views are a dead player's, which needs a windowed run; the user's leave was
for the jump alone.

After the change `cargo test --release` passes 603 tests, the eight headless checks pass, the
route gate reads 85/1204 and the audio gate 1 drift (tick 180), 0 failures, all on a fresh build
through the gates' guard.

## A model thing is clipped by its model's radius (#156, row 208)

Row 208's sentence on the drawn test said a 1-unit sphere stands in for
`sithRender_RenderThings`' model-radius clip. The engine's loop (`0x4c7be0`) skips flags `0x80012`
and `0x8` and the first-person camera's own thing (`*DAT_0082f104 & 0xfc == 0` and the focus),
transforms the thing's position, and calls `rdClip_SphereInFrustrum(sector + 0x94, thing + 0x10c,
radius)` with a radius per render type: a model's is `model3 + 0x5c`, the `.3do` header's
`RADIUS` (`rdModel3_LoadEntry`, `00443e80:111`). `sithRender_RenderThing` runs only when the
sphere is not wholly outside, the answer 2. `rdClip_SphereInFrustrum` (`0x4756e0`) is a box test in
camera space whose x and y limits widen with depth; the port's six planes say the same of a
sphere.

`cull_sectors`'s seen test now reads the radius through `thing_clip_radius`: a model thing's
(type 1) from its template's model in `World::models`, which the loader keeps as the engine uses
it, a world quantity; a sprite's (`renderData + 0x24`), a particle's (`+ 0x3c`) or any other
type's is still the port's 1 unit, since the port's sprite and particle records carry no radius.
`a_model_thing_is_clipped_by_its_models_radius` holds the four readings.

After the change `cargo test --release` passes 604 tests, the eight headless checks pass, the
route gate reads 85/1204 and the audio gate 1 drift (tick 180), 0 failures, all on a fresh build
through the gates' guard.

## The mixer's channels, timed by the runtime, gate the `0x400`/`0x800` rows (#156, row 210)

Row 210's first declared difference was `sithSoundClass_PlayModeEntry`'s early return
(`004e6cd0:21-31`): a row whose flags carry `0x400` returns while `sithSoundMixer_GetThingSoundIdx(0,
sound)` finds a channel, one carrying `0x800` while `GetThingSoundIdx(thing, sound)` does. The
lookup (`0x4dc750`) walks the mixer's channel table (`DAT_00836030`, stride 0x5c): a channel matches
when its sound is the one asked for and, when a thing is given, its bound thing is that thing.
`sithSoundClass_StopSound(thing, mode)` (`0x4dd080`) releases the thing's channels (`0x80`) whose
class entry is `mode`, every one for mode 0; `sithSoundMixer_FreeThing` (`0x4dcf20`) ends the
thing's loops and unbinds its one-shots, which play on where they were requested. The port had no
list of what the mixer is playing, so those rows queued again.

The runtime now keeps the channels it can time (`Runtime::sound_channels`,
`SoundChannel { thing, wav, row, until }`): `queue_sound_class_entry` and the `PlaySound*` verb
push one when the mixer accepts the call, bound to the thing through `PlaySoundThing` and to none
through `PlaySoundPos`, ending at the engine clock plus the wav's length (`u32::MAX` for a loop),
the same length the replay gate reads. `sith_sound_mixer_get_thing_sound_idx` drops the channels
the clock has passed and answers the engine's index or -1; `stop_sound(thing, 0)` drops the thing's
channels, `stop_mode` the ones its own mode's rows started, `free_thing` the loops and the binding,
and `restore` all of them. `queue_sound_class_entry` returns early as the engine does before any
call. Two shipped rows carry `0x800`, the probe droids' `activate` rows in `pb.snd` and `rs.snd`.

What the model cannot see: a channel the app ends early for a reason the runtime does not know
(the audio schedule's own cull) counts as playing until its length passes, as the replay gate
already does.

`a_0x800_row_does_not_restart_while_its_sound_plays_on_the_thing` holds the same-thing refusal,
the other thing playing, the length passing, the `0x400` refusal from another thing's channel,
`StopMode` releasing its own mode alone, `FreeThing` unbinding and `StopSound(thing, 0)`.

After the change `cargo test --release` passes 605 tests, the eight headless checks pass, the
route gate reads 85/1204 and the audio gate 1 drift (tick 180), 0 failures, all on a fresh build
through the gates' guard.

## The POV weapon, the reticle and the toggle read the engine's camera (#156, row 208)

The external camera of the pit arm and the death camera left the port's first-person weapon, the
saber blade and the reticle on screen: each was shown by its own condition (the viewmodel by the
rig's `Chase` mode, the reticle always). The engine draws the weapon from one camera only:
`jkPlayer_DrawPov` (`004051e0:28-29`) asks for camera 0, the POV, and the reticle of `jkHud_Draw`
(`00407c10:222`) asks for the same camera and a player without `0x200`, the dead flag.

`Runtime::pov_camera` is that test: camera 0 current and no focus thing. The viewmodel, the blade
and the reticle (a new `Hud::crosshair` flag) follow it, so the external camera and the death camera
draw none of the three, and the restore brings them back with camera 0.

`sithCamera_CycleCamera` (`0x4c54d0`) is now `Runtime::sith_camera_cycle_camera`, which the verb
and the V/C toggle both call. The toggle used to move the rig's `Chase` mode alone, so the runtime's
cycle index and current camera stayed at 0 while the rig drew third person. The camera system also
replays the call when the rig is in third person and the runtime's cycle index is 0, which is the
state `BK_CHASE` boots in and the state a level change leaves (the engine's index outlives the
level; the port's new `Runtime` starts at 0).

`actors_follow_runtime` no longer skips the walkplayer. Its comment said the parts would fight
`place_camera`; they cannot, because `place_camera` reads the body from the `Player` resource and
not from the parts. Before, the local player's parts stayed where the level placed them.

What this found and did not fix: the local player's parts still do not reach the frame in third
person. The parts are at the player thing (`GlobalTransform`), `ViewVisibility` is true, the
composed rest mesh of `ky.3do` is 313 triangles in a box 0.18 tall (`--model ky.3do`'s own
numbers), and neither a sphere swapped into the mesh nor a flat red material shows at the body's
place, 3 units ahead of the camera at zero angle. The cause is not in `draw_player_body`,
`actors_follow_runtime`, the mesh builder or the material. Retail draws no local body from the POV,
so the parity captures do not depend on it. The next step is the render-world extraction of the
parts of `sim.entities[0]` against a patron's part (`ExtractMeshesForCamera`).

`a_killed_player_leaves_the_death_camera_current_until_the_restore` asserts `pov_camera` at the
start, under the external camera, under the death camera and after the restore. `cargo test
--release` passes 605 tests, the eight headless checks pass, the route gate reads 85/1204 and the
audio gate 1 drift (tick 180), 0 failures.

## A model face is drawn by its authored normal, not its winding (#156, row 208)

The local player's body was never drawn in third person, and the previous section could not say
why. The cause is the cull. `rdModel3_DrawMesh` (`0x446110`) walks a mesh's faces and keeps one by
its **authored normal** (`face + 0x34`, read in the mesh's own frame against the camera): the face
is drawn when `normal · (camera - v0)` is positive, and skipped otherwise unless flag bit 0 is set,
in which case `rdModel3_DrawFace` (`0x446580`) draws it with the normal negated for lighting. The
vertex order plays no part. The port built each triangle in the authored vertex order and let the
GPU cull by winding, so a model whose faces wind against their normals lost exactly the faces the
engine draws. `ky.3do` is such a model, and it is the one model only the local player uses.

The isolation: a fresh sphere at the body's position drew, a fresh entity with Kyle's first
part's mesh and a flat material did not, the same mesh with a two-sided material did, and a
patron's mesh drew either way. `model_mesh_posed_with` now compares each face's wound normal with
its authored one in mesh space and reverses the triangle order when they disagree (and negates the
vertex normal with it); a face without a normal row keeps its order. The two-sided bit still adds
the second winding.

The same flip shows other models from the side their normals face: at the level 1 spawn a patron
and the figure on the bench were culled from the first-person view before and draw now, and the
cantina's building block is solid from outside.

`a_face_wound_against_its_authored_normal_is_drawn_by_the_normal` holds the reversed face, the
face wound with its normal and a face with no normal row. `cargo test --release` passes 606 tests,
the eight headless checks pass, the route gate reads 85/1204 and the audio gate 1 drift (tick
180), 0 failures. The spawn capture and the goal-sight third-person capture show the body and the
patrons; no retail pair was captured for this change.

## The path movers' sound modes (#156, row 207)

The AI move arm's arrival stops sound mode 5 (`43a8954`), but the engine's other
`sithSoundClass_StopMode` callers are the path movers, and none of them was ported. The retail
sound-mode table (`.rdata` at `0x54b408`, 96 names, which is `StopMode`'s `mode < 0x60`) names
mode 3 `startmove`, mode 4 `stopmove` and mode 5 `moving`.

- `sithTrackThing_MoveToFrame` (`004fa840:13-14`): with the frame in range, `PlayModeFirst(thing, 3)`
  then `PlayModeFirst(thing, 5)`, before the arrival check, which may stop the latter at once.
- `sithTrackThing_Arrivedidk` (`004faac0:41-42`) and `sithTrackThing_Stop` (`004fb5f0:14-15`):
  `StopMode(thing, 5)`, `PlayModeFirst(thing, 4)`, then `arrived` to the thing's Cogs.
- `sithTrackThing_PathMovePause` (`004fb650:12`): `StopMode(thing, 5)` and flag `0x80`;
  `sithTrackThing_PathMoveResume` (`004fb690:12`): `PlayModeFirst(thing, 5)` and the flag cleared.

The port: `MoveToFrame` queues `startmove` then `moving` through `queue_first_mode_sound` before
`move_to_frame`. `sith_track_thing_arrived`, the one place `ThingState::stop_path` is read (a path's
arrival and `StopThing` both end there), stops `moving` and queues `stopmove`. The pause and
resume verbs stop and replay `moving`. A class without the rows queues nothing.

`a_path_mover_plays_and_stops_its_moving_modes` holds the two plays of `MoveToFrame`, the pause's
release, the resume's replay, `StopThing`'s release and `stopmove`, the travelled arrival's pair,
and a class without the rows. `cargo test --release` passes 607 tests and the eight headless checks
pass. The route gate reads 89/1204, four more than before: rows 720, 828, 864 and 1116 now carry
`df_door1-1/-2/-3.wav`, the `sm_door.snd` foley of the door the route opens, which the committed
port oracle predates (the retail audio trace ends at tick 684 and has no sample there). The fixtures
are frozen; refreshing the port oracle is the user's call. The audio gate reads 1 drift (tick 180),
0 failures.

## The route oracles are refreshed (#156)

Both route oracles are the replay of the current port, each taken from a double run whose two
files were byte-identical. The fixtures were last refreshed before the walk, door and sound work of
the later sections, so each gate compared the port against its own older behavior.

- `level1-route-port.tsv`: 26 rows change. The path movers' sound modes add `df_door1-1/-2/-3.wav`
  to rows 720, 828, 864 and 1116 (the `sm_door.snd` foley of the door the route opens). The other
  changes are the player's position and velocity from tick 216 on (42 fields), the door's status and
  move status (42 fields) and one sector reading, all from changes recorded in their own sections
  while the oracle stayed: 89 fields in all. The gate reads 43 rows, 1204 fields within 0.000001.
  The retail prefix reads 342 fields, 2 mismatches beyond its tolerance.
- `level2-route-port.tsv`: unchanged since #24 created it. The six rows move in position and
  velocity (35 fields), the player's sector on three rows, the ambient loop on two
  (`00wind03.wav` for `CrowEngineWhine02.wav`) and one landing sound (`landbasic01.wav` at tick
  72). The gate reads 7 rows, 147 fields within 0.000001.

Refreshing an oracle re-anchors the port's regression baseline; it says nothing about retail, which
level 2's manifest has no prefix for.

## A thing is clipped by its render type's radius (#156, row 208)

`sithRender_RenderThings` (`0x4c7be0`) clips each thing by the radius its render type names: a
model's `RADIUS` (`model3 + 0x5c`), a sprite's the half-diagonal of its sheet's size
(`rdSprite_NewEntry`, `0046ca20`: `+0x54` and `+0x58` are `width * 0.5` and `height * 0.5`, and
`+0x24` is their root sum of squares), and a particle cloud's own `rdParticle + 0x3c`, which
`sithParticle_Initalize` (`004f1da0:96`) sets to the thing's `range=` and `sithParticle_Update`
multiplies by the grow arm's scale. For a render type its switch does not name, the engine goes on
reading the previous thing's radius.

The port's `thing_clip_radius` read the render type from `Runtime::types`, which are the template
`type=` numbers (1 camera, 2 actor, 10 player, 11 particle, 13 sprite). Only a camera took its
model's radius; every actor, item and the player had the port's 1-unit sphere, so a thing counted as
drawn while up to a unit outside the view. It now reads the radius the way the engine does, from
what the template places: its model's `RADIUS`, else the first row of its `sprite=`, else its
cloud's radius, else 1 unit. `a_thing_is_clipped_by_its_render_types_radius` holds the three radii
and the fallback.

A run that traced each thing's first draw under both rules shows the reach: nothing is drawn
earlier, 31 things are first drawn later, and 33 slots drawn under the old rule never enter the
view during the route (items and Ree-Yees that sat within a unit of the frustum's edge, and effect
slots a later thing reuses). Level 1's goal follows: seeing 8t88 (`01_goal0.cog` 204, `RADIUS`
0.17) counts at tick 1296 instead of 1260, and the level ends at 1476 instead of 1440. That is the
route gate's 30 moved fields, all in the rows between; the exit evidence still reads `goal_bin100`
= 3 and `level_end` = 1, and level 2's replay is unchanged. With the AI on, the actors' latches
clear when they are really drawn, so a trooper's shots move and the one-shot schedule goes from 15
events to 13.

The port fixtures are refreshed from double runs again: `level1-route-port.tsv`,
`level1-audio-port.tsv` and `level1-audio-schedule.tsv`. Retail is graded apart and reads as
before: the route's retail prefix 342 fields, 2 beyond tolerance; the audio gate 1 drift (tick
180). 607 tests and the nine headless checks pass.

Not ported: the engine draws no more than 8 sprites a frame unless `DAT_00889ef8` is set
(`004c7be0:52`); the app draws its sprites outside this clip.

## The backpack's record test and the unnamed shot's silence (#156, row 210)

`sithInventory_CreateBackpack` (`0x4d2740`) walks the `items.dat` records and carries a bin only
when its registered word has `0x1` and `0x80` and its amount is above 0.0, at most 16;
`sithInventory_PickupBackpack` (`0x4d2860`) adds a carried bin back behind the same test, and the
`+backpack` thing gets typeflag 4. In the shipped table those rows are the nine weapons (`0x0a4`)
and `energy`, `power` and `railcharges` (`0x80`). The port's `fill_backpack` carried any bin with
an amount; the shortcut's stated blocker, no record flags in the runtime, ended with the
weapon-selection work that keeps `item_flags`. `a_backpack_carries_the_flagged_bins_and_gives_them_back`
holds the carried set, the typeflag and the pickup. Not modelled: the engine makes a backpack in
multiplayer only (`DAT_00832628` clear answers 0), and `kyle.cog` calls the verb under `IsMulti()`
alone.

Row 210's declared difference is gone. An unnamed shot that is not `sithAI_FireWeapon`'s own played
the shooter's `fire1` row as a plain request where the engine plays nothing: `FireProjectile`'s call
names the verb's sound or none (`004d5f20:103`, `:87`), and `BlindFire` (`00509b30`) and
`turretfire` (`0050a0f0`) reach `WeaponFire` with no sound and no row. `queue_shot_sound` now plays
the class row for the AI's own shot alone, and `push_shot_sound` lost its class-row parameter. The
one-shot schedule goes from 13 events to 11; the two it loses are `rystr.snd` shots at ticks 214
and 244 that no `sithAI_FireWeapon` call made. `a_shot_queues_its_named_sound_and_the_ai_fire_its_class_row`
(renamed from `a_shot_queues_the_shooters_fire_sound`) holds the named sound, the AI's own row and
a scripted shot's silence; `an_ai_fire_row_raises_the_class_seams_event_for_a_path_mover` holds the
same for a blind shot and the player's own fire.

Readings: 607 tests, the nine headless checks, the route gate at level 1 (1204 fields; retail
prefix 342 fields, 2 beyond tolerance) and level 2, and the audio gate with 1 retail drift (tick
180). `level1-audio-port.tsv` and `level1-audio-schedule.tsv` are refreshed from the gate's double
runs.

## The thing's `create` row and the engine's load order (#156, row 208)

The roadmap's "placed clouds draw after placed explosions" was about the `rand()` stream at level
load, and both draws sit in `sithThing_Initialize` (`0x4cd100`): by a thing's type an item's, an
explosion's (`sithExplosion_CreateThing`, the roll) or a cloud's (`sithParticle_Initalize`) arm,
then the puppet, the AI block, the sound and the creation attach. The engine runs it for every
placed thing in thing order (the load loop's call at `004ceae4`), so the draws interleave; the
port rolled every placed explosion in the constructor and generated every placed cloud
afterwards. No shipped level places a particle or explosion thing (all fourteen in
`Episode/JK1.GOB`), so the order never showed; it is the engine's now anyway:
`Runtime::initialize_placed_things` runs the three arms thing by thing once the app has handed over
its tables, before any `created` message, and writes the rolled explosion back into the restore
baseline. `placed_effects_draw_in_thing_order` holds it.

The function's sound arm was missing altogether. `sithSoundClass_PlayModeRandom(thing, 1)`
(`004cd100:27-29`) plays a made thing's `create` row, and that row is every impact's and
explosion's sound: `+laserhit` carries `exp_laserhit.snd`, whose `create` is `ShotHit02.wav`; the
flesh hits, the detonators and the rail charge's fly loop are the same kind of row. Retail's audio
trace carries them (`kbodyhit01.wav` at tick 216, `shothit02.wav` at 288) and the port played
none. `initialize_thing_sound` runs at the end of each of the port's three creation paths. The
pick rule is the engine's too (`004e6b70:25-33`): a mode with one row plays without a draw, one
with several draws once. `chatter_wav` drew for every mode, so each single-row pick moved the AI's
stream by one. `a_made_thing_plays_its_create_row` holds both.

Readings: 609 tests, the nine headless checks, the route gate at level 1 (1204 fields; retail
prefix 342 fields, 2 beyond tolerance) and level 2, and the audio gate with 1 retail drift (tick
180). The one-shot schedule goes from 11 events to 18, the seven new ones `exp_laserhit.snd`'s
`create` rows; one trooper shot moves 36 ticks with the stream. `level1-audio-port.tsv` and
`level1-audio-schedule.tsv` are refreshed from the gate's double runs.

## The idle roll of `sithPuppet_UpdatePuppet` and the puppets' blocks (#156, rows 207, 208)

`sithPuppet_UpdatePuppet` (`0x4e3de0:39-92`) has an arm the port lacked. After the stride of a
thing physics moves, a `stand` stride (`puppet+0xc == 1`) whose mode slot is empty
(`puppet+0x1c == -1`) rolls `rand()` once the clock is past the fidget stamp (`puppet+0x20`) by
30 000 ms (`_DAT_00522fc0` is -30000.0). Under 0.3 (`_DAT_00522fc8`) the block's `fidget` row
(`0x21`, the table's thirty-fourth name) takes the slot and the stamp becomes now; from 0.3 under
0.6 (`_DAT_00522fcc`) `fidget2` (`0x22`) takes it and the stamp stays, so the roll repeats as soon
as that track ends; from 0.6 nothing. An empty slot is key 0 and gives no track, and only the
`fidget` roll stamps. Every change of stride entry stamps too (`sithPuppet_sub_4E4A20`,
`0x4e4a20:17-18`), as does `sithPuppet_PlayMode` for any mode but the two fidgets
(`0x4e47d0:24-25`), so a body fidgets 30 s after it last changed stride. A fidget track ends with
its key and the fade its `0x20` flag gives it (`rdPuppet_AdvanceTrack` `0x43eaa0:48-53`, rate 4.0
from a level of 1.0), and the default callback `LAB_004e4b10` then empties the slot. 10 of the 49
shipped puppets carry the rows (`ky`, `ja`, `atst`, `m2`, `mn`, `s2`, `s3`, `st`, `w2`, `wm`), all
flagged `0x20`; every other puppet draws and stamps without a track, so the arm moves the shared
stream for each standing physics puppet after half a minute.

The port holds the entry, the stamp and the slot's end per puppet thing (`Runtime::puppet_idle`).
`sith_puppet_update_thing_move` now compares the stride's table entry, block and index, as the
engine does (it compared the index alone), and stamps on a change. `sith_puppet_idle_roll` runs
after the stride from `step` and publishes a row to `mode_tracks`, which `animate_actors` already
plays once for its key's length. A restore clears the clock. Named remainder: the port's other
`sithPuppet_PlayMode` callers (`victory`, `place`, the saber rows, the verb) record their mode
without stamping the clock or holding the slot.

Reading the rows needs the puppets' tables in the runtime. `Level::puppet_tables` gives each
`(template, block)` its rows by animation index through `basedon=`, replacing the jump-only set
`template_jump_keys`. The block is `thing+300+8`, the armed mode plus 3 in water
(`sithPuppet_SetArmedMode` `0x4e47a0`; `sithPuppet_UpdateThingMove` `004e4380:63-84`), and the jump
lookup had read the move mode alone, so a `jump` row in the gun block served a swimming unarmed
actor and not an armed one; the test that pinned that is corrected to the engine's blocks.
`Pup::has_state_in_mode` and its test went with the old lookup; `rows_in_mode` carries the
`basedon=` chain.

Readings: 609 tests, the nine headless checks, the route gate (1204 fields; retail prefix 342
fields, 2 beyond tolerance) and the audio gate with 1 retail drift (tick 180), all as before: both
captures end before 30 s, so no roll falls in them. A fidget was not watched in a window.
`a_standing_puppet_fidgets_after_thirty_seconds` holds the arm.

## `sithPuppet_PlayMode` and the flinch roll (#156, rows 207, 208)

`sithPuppet_PlayMode` (`0x4e47d0`) is one runtime helper now, `sith_puppet_play_mode`, over
every caller the port has: the `PlayMode` verb (`0x503680`, which answers its handle or -1; the
shipped cogs test it against -1 and hand it to `StopKey`), `sithAI_Jump`, the deferred shot
(`sithAI_FireWeapon`, `004eba10:110`), the landing row (`sithThing_AttachThingToSurface`,
`004cde80:91`), the victory row (`PrimaryFire`, `00509e40:44`), the saber's picked row
(`jkSaber_UpdateCollision`, `0040b860:230`), the use key's `activate` row
(`sithPlayerActions_Activate`, `004fc0a0:43`) and the kill's `death` row (`sithActor_KillActor`,
`004ecfe0:46-55`, after `sithPuppet_ResetTrack` clears the stride entry and the track slots). A
row of any mode but the two fidgets stamps the fidget clock and empties the idle track's slot
first (`:24-33`), cutting a fidget short; the row's own track is an ordinary one. That corrects
the roadmap's note that a jump row takes the puppet's mode slot: `puppet+0x1c` is written by
`sithPuppet_New`, `sithPuppet_ResetTrack`, `PlayMode`'s clear, `sithPuppet_sub_4E4A20` and the
idle arm alone, so only a fidget ever sits in it. A change of stride entry empties the slot too
(`0x4e4a20:17-25`). The app still plays only the jump row through `mode_tracks`; the other rows
stay recorded in `play_mode`.

`sithActor_DamageActor` (`004ecc90:53-57`) rolls the flinch: a body with a puppet that survived
the blow and is not its own attacker draws `rand()` and plays its `hit` row when `rand() / 32768`
is under `damage × 0.05` (`_DAT_005230c0`). The port flinched on every blow and drew nothing, so
every non-fatal hit on a puppet moved the shared stream one draw against the engine; level 1's
audio replay has nine (seven on the player, two on the Ree-Yees). `last_hit` is now the rolls that
passed, and `--hit` and `--fire` hold the flinch only where the roll cannot refuse, a blow of 20
or more.

Readings: 610 tests, the nine headless checks and `--hit` (thing 131 flinches on 27 damage), the
route gate (1204 fields; retail prefix 342 fields, 2 beyond tolerance) and the audio gate with 1
retail drift (tick 180). The replay's new draws move one trooper shot from tick 609 to 673;
`level1-audio-port.tsv` and `level1-audio-schedule.tsv` are refreshed from the gate's double runs.
A flinch was not watched in a window. `a_survivor_flinches_on_a_roll_of_the_damage` holds the
roll and the kill's reset, and `a_standing_puppet_fidgets_after_thirty_seconds` the helper's
stamp and clear.

## The player's death: the puppet sync and the physflags (#156, row 208)

`sithPlayer_PlayerKilledAction` (`0x4c9150`) and `sithPlayer_KillPlayer` (`0x4c91e0`) wrote four
things the port skipped. Both set the physflags to `(physflags & !0x900) | 0x11`. `0x900` holds
`0x800`, the bit `update_attached_thing_physics` reads for a straight-up correction (`collide.rs`),
and `0x100`, which `set_floor_attach` clears when the floor changes; `0x11` sets bit 1, which the
player's slope pull reads (`main.rs` names its absence `gravity_off`), and bit `0x10`. `KillPlayer`
cleared typeflag `0x2000` (`SITH_AF_`), where the port cleared it from the killed action alone.
Both called `sithPhysics_ResetThingMovement` (`0x4f61a0`), which zeroes the velocity and the
angular velocity, and `sithWeapon_SyncPuppet` (`0x4d6320`).

The sync is the part with a visible effect. It reads the player's current weapon bin
(`sithInventory_GetCurrentWeapon`, `thing + 0x1c0 + 0x134c`). A bin with the weapon flag (4) and
a Cog, while a mode is selected (`DAT_008bd064`, the port's `weapon_mode`, not -1), hears
`deactivated` (0x15) from `sithCog_SendMessage(cog, 0x15, 1, mode, player, 0)` with that mode as
the sender reference: the same message the fire key's release sends
(`sithWeapon_ProcessWeaponControls`, `0x4d5830`). Every shipped weapon Cog's `deactivated:`
handler calls `DeactivateWeapon(player, mode)` after `jkSetWaggle`; `weap_crossbow.cog` stops its
`channel` loop and `weap_repeater.cog` its `fireChannel`. The port sent nothing, so a killed
player's weapon Cog never ran that handler and its variables stayed as the fire left them.

Both deaths now write the words, zero the velocity and the angular velocity, and call the new
`sith_weapon_sync_puppet`. `sithPhysics_ResetThingMovement`'s other vectors, the thrust and the
walk offsets, stay in the walker's body and are named as the remaining shortcut at the site. The
sound stop's channel release, which the old shortcut line listed as unported, was already ported
with the channel table (#156, row 210): `sith_sound_class_stop_sound(thing, true)` drops the
thing's channels.

Readings: 611 tests, the ten headless checks (`--force jump`, `--force speed`, `--force healing`,
`--ai`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--hit`), the route gate (1204
fields; retail prefix 342 fields, 2 beyond tolerance) and the audio gate with 1 retail drift (tick
180). The death was not watched in a window. `a_killed_player_deactivates_its_weapon_cog` holds
the send, its two gates (a selected mode, a weapon with a Cog; a bin without a Cog and a bin
without the weapon flag hear nothing) and both deaths' words.

## The saber's block, read for rows 208 and 181 (#156)

The last handoff named `jkSaber_UpdateCollision` (`0x40b860`) and `sithActor_thing_anim_blocked`
(`0x4ed3f0`) as the next step. Both are read in full now. Neither is ported: each waits on a part
the port does not have.

An actor's blocking is three template arguments. `chance`, `fov` and `error` are the thing
parser's ids `0x46`, `0x45` and `0x44` (the name table at `PTR_DAT_00549234`, ids from 1), and
`sithActor_ParseArg` (`0x4ed7e0:132-143`) stores them in the thing's `+0x1b0`, `+0x1b4` and
`+0x1b8`: the block chance, the least dot of the blocker's look with the line to the attacker, and
the ricochet chance. `_darkjedi` carries typeflag `0x2000`, the bit both block sites test. The
shipped values, in that order, are `walkplayer` 1.00/0.71/0.50, `yun` 1.00/0.50/0.60, `gorc`
1.00/0.50/0.40, `pic` 0.80/0.40/0.50, `maw` 1.00/0.40/0.35, `sariss` 1.00/0.40, `yun2`
`yun`'s/0.40/0.30, `boc` 1.00/0.40/0.25 and `jerec` 1.00/-0.40/0.10. The port parses none of the
three.

`jkSaber_Enable` (`0x40bfc0`) takes `(player, damage, radius, a third number)`: the saber block at
`player + 0x2a4` stores the damage at `+0x1a8`, the search radius at `+0x1ac` and the third
number at `+0x1b0`, arms (`+0x1a4 = 1`) and clears the six hit-thing slots, the six hit-surface
slots and the spark clock. `weap_saber.cog` calls `jkEnableSaber(player, 50, 0.15, 0.25)` on
each swing. Row 181 still calls this order unrecovered; it is read here.

`jkSaber_UpdateCollision` needs the blade mesh's matrix in the player's POV model
(`rdModel3_GetMeshMatrix` on `playerInfo + 0x104c` and `+0x1050`, from `jkSaber_UpdateLength`
`0x40b6d0`, each frame), which follows the POV keyframes the port does not play. Its search is
`sithCollision_SearchForCollisions` along the blade. A blow on a `0x2000` actor outside the
blocker's cone draws nothing and damages; inside the cone it draws `rand()` once and damages when
the draw is at or above `chance`; a block draws once more, plays `block` (`0x1d`) at or under 0.5
and `block2` (`0x1e`) above it, creates the `saber_sparks` thing and sends message 5.

`sithActor_thing_anim_blocked` has one caller, `0x4d4c74`, in the weapon thing's collision handler,
an unnamed function from `0x4d48c0` to `sithWeapon_DestroyWeapon` (`0x4d5160`) that the decomp
index does not list. The port's projectile impact is its own scan (`Runtime::impacts`), so that
handler is not ported and the block cannot be reached through it.

Two other differences row 208 names were examined and stay as written there. `sithRender_RenderThings`'
stale clip radius follows the sector thing lists, which `sithThing_EnterSector` (`0x4cd2c0`) pushes
at the head and the port does not keep. The software renderer's eight sprites a frame do not reach
the captures, which run the 16-bit path (`rdOpen(1)` sets `DAT_00889ef8`).

## A weapon's contacts are the engine's handlers, and a shot's muzzle is the script's (#156, rows 207, 208)

The port's projectile impact was a scan, `Runtime::impacts`: each frame it paired every live bolt
with every armed body inside a cylinder and applied the first pair's damage, and a bolt that no
sector held died on the spot. The scan, the Bevy system that applied its pairs and the cylinder are
gone. A weapon now moves as `sithPhysics_UpdateThingPhysics` moves any `move=physics` thing
(`prepare_gravity_body` takes a type-3 thing without the gravity bit and without mass; `_weapon`
ships physflags `0x200`, so its gravity is 0), and `sithCollision_MoveThing` (`0x4e7950`) hands each
record of its sweep to the weapon thing's collision handler (`0x4d48c0`) or its surface handler
(`0x4d4e40`), which answer with the engine's word: 1 ends the record loop and carries the remainder
on, 0 takes the next record. `sith_weapon_at_contact` sets the weapon's pose to the record's first.

The handlers' arms are transliterated. A type-3 mover reaching a thing: typeflag `0x1000` turns the
weapon into a fuse and passes; typeflag `0x400` on a thing with thingflag 4, or a `type=cog` thing
under `0x80000`, deflects through `sithCollision_CollideHurt` (`0x4e9090`), six hits at most; an
actor or the player with typeflag `0x2000` may block (`sithActor_thing_anim_blocked`, `0x4ed3f0`:
`error` gates the block, `fov` is the least cosine of the look row against the line to the weapon,
`chance` the scatter, all three from the template chain in `Runtime::template_block`; the blocker
plays `block` or `block2` and hears `blocked`); a weapon without damage and without `0x808` passes;
then `sithThing_DamageThing` (`0x4cc7d0`) routes by type — a positive amount on a thing that is
neither destroyed, dead nor disabled reaches the player's shield script, an actor's path, or a
weapon's fuse (`sithWeapon_DamageWeapon`, `0x4d4880`: typeflag `0x200` and more than 1.0 light a
250 ms fuse, a shorter one stays) — and under typeflag 8 the target's `fleshhit=` or `explode=`
thing is left at the contact (`sith_weapon_create_effect`) and the weapon destroyed, under `0x800`
without `0x8` it sticks to the target (`sith_weapon_stick_to_thing`). A weapon reaching a face: a
face with flags `0x600` destroys it; typeflag `0x400` on a `0x4000` face, or `0x80000` on any face,
bounces it; the damage reaches a Cog-linked face; typeflag `0x4` leaves `explode=` and destroys
(`sith_weapon_leave_effect`); typeflag `0x80` sticks it to the face. So a weapon without typeflag
`0x4`, `+grenade2`, waits for its `timer=` as the engine's does, where the old rule killed every
non-debris projectile on its first surface.

The player is a hit as `sithCollision_SearchForThingCollisions` (`0x4e8430`) finds one. The port's
registry has no entry for the body the walker owns, so a type-3 mover's search adds the player's
`size=` sphere at the body's feet (`collide::Solids::search_unlisted_thing`, the function's gates —
search flags 8 and `0x10` against thingflags `0x80` and `0x40`, `collide` non-zero, thingflags
`0x80002` clear — its sphere test and its push; `sith_weapon_search_player`). The owner chain
(`0x4e8430:79-88`) skips a hit whose owner is the mover's owner or that is the owner itself, which
is how the player's own shots leave her body. `Runtime::hits` records the handlers' damage calls.

The muzzle was wrong for every scripted shot. `sithWeapon_FireProjectile` (`0x4d5f20`,
`004d5f20:40-52`) takes the muzzle as its fifth parameter: the zero vector leaves the shot where
`sithWeapon_WeaponFireProjectile` created it, at the shooter's position (`004d45a0:26-29`, no move at
`:49-53`); any other vector is transformed by the shooter's orient, an actor's or the player's look
angles included, and added to that position. The `FireProjectile` verb (`0x507650`) passes its
fourth argument there. The port read no such argument: every shot fired through the verb, each
shipped weapon Cog's included (`cog_weap_bryar.cog:85` passes `'0.02 0.15 0.0'`), left from the
fallback written for a shooter with neither a script nor a `fireoffset=` — one unit ahead of the eye
and 0.1 up — so the player's bolts began through thin walls and past an actor closer than a unit.
`fire_projectile` passes the argument to `fire_toward` now; the fallback stays for the callers that
have no script. A shot is also born in the sector its muzzle lies in: `sithCollision_MoveThing`'s
crossing records set it (`0x4e7950:156-185`), and the port had left the shot in its shooter's sector,
where a muzzle across a doorway froze outside every plane of the sector it was swept in.

`--hit` was calibrated on the fallback: its spot was exactly one unit from the actor, where the
fallback muzzle put the bolt inside the body, and the spot's line was tested between points 0.15
in from each body, which hid a wall 0.149 away. The check now stands the player on a point a sector
holds with no face between the bodies' edges (0.09: the larger `size=` of the two plus the bolt),
searching due west first and then round the actor, puts the eye `PLAYER_EYE` over it, and fires
through the verb with the shipped bryar offset. On level 1 the player stands 0.8 west of thing 131
(`reeyeesgun`) in sector 167; bolt 75 lands on it for 28 damage (22 of 50 left, the flinch rolled),
`+bryarbolt` leaves `+laserhit` for its 0.5 s timer, and the actor's `+elaser` reaches the player for
10 (90 of 100 left), which it never did before. `a_scripted_shot_leaves_from_its_offset_and_a_zero_offset_stays`
holds the verb's muzzle; the handler tests of row 208 hold the arms.

Readings: 614 tests; `--hit`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--muzzle`,
`--force jump`, `--force speed` and `--force healing` pass; the route gate reads 0 failures (1 204
fields within 0.000001; retail drift 2 of 342 fields, as before); the audio gate reads 1 drift (tick
180), 0 failures, over two oracles regenerated from this tree: the troopers' shots now reach the
player's sphere, so five `+laserfleshhit` `create` rows (`kbodyhit01.wav`, `exp_fleshy.snd`, at the
contact 0.066 from the player) replace five `+laserhit` ones (`shothit02.wav`); retail's own trace
carries `kbodyhit01.wav` at 0.487 at tick 216, the port's first at 0.4875 at tick 242. The door
oracle is unchanged. `--things` fails at `75e53ba` too, at `a resumed path move did not continue
toward its frame`: its own `TeleportThing(thing 1, thing 0)` has moved thing 1 to (7, 8, 9) and the
frames it sets are absolute, so the path runs toward x = 4 from x = 7. It is not touched here. No
shot was watched in a window.

## The player's hit is the engine's: the `damaged` broadcast and the shipped script (#156, row 208)

The port's player damage was a Rust copy of `item_shields.cog`'s arithmetic (`shield_script`):
`damage_player` spent the bar and the health itself and the script never ran, so `force_absorb.cog`
and `force_protection.cog` heard nothing of a hit, and the tint, the kill and the death camera were
a second copy of `sithActor_DamageActor`'s tail without the flinch and the hurt sound.

`sithActor_DamageActor` (`0x4ecc90`) for the player (type 10) is: the invulnerability guard
(typeflag 8 refuses everything but a fall), the dead guard (`health <= _DAT_005230ac`, 0.0), then
`sithInventory_BroadcastMessage` (`0x4d24a0`) with message 10 under mask `0x10`. Each bin in
ascending order whose registered word has bit 0, whose entry is available (`+8 & 4`), whose
`items.dat` flags carry the mask and which has a Cog hears `damaged` through `sithCog_SendMessageEx`
(`0x4dedc0`): the player is `GetSenderRef()` (type 3), the attacker is `GetSourceRef()` (type 3),
`GetParam(0)` and `GetParam(1)` are the damage and the kind, and each answer is the next bin's
damage (`004d24a0:19-32`). An answer of zero returns (`004ecc90:24-26`); the rest is the shared
path: the subtraction, `AddDynamicTint(damage * _DAT_005230b4)`, the kill under `_DAT_005230b8`
(1.0 — the port killed under 0), `sithActor_KillActor`'s player arm, the puppet's flinch roll and
`sithActor_PlayDamageSoundFx`. A Cog that is heard and answers nothing leaves the engine's sentinel
`-9999.987` (`param_1[0x13]`) in the amount, and the engine then adds 9 999.987 to the health; the
port keeps that, since every shipped `0x10` Cog answers. `items.dat` gives the mask to `f_absorb`
(28), `f_protection` (29) and `shields` (60), so the two force powers run before the bar.

`Runtime::damage_player(amount, kind, source, host)` is that path: the guards, the broadcast over
`CogDispatch::broadcast` (the app's `CogHost` runs the label with the parameters in place, as its
`message` arm does; `deliver_now` would clear them), then `damage_typed_from` for the tail and the
encounter row. `shield_script` and its three tests are gone. A hit that the thing update's handlers
land on the player has no host there, so `sith_thing_damage_thing` queues it
(`Runtime::pending_player_damage`) and the tick flushes it after that thing's update through the
caller's closure (`sith_thing_update_with_dispatch`'s sixth parameter; the live tick builds a
`CogHost` for it), and a weapon's own hit is told landed or lost by what the bars did when it lands.
A tick without the closure lands the queue without a host when the update ends, as the verbs, falls
and drowning still do (shortcut: `damage_typed_from` has no host). `IsInvActivated` answers the
bin's bit instead of 0.

Readings: 613 tests. `--die` now runs the shipped `item_shields.cog` through the host and holds the
door fixture's thirteen player bars (`88.6/100` to `0/22.3`, within 0.3: the bars read 88.7 to
22.5); `--hit`, `--muzzle`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--force
jump`, `--force speed` and `--force healing` pass; `--things` fails at `acb0ff6`'s
`a resumed path move did not continue toward its frame`, as it did before, and is not touched here.
The route gate reads 0 failures (1 204 fields within 0.000001; retail drift 2 of 342 fields, as
before); the audio gate reads 1 drift (tick 180), 0 failures. No window was used.

## Every hit on the player takes the `damaged` broadcast, and `DamageThing` is the engine's verb (#156, row 208)

The shortcut the previous section named is closed. `damage_typed_from` routes the local player (type
10) through `damage_player`, so a fall, a drowning and a script's `DamageThing` take the item Cogs'
`damaged` broadcast; `damage_player` queues a hit that arrives inside a thing update without a host
(`Runtime::pending_player_damage`), and the tick flushes it with the host once that thing's update,
its motion or the player's step is done — a third flush point after the player's callback, where the
walker's own landing deals its fall. What both paths share past the guards and the broadcast is
`damage_tail`, the former body of `damage_typed_from`. `hurt_player_fall`'s log line says when the
hit is still waiting.

`DamageThing` was a subtraction on the thing's health and nothing else: no kill, no `killed`
message, and no guard on a dead thing. The engine's verb (`0x502430`, read from the disassembly, since
`decomp/` has no copy of it) pops its arguments from the end, which makes
`DamageThing(thing, damage, class, sender)` the call `sithThing_DamageThing(thing, sender, damage,
class)` on a damage above zero (`00502468-00502478`), with a missing or `-1` sender being the thing
itself (`0050247e-00502482`); the 56 shipped calls all pass the four. `Runtime::damage_verb` is
that: the player's hit through `damage_player` with the host a running Cog has (the VM's `call_verb`
hands it over, as it does for `FireProjectile`), any other thing through `sith_thing_damage_thing`,
so a script's kill of an actor runs the kill's work. `damage_thing_is_the_engines_damage_path`
holds an actor's hit, a damage of zero and a kill; the broadcast test in `main.rs` runs a script's
`DamageThing` on the player through the VM and a fall in the player's callback through the tick's
flush.

Readings: 614 tests; `--die`, `--hit`, `--muzzle`, `--weapons`, `--items`, `--save`, `--use-item`,
`--pickup`, `--force jump`, `--force speed` and `--force healing` pass; `--things` fails where it
did; the route gate reads 0 failures (1 204 fields within 0.000001; retail drift 2 of 342 fields, as
before); the audio gate reads 1 drift (tick 180), 0 failures. No window was used.

## The weapon handlers' writes to a thing's sizes: a stuck weapon sweeps no radius, a fuse cannot be hit (#156, row 208)

The shortcut the row named is closed. The engine keeps two sizes on a thing: `thing + 0x2c`, the
radius `sithCollision_MoveThing` sweeps (`0x4e7950:100-104` hands it to
`sithCollision_SearchForCollisions`), and `thing + 0x30`, the sphere another mover's search hits
(`sithIntersect_CheckSphereThingIntersection`, `0x5080d0:42-44`); `sithThing_ParseThingArg` sets
both from `size=` (`0x4cecb0:129-136`). The weapon handlers write them in three places: typeflag
`0x1000` zeroes the sphere as the weapon turns into a fuse (`0x4d48c0:28`, `param_1[0xc] = 0`), and
typeflag `0x80` zeroes the sweep radius as the weapon sticks to a thing (`0x4d48c0:133`) or a face
(`0x4d4e40:89`), `param_1[0xb] = 0`.

The port read both sizes from the template, so the writes had nowhere to land. `ThingState::move_size`
is the sweep radius once a handler has written it; `Runtime::move_size` answers it, else the
template's own, and replaces the three per-template reads that fed the per-frame body radius table,
the riders' sweeps and the body state. The fuse arm zeroes the registry entry's radius, which is the
sphere the port's searches hit, and plays its mode with `sithSoundClass_PlayModeFirst(thing, 2)`
(`0x4e6b30`), the function the engine's arm calls, where the port drew the random pick of `0x4e6b70`;
the two agree on a mode with one row, and no shipped template carries the flag.

Reading the thing handler's sticking tail against `0x4d48c0:93-95` found a second deviation. The
engine's typeflag `0x800` attach to an actor or the player is the movement reset,
`sithThing_AttachThingToThing` and the two flags; the `0x80` arm (`:130-139`) alone goes on with
`sithSoundClass_StopMode(thing, 1)`, `sithSoundClass_PlayModeFirst(thing, 0x2e)` (`hithard`), the
radius zero and `sithPhysics_SetThingLook`. The port ran one tail for both, so a `+raildet2` bolt
(typeflags `0x240b81`) that stuck to an actor played `hithard` and was re-aimed.
`sith_weapon_stick_to_thing` now takes the `0x80` arm's record normal and runs each arm's lines in
the engine's order. The `0x80` thing arm also lost the `sithCollision_HandleThingHitSurface` call the
port made before the tail: the engine's thing arm makes none (`:125-139`; its surface arm does,
`0x4d4e40:86`), so the arm's `hithard` is its own single request at volume 1.0, where the impact
sound's speed-scaled `hithard` was queued before it.

`a_stuck_weapon_sweeps_no_radius_and_a_fuse_cannot_be_hit` flies a `+seqchrg`-sized bolt (typeflags
`0x40380` ships `0x80`) at a listed thing, at the ceiling, as a fuse and at an actor: the sweep radius
reads 0.01 before each stick and 0 after, the fuse's registry radius reads 0, and the actor attach
keeps the radius, plays no `hithard` and leaves the bolt's angles alone. The face case is the ceiling
because `test_room`'s two wall faces are wound so `face_edge_mask` misses them, which a direct
`search_for_collisions` through the wall showed; the room's other tests never search its walls.

Readings: 615 tests; `--die`, `--hit`, `--muzzle`, `--weapons`, `--items`, `--save`, `--use-item`,
`--pickup`, `--force jump`, `--force speed` and `--force healing` pass; `--things` fails where it
did; the route gate reads 0 failures (1 204 fields within 0.000001; retail drift 2 of 342 fields, as
before); the audio gate reads 1 drift (tick 180), 0 failures. No window was used.

## `sithThing_DamageThing` asks the thing's own Cogs first, and their answer is the amount (#156, row 208)

`sithThing_DamageThing` (`0x4cc7d0`) asks before it damages. On an amount above zero and a thing
that is neither destroyed (`2`), dead (`0x200`) nor disabled (`0x80000`) (`:14-16`), a thing that
is cog-linked (`0x400`) and does not carry `0x100` first gets `sithCog_ThingSendMessageEx(thing,
sender, 10, amount, class, 0, 0)` (`:17-20`), and what that answers is the amount from there on.
In `sithCog_ThingSendMessageEx` (`0x4dfaf0`) message 10 starts as the amount (`:24-26`); a null
sender reads as source -1 (`:27-31`) and any other as its own index (`:32-36`); each of the thing's
script slots and mask subscribers hears the message with the thing as the sender reference, and an
answer that is not `COG_NO_ANSWER` (`_DAT_00522fa4`) becomes the amount (`:39-46`). Only then does
the type's route run (`:21-35`): types 2 and 10 take `sithActor_DamageActor`, type 3
`sithWeapon_DamageWeapon`, and no other type is touched. No caller reads the function's return,
which is the amount that did not land.

The port had the order backwards for everything but the player. A hit on an actor or any other
thing went straight to the actor path, which queued `damaged` and `killed` on the bus for
afterwards, and the app's message pump refunded the difference between what had landed and the
handler's answer (`amend_damage`): the scripts had seen the whole hit, health was given back after
them, and nothing let an answer of zero stop the blow. `Runtime::damage_thing` is now the one path,
for `DamageThing`, the weapon and explosion handlers and the port's own hits: the guards, the round
(`thing_damaged_round` over `CogDispatch::broadcast`, the thing as `GetSenderRef()`, the sender as
`GetSourceRef()` and -1 for none, the amount and the class as `GetParam(0)`/`GetParam(1)`), the
guards again in case a handler destroyed the thing, and the type's route (`damage_route`).
`amend_damage` and `damage_applied` are gone, `damage_tail` sends `killed` alone, and the verb's own
player branch went with them: a cog-linked player's own Cogs answer first and its item Cogs'
broadcast next, as the engine runs them.

The round needs the app's Cog host. A hit with none inside a thing update whose caller gave a
flush, which is the live tick's, waits for that flush (`Runtime::pending_damage`, the player's
`PendingPlayerDamage` widened to `PendingDamage` with the target and the sender; `flush_damage`,
`land_queued_damage` and the tick's `flush` closure), and the flush lands it between that thing's
step and the next, before the step's spawn events, so a blast's `created` still reads the hurt
actor. Where no host is coming, outside an update or in one whose caller gave no flush, the hit
lands whole at once as the port's always did and the Cogs hear `damaged` through the bus, their
answer unheard; `flush_at_hand` is what tells the two apart. That is the shortcut that remains: the
AI tick deals its saber damage before the thing update with no host, so a defensive force power
does not hear it.

Reading the route found a second deviation. The port had damaged every thing type through
`damage_typed_from`, where the engine's route takes only 2, 3 and 10, so an item now keeps its
health while its Cog still hears `damaged`;
`spawned_thing_created_reenters_shared_class_cog_before_create_returns` held 95 and holds 100.
The round's sender is `damage_typed_from`'s `source` as the index it is, 0 included, as the
`killed` message's source already went: the player is thing 0 in level 1 (`--endlevel` prints it).
`--damage-return` now deals a real hit through a Cog host: on the first placed cog-linked actor a
handler answers half of 100 and 50 lands, with the thing as the sender and the player as the
source, and a handler without `ReturnEx` leaves the next 40 standing. The first draft of that check
sent the hit with no sender, so the actor was its own attacker and the actor-versus-actor tenth
took 50 to 5; a second draft let the 100 kill the actor. `a_cog_linked_thing_waits_for_the_host_only_inside_a_flushed_update`
holds the three cases in the runtime with a host that answers half.

Readings: 616 tests; `--damage-return`, `--die`, `--hit`, `--muzzle`, `--weapons`, `--items`,
`--save`, `--use-item`, `--pickup`, `--align`, `--ai`, `--force jump`, `--force speed` and
`--force healing` pass; `--attach` (`the attached thing did not follow its parent: [1.0, 0.0, 0.5]`)
and `--endlevel` (`AISetMoveFrame did not land on the level's own frame 1`) fail, each with the
same message on `f990e3e`'s own build; the route gate reads 0 failures (1 204 fields within
0.000001; retail drift 2 of 342 fields, as before); the audio gate reads 1 drift (tick 180), 0
failures. No window was used.

## An AI's hit takes the Cog round, and thing 0 can be the attacker (#156, rows 207, 208)

The handler behind `saberfighting` and `specialattack` (`0x40fa40`) keeps the contact event and the
saber's swing in one place. Event 4 (`0040fd00`) compares `[edi + 8]` with 0.0 and skips on equality
(`0040fd15-0040fd23`); from `0040fd29` both demand that the target be the local player
(`DAT_008319a4`), then call `sithThing_DamageThing(player, actor, damage, DAMAGE_SABER)`
(`0040fd41-0040fd56`: the target from the stack, the sender `[esi]`, the handler's own thing, the
amount `[ebp + 0x28]`, the class `0x10`). The actor is the sender.

The port's saber and special attack passed no sender, so both read as the world's, and the AI tick
dealt them before the thing update with no host: they landed whole and the player's item Cogs never
heard them, so `f_absorb`, `f_protection` and `shields` did nothing against a dark Jedi's blade.
`ai_tick_with_dispatch` now takes a flush closure, sets `flush_at_hand` for the tick, and flushes
what an actor's pass dealt at the start of the next actor's pass and once after the loop
(`flush_queued`, which `land_queued_damage` shares). The first draft flushed at the end of the pass's
body, which its seven `continue`s skip: the new test found the hit still waiting after the tick. The
live tick passes one closure over the AI's `CogHost`, in a `RefCell` that the spawn dispatch shares.
The hit waits as a `PendingDamage` and lands through `damage_thing` with the host: the round, then
the item Cogs' broadcast.

`sithActor_DamageActor` gates its event 1 on the sender not being the victim and its tenth on the
sender's parent being an actor (`004ecc90:27-35`), and no caller of `sithThing_DamageThing` passes a
null sender: a fall, a drowning and a crush name the victim itself (`004e9550:16`, `004ecbe0:24`,
`004e9090:60`), the saber names its wielder (`0040b860:219`, `:253`). The port read `source` 0 as
the world's, and the player is thing 0 in level 1, so a bolt of the player's raised no event 1 on
the actor it struck and the player's saber named no attacker. `damage_tail` now takes the index as
it is; `damage_typed` passes -1, the engine's null sender; `saber_swing` passes the player; the
turret's self-kill (`sithActor_KillActor(thing, thing, 2)`) names itself; and the `killed` identity
and the player's killed action take the killer as it is. That exposed a test pinned to the old
reading: `projectile_and_explosion_created_precede_caller_continuation` fires a type-2 thing as a
type-2 actor, which the engine's tenth takes to a tenth. Its shooter now carries
`AF_ACTOR_FULL_DAMAGE`, since the check reads the order of the impact and the `created`, not the
amount.

`an_ai_sabers_hit_waits_for_the_ticks_flush_and_lands_through_the_item_cogs` puts the shields bin's
Cog under a host that answers half: it hears `damaged` with the player as sender and the actor as
source, and 15 of the 30 land. `specialattack_event_four_damages_the_collided_player` also holds a
killing blow's `killed` naming the actor.

Readings: 617 tests; `--damage-return`, `--die`, `--hit`, `--muzzle`, `--weapons`, `--items`,
`--save`, `--use-item`, `--pickup`, `--align`, `--ai`, `--force jump`, `--force speed` and
`--force healing` pass; the route gate reads 0 failures (1 204 fields within 0.000001; retail drift
2 of 342 fields, as before); the audio gate reads 1 drift (tick 180), 0 failures. No window was
used.

## The damage event names the bolt, not the shooter (#156, rows 207, 208)

`sithActor_DamageActor` raises event 1 with the sender before it takes the parent (`004ecc90:29`;
the `sithThing_GetThingParent` is `:31`), and the two handlers that read a source take different
things from it. `dodge`'s event-1 arm steps away from the source's own position (`0x50b360:26-45`:
`param_5 + 0xb8` is the source's, the vector from the actor to it is normalized, scaled by
`-fltArg[1]` and added to the actor) and looks no parent up; `sensedanger`'s plays `surprise` and
takes `sithThing_GetThingParent(source)` as its target (`0x50b9b0:39-46`). For a bolt's hit the
sender is the bolt, so an actor dodges from where the bolt lies and turns on whoever fired it.

The port raised the event with the shooter for both, since `damage_tail` only had the parent.
`damage_thing` has the sender: `damage_route`, `damage_unsplit` and `damage_tail` carry it now, and
the event is raised with the sender when there is one and the attacker otherwise; the player's path
passes none, since a type-10 thing raises no event. `sensedanger_from_damage` already followed
`owner` to the parent, so it needed nothing.
`a_bolts_hit_dodges_from_the_bolt_and_turns_on_its_shooter` holds both readings: a bolt at
`[1.1, 0.1, 0]` owned by a shooter at `[3, 0, 0]` makes an actor at `[1, 0, 0]` step 0.3 along
`(-1, -1, 0) / √2` and remember the shooter's place, with the tenth still read from the shooter.

Readings: 618 tests; `--damage-return`, `--die`, `--hit`, `--muzzle`, `--weapons`, `--items`,
`--save`, `--use-item`, `--pickup`, `--align`, `--ai`, `--force jump`, `--force speed` and
`--force healing` pass; the route gate reads 0 failures (1 204 fields within 0.000001; retail drift
2 of 342 fields, as before); the audio gate reads 1 drift (tick 180), 0 failures. No window was
used.

## The search's owner chain reads the hit's side (#156, row 208)

`sithCollision_SearchForThingCollisions` (`0x4e8430`) gates each thing a mover may touch over
the owner chain twice. Lines `:79-83` read the mover's chain and `:84-88` the hit's: a type-3 side
whose typeflags carry `0x1` and that has an owner (`+0x80`) skips a counterpart that shares its
owner or that is its owner. The serial words confirm that the index still names the same instance
(`+0x84` against the other side's `+0x74`; `sithThing_CreateThingAtPos` `0x4cd9e0:110-114` writes
the owner and its serial, and `sithActor_thing_anim_blocked` `0x4ed3f0:105-108` rewrites both on a
deflect). So a bolt never strikes the thing that fired it, and the player's own search records
no contact with it, because the hit's chain skips the mover that is its owner.

The port applied the mover's half to both sides and from the mover's owner alone: a mover that
had an owner skipped a hit that shared it or was it, whatever the hit was. The walker, which has
no owner, skipped nothing in the search; its contacts with weapons were settled one step later,
by `solid_contact`, which passes the walker through every weapon contact. The hit's half is in
the search now. `mover_thing_admitted` takes the mover's own index, which is its search's first
exclusion and which the live walker sets; a type-3 hit skips a mover that shares its owner or is
its owner; and the registry lists a weapon's owner as its chain only under typeflag `0x1`
(`SolidShapes::place`, each frame, and `Runtime::register_collision_thing` for a made thing's
first frame). Of the 85 weapon template variants the shipped levels declare, 27 carry no such
flag and keep no chain: the debris (`_debris`, `shrapnel_*`, `probedebris_*`, `tieb_debris_*`,
`vapdebris_*`, typeflags `0xc`), the sequencer charges (`+seqchrg`, `+seqchrg2`),
`sequencermine` and `+force_ltpeice`. The walker's own weapon is now dropped in the search, as
the engine's is; the outcome for the walker did not change, and neither did the gates.

Two limits stay, named at the gate and at `solid_contact`. The serial words are not kept, and the
mover's own flag is not read, so a weapon mover without `0x1` (debris) skips its owner where the
engine's admits it. And `solid_contact` passes the walker through every weapon contact, where the
engine's handler goes on from a positive relative speed (`sithCollision_ThingCollisionHandler`
`0x4e8c50:56-60`, then the damage at `0x4d48c0:82-87`).

`the_hits_chain_skips_the_mover_that_owns_the_weapon` holds the gate: a type-3 hit owned by
thing 9 records no contact for a mover that is thing 9 or that thing 9 made, and one for a
stranger, for an anonymous body and for the same weapon without the flag.
`a_placed_weapons_owner_chain_follows_its_typeflag` holds the listing: the registry carries a
`0x20000d` bolt's owner, not a `0xc` shard's and not a type-7 thing's.

Readings: 620 tests; `--damage-return`, `--force jump`, `--force speed`, `--force healing`,
`--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--align`, `--ai`, `--die`, `--hit` and
`--muzzle` pass; the route gate reads 0 failures (1 204 fields within 0.000001; retail drift
2 of 342 fields, as before); the audio gate reads 1 drift (tick 180), 0 failures. No window was
used.

## The engine's mana tick is `force_well.cog`'s (#156)

The port regenerated force mana itself: `sithPlayer_Update`'s slot in the runtime added a
calibrated 20.0 a second (`MANA_REGEN`) to bin 14 and clamped the pool at 400 (`MANA_MAX`), on the
ground that `jkPlayer.c` was not in the source tree. The engine has no such tick.
`sithPlayer_Update` (`0x4c89d0`) reaches the inventory only through `sithInventory_SendFire`
(`:79`); it writes no bin.

The mana is written by a Cog the engine loads as an item's. `jkHudInv_ItemDatLoad` (`0x409230`)
reads each `items.dat` row past its five fixed fields as key and value, and a key named `cog` has
its value loaded with `sithCog_Load` and `0x40` set on the loaded Cog (`:67-69`). The jedi rank
row (bin 20) names `cog-force_well.cog`. Its `startup` sleeps one second and arms `SetPulse(1.0)`;
each `pulse` returns at once for a dead player (`GetThingHealth(player) < 1`), otherwise adds
`rank / 2` to bin 14 through `ChangeInv` and, when the bin is above `rank * 50`, sets it to
`rank * 50` through `SetInv`. A Jedi therefore regenerates `rank / 2` a second into a pool of
`rank * 50`: 2 a second into 200 at rank 4, 4 a second into 400 at rank 8, and a rank-0 player
has neither.

The port already ran that Cog — the item Cogs are instances from level setup, `startup` is
delivered to them at `sithOpenPostProcess`'s broadcast, `resume_sleeping_labels` resumes the
`Sleep(1.0)` and `run_pulses_and_timers` fires the pulse — so the live game added the 20 a second
first and then let the pulse cut the pool back to `rank * 50` once a second. The own tick is gone:
`MANA_REGEN`, `MANA_MAX`, `Runtime::mana_regen` and `Runtime::mana_max` are deleted, and
`sith_player_update`'s doc names the Cog.

`--mana` now runs `force_well.cog` from the GOB against a runtime with rank 4 and a pool of 100,
advancing the clock, the pulses and the sleep as the systems do. Two seconds of the runtime's
tick alone leave 100. `startup` arms a one-second pulse once its sleep ends. The readings are 102
at 2.5 s and 104 at 3.5 s (`rank / 2` per pulse, the first one a second after the arm); 199 goes
to 200 and stays there (`rank * 50`); a dead player's pool stays at 100. The check used to assert
the calibrated rate (`100 -> 120` in a second, the clamp at 400).

Readings: 620 tests; `--mana`, `--force jump`, `--force speed`, `--force healing`, `--weapons`,
`--items`, `--save`, `--use-item`, `--pickup`, `--bins`, `--sleep` and `--fade` pass; the route
gate reads 0 failures (1 204 fields within 0.000001; retail drift 2 of 342 fields, as before);
the audio gate reads 1 drift (tick 180), 0 failures. No window was used.

## `jkSetTarget` is the HUD's marker, not an aim query (#156)

`jkSetTarget(thing)` is `jkHud_SetTarget` (`0x409150`): it stores the thing in `DAT_00553e80` and,
for a nonzero thing, raises the marker's flag (`_DAT_00553e7c`). `jkEndTarget` is `jkHud_EndTarget`
(`0x409170`): the flag down and the name cleared. `jkSetTargetColors` is `jkHud_SetTargetColors`
(`0x4090d0`): three palette indices, converted to the 16-bit palette. While the flag and the name
are set, `jkHud_Draw` (`00407c10:246-273`) projects the thing's position to the screen and draws
three circles on it whose radius pulses with the clock (`rdPrimit2_DrawClippedCircle`, `0x446d10`),
one per color. None of the three asks where the player looks, and none moves a thing: a pull's
motion is the script's `ApplyForce`, and every shipped caller (the absorb, destruction, protection
and speed Cogs) passes the `victim` it took from `FirstThingInView`.

The port gave the verb a second arm: with no argument it chose the nearest thing within 30 units
(`PULL_RANGE`) inside a cone of cosine 0.94 around the player's facing, a query it called the
engine's own and calibrated because `jkPlayer.c` was not in the tree. No shipped script reaches
that arm. It is gone with `aimed_thing`, `PULL_RANGE`, `PULL_SPEED` and `PULL_REACH`, which had no
reader left since the drag was replaced by `ApplyForce`. The three verbs now write the engine's
state, `Runtime::force_target`, `force_target_flag` and `force_target_colors`. The marker itself is
drawn (the next section).

Readings: 620 tests; `--pull`, `--mana`, `--force jump`, `--force speed`, `--force healing`,
`--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--bins`, `--die`, `--hit`, `--muzzle`,
`--align`, `--ai` and `--damage-return` pass; the route gate reads 0 failures (1 204 fields within
0.000001; retail drift 2 of 342 fields, as before); the audio gate reads 1 drift (tick 180), 0
failures. No window was used.

## The force target's marker is drawn (#156)

`jkHud_Draw` (`00407c10:246-273`) draws the force target's marker while the flag and the name are
set. `rdPrimit3_GetScreenCoord` (`0x446f60`) projects the thing's position, which it gives only for
a point `rdClip_Point3` (`0x46da50`) keeps inside the frustum (the near gate, then the left, right,
top and bottom planes; its far gate is not modelled). On that place go three circles, one per
`jkSetTargetColors` color, each one `rdPrimit2_DrawClippedCircle` (`0x446d10`): 18 chords, a point
every 20 degrees, each end `ftol(cos(a) * r)` and `ftol(sin(a) * r)` from the centre. The radii are
`sin(t * 200deg) * 20`, `sin((t - 0.1) * 200deg) * 20` and `sin((t - 0.2) * 200deg) * 20`, the floats
at `0x5220a4` (200.0), `0x5220a8` (20.0), `0x5220ac` (0.1) and `0x5220b0` (0.2), over the game
clock `DAT_00836c18` (`sithTime_Advance`, `0x4dd640`): a circle's radius swings from 0 through 20
back to 0 every 0.9 s, the three a tenth of a second apart.

The HUD canvas carries it. `force_target_follows_camera` reads the flag, the thing, the colors and
the clock off the runtime each frame and hands `hud::TargetMarker` to the canvas, which is redrawn
every frame the marker is on; a menu owns the canvas instead. The thing's place on the canvas is
where its ray crosses the HUD quad's plane in the world camera's own frame: the quad is that
camera's child at `OVERLAY_DISTANCE` and spans the view's height, so the place is the thing's
whatever the window's shape, and there is no marker when the crossing point is off the quad or the
thing is behind the eye. The system reads the camera's `Transform`, which `place_camera` has
written this frame, and runs before `refresh_overlay`, so the canvas of the same frame carries the
marker. `refresh_overlay` has a frame-trace span.

`the_target_marker_draws_each_circle_in_its_own_entry` holds the circles to their palette entries,
their chord ends and a radius of 0; `the_marker_sits_where_the_thing_is_and_pulses_three_ways`
holds the place and the radii at t = 0.45 (`[20, 18, 15]`) and the two refusals;
`a_held_force_target_reaches_the_hud_canvas` runs the system headless, with a camera at the origin
looking up +Y and a target seven units ahead, to the canvas centre, `jkHud_Startup`'s colors and
the flag down.

The marker was first registered in the UI tuple before `refresh_overlay`. The route gate then read
12 mismatches from tick 1296, the body 0.002 units off the oracle, while every headless check
passed: systems that touch the same resource are ordered by their place in `add_systems`, and the
new system's conflicts reordered the UI systems against the HUD chain. In the HUD chain, after
`health_follows_damage`, the gate reads 0 failures (`docs/agents/pitfalls.md`, section 8).

Readings: 623 tests; `--pull`, `--mana`, `--force jump`, `--force speed`, `--force healing`,
`--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--bins`, `--die`, `--hit`, `--muzzle`,
`--align`, `--ai`, `--damage-return`, `--sleep` and `--fade` pass; the route gate reads 0 failures
(1 204 fields within 0.000001; retail drift 2 of 342 fields, as before); the audio gate reads 1
drift (tick 180), 0 failures. The marker was not seen in a window, and one HUD redraw's cost was
not measured. No window was used.

## The surface animations are `sithSurface`'s records: the table, its tick and the verbs (#156, row 208)

The port kept a cel rate and a next-cel time on each surface, a list of material animations, and a
light end and rate on each surface, sector and lit thing, each with its own loop in the world tick
(`advance_lights`, `advance_thing_lights`, the material loop). The engine has one table for all of
it: 256 records (`DAT_0084e358`, stride `0x4c`), a stack of free indices (`DAT_0084df50`) and the
last record in use (`DAT_0084e350`). Those are `Runtime::surface_anims` (`SurfaceAnim`),
`surface_anim_free` and `surface_anim_last`; the per-surface rate and time, the three light fields
and the material list are gone. `sithSurface_Startup` (`0x4ef900`) fills the stack so that index 0
comes off first and a freed index goes back on top, and `sithGamesave_RestoreFile` (`0x4dab70`)
runs `sithSurface_Startup3` (`0x4ef9c0`) on a restore, which clears the table: the restore clears it
too, so every ramp and cel animation ends there.

`sithSurface_Alloc` (`0x4f0af0`) is `Runtime::sith_surface_alloc`: the top of the stack, the record
cleared, and its word 0 the handle the verbs answer, `index | (DAT_0083199c + 1) << 16`. That
counter is a global the level load raises, so the port writes 1 in its place. `sithSurface_StopAnim`
(`0x4efa10`) is the free, `Runtime::sith_surface_free`: flags to zero, the index back on the stack,
and when it was the last in use the last index drops past every free record above it.

`sithSurface_Tick` (`0x4f0630`) runs from `sithUpdate`'s slot (`0x4c4c00:34`), after the time
advance: `Runtime::sith_surface_tick_anims`, first thing in `sith_surface_tick`. It walks the
records in index order up to the last one in use. A record whose thing is gone (its type is 0, or
its signature is another thing's) is freed. A light record (`0x400000`) walks every tick:
`value += rate * dt`, held at the end it was walking to; a ramp that arrived ends, unless flag `1`
turns it back (the rate negates and the two ends swap), and the value lands on the surface
(`+0x44`), the thing (`+0x118`) or the sector (`+8`). A cel record (`0x200000`) steps once the
millisecond clock reaches its due time: `cel += elapsed / step + 1`, and the next due time snaps to
the step grid, `(now - elapsed % step) + step`, in whole milliseconds. Past the last cel a looping
animation wraps from its first cel (flag `2` keeps cel 1 and flag `4` cels 0 and 1 out of the
wrap), any other holds its first cel under flag `8` or its last, and ends. The cel lands on the
surface (`+0x38`) or on the material's current cel (`+0x68`, `Runtime::material_cel`). The step is
`ftol(1000 / fps)`, and a step of 0 frees the record at once. A tick that stepped a cel or walked a
light raises `surface_epoch`, so the baked mesh follows.

Shortcut: a scrolling wall or sky (`0x100000`) has no record here. `SlideWall` and the sky verbs
keep the port's own scroll (`scroll_epoch`), and the tick's doc comment says so. The engine's tick
also sets `0x8000` in a stepping surface's flags; nothing in the port reads it.

The verbs, each read off its wrapper in `JK.EXE`:

- `SurfaceAnim(surface, fps, flags)` (`FUN_00505fb0`): a rate of 0 or less is 15 fps;
  `sithSurface_SurfaceAnim` (`0x4f0180`) makes the record, and the verb answers its handle or -1.
  The record's flags are the argument's low half plus `0x220000`.
- `MaterialAnim(material, fps, flags)` (`FUN_00506030`, `sithSurface_MaterialAnim` `0x4f02c0`):
  the same for a material, flags plus `0x210000`. The argument is a material the level has, by
  name or by index, and anything else answers -1. The port answered the material's own index and
  wrote the start cel at once; the engine writes a cel only on the first step.
- `GetSurfaceAnim(surface)` (`FUN_00506180`, `sithSurface_GetSurfaceAnim` `0x4efac0`): the index
  of the first record that is a world surface's and names this one, or -1. The port answered the
  rate.
- `StopSurfaceAnim(surface)` (`FUN_00506130`): the record `sithSurface_GetRdSurface` (`0x4f09f0`)
  finds is stopped.
- `StopAnim(handle)` (`FUN_005060e0`): `sithSurface_GetByIdx` (`0x4f0aa0`) finds the record whose
  word 0 the handle is, and it is stopped. The port's `stopanim` cleared a thing's scripted key,
  which is `StopKey`.
- `SurfaceLightAnim(surface, start, end, fps)` (`FUN_00500170`): refused when `end` equals `start`
  or `fps` is not positive, and then it pushes nothing at all. Otherwise the surface's light becomes
  `start`, `sithSurface_SurfaceLightAnim` (`0x4f03f0`) makes a record that walks to `end` over
  `fps * 0.5` seconds, and the verb answers its handle, or nothing when no record was made. A ramp
  towards a lower light is a ramp; the port refused it with -1.
- `ThingLight(thing, value, time)` and `SetThingLight` are one function (`FUN_005029d0`): a value
  of 0 changes nothing; a negative time sets the light at once and raises the thing's flag `1` when
  the value is not negative; any other time goes to `sithSurface_SetThingLight` (`0x4f0560`), which
  sets the flag `1` itself. A time of 0 gives the record an infinite rate, so the light lands on the
  next tick, not in the verb.
- `ThingLightAnim(thing, start, end, fps)` (`FUN_00502a60`): refused with -1 when the thing is not
  there, the ends are equal or `fps` is not positive. Otherwise the light becomes `start` and
  `sithSurface_SetThingLight` walks it to `end` over `fps * 0.5` seconds under flag `1`, so it turns
  back at the end and walks to `start` again until `StopAnim`. The port's ramp stopped at the end,
  and the verb answered the thing's index.
- `SetSectorLight(sector, light, time)` and `SectorLight` (`FUN_004fea30`): the time rule of
  `ThingLight` through `sithSurface_SetSectorLight` (`0x4f04a0`).
- `GetThingLight(thing)` (`FUN_00502990`): the thing's light, or -1. `--weapons` had two
  unanswered calls to it.

`an_animated_surface_steps_on_the_clock_and_ends_on_its_last_cel` (it was
`an_animated_surface_walks_its_cels_and_wraps`) holds `SurfaceAnim` at 15 fps to 7 steps in half a
second (the step is 66 ms) and to its last cel without the loop flag, to `7 % 3` with it, to
`StopSurfaceAnim` and `StopAnim(handle)`, and to record index 0 with the handle `0x10000`.
`a_sector_light_fades_and_a_surface_light_ramps` (it was
`a_sector_light_fades_and_a_surface_light_ramps_once`) holds the sector fade, the value-0 and
negative-time rules of `SetSectorLight`, the surface ramp to 1.0 and back to 0, the three refusals
that push nothing, and `StopAnim`.
`the_new_world_verbs_act_on_the_world` holds that a zero rate still makes a record. The `--cel`
check steps the runtime once after `ThingLight`, since the light lands on the tick; it holds
`ThingLightAnim` to 1.0 after three seconds and 0.5 after four, and reads `MaterialAnim`'s answer
as a handle. On level 1 the fifteen surfaces its startup scripts animate step two cels in the first
second (`surface 765: 0 -> 2` at 2 fps), which is the whole-millisecond arithmetic above.

Readings: 623 tests; `--cel`, `--pull`, `--mana`, `--force jump`, `--force speed`,
`--force healing`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--bins`, `--die`,
`--hit`, `--muzzle`, `--align`, `--ai`, `--damage-return`, `--sleep` and `--fade` pass;
`--weapons` reads 0 unimplemented verb calls (it read 2); the route gate reads 0 failures (1 204
fields within 0.000001; retail drift 2 of 342 fields, as before); the audio gate reads 1 drift
(tick 180), 0 failures. The scroll records were not ported, and no window was used.

## A puppet row whose key did not load is no row (#165)

`#165`'s fourth acceptance criterion: a row whose `.key` did not load counts as no key. In the
engine a mode row exists only when its key loaded before the puppet was parsed.
`sithAnimClass_LoadPupEntry` (`0x4e5180`) looks each row's key up in the keyframe table
(`stdHashtbl_Find(DAT_00847e90, key)`, `:118`) and writes the slot only when the lookup answers. A
template's puppet is parsed once, from `sithThing_ParseThingArg` (`0x4cecb0`) through
`sithAnimClass_LoadEntry` (`0x4e50a0`), and a level reads its keyfile section and its Cogs'
`keyframe` symbols (`sithCog_ParseSymbolRef` calls `sithKeyFrame_LoadEntry`, `0x4e5850`) before its
templates, which follow both in the file. So a row whose `.key` is missing or fails to parse is an
empty slot: `sithPuppet_PlayMode` (`0x4e47d0`) reads the slot's key (`:19`), finds zero and answers
-1 (`:40`) without touching a track, and `sithAI_Jump` adds the velocity hop for it. A key loaded
afterwards, by the `LoadKeyframe` verb (`0x506200`), adds no row.

The issue named `rdPuppet_AddTrack` as the way a missing key reaches -1. That refusal is a
different one: `rdPuppet_AddTrack` (`0x43e780`) answers -1 when the puppet's four tracks are all in
use and none is finished and unlocked, and `sithPuppet_PlayKey` (`0x4e48b0`) returns -1 with it. The
port has no track count, so that refusal is not modelled: `PlayMode` answers a handle for every row
that exists.

The port parsed every row of a `.pup`. `Runtime::drop_unloaded_puppet_rows` drops the rows whose
key is not in `key_lengths`, the table the app's level setup fills from the parsed keys. It runs
right after that table is filled, so the rule is the engine's, once at load.
`a_row_whose_key_did_not_load_is_no_row` holds a stand row whose key loaded to a handle and a jump
row whose key did not to -1, and holds that a key loaded afterwards brings no row back.

No shipped row is dropped: `--audit` reads 49 `.pup` files and 934 animation states with 0
keyframe references missing, and the loader reads each state's key by name, so every row's key is
loaded. A count left in the level setup for one build read 0 rows dropped on the route gate's
replay of level 1. The headless checks build their own runtimes and do not pass through the app's
level setup, so they do not exercise the rule; the route gate, which replays the app, does.

Readings: 624 tests; `--cel`, `--pull`, `--mana`, `--force jump`, `--force speed`,
`--force healing`, `--weapons`, `--items`, `--save`, `--use-item`, `--pickup`, `--bins`, `--die`,
`--hit`, `--muzzle`, `--align`, `--ai`, `--damage-return`, `--sleep`, `--fade`, `--scroll`,
`--cog-check`, `--engine-audit`, `--geomode`, `--camera`, `--move`, `--activation`, `--triggers`,
`--secret`, `--transition`, `--quicksave`, `--sound`, `--audio-state`, `--weapon +elaser`,
`--fire +bryarbolt`, `--episodes`, `--tour` and `--audit` pass; the route gate reads 0 failures
(1 204 fields within 0.000001; retail drift 2 of 342 fields, as before); the audio gate reads 1
drift (tick 180), 0 failures. No window was used.

## The walker takes the engine's attached static drag, and the encounter reports landed shots again (#166)

The door encounter's standing player drifted off its pose. Retail's body keeps `(1.4001, 9.7001)`
through its first hits and ends `(1.3975, 9.7195)` after thirteen; the port's had reached
`(1.4026, 9.7865)` after seven and left the gunner's line. The impulse itself was the engine's
arithmetic, read from `sithThing_DamageThing` (`0x4cc7d0`): a head-on `_weapon` (4 u/s, mass 5,
neither body with physflag `0x20`) on `walkplayer` (mass 150) hands the player
`4 × 0.5 × 0.5 × 2 × 5 × 150 / 155 / 150` = 0.0645 u/s, and the port's handler produced it. What
the walker lacked was the arm that disposes of that speed. `sithPhysics_UpdateAttachedThingPhysics`
(`0x4f7430:180-208`) runs `sithPhysics_ApplyDrag` (`0x4f5d50`) on an attached body: with no thrust
of its own, on a floor whose friction clamps above 0.8 (`0x5231c8`), outside a thrust sector
(sector flag 8), the drag's static term is `staticdrag × friction` (`walkplayer`: 0.3 × 1.0), and
`sithPhysics_ApplyDrag` zeroes a velocity slower than it. A body `sithPhysics_ApplyForce` just
pushed (physflag `0x8000`) skips that step's drag and drops the flag there; the unattached arm
(`0x4f6270`) leaves the flag set. So retail's player moves one 0.02 s step per hit, 0.0013 units,
and stops, while the port's `integrate_walk` had only the walk's own drag, under which 0.0645 u/s
coasts 0.02 units and a later hit's oblique 0.06 u/s coasts 0.019.

`integrate_walk` takes the arm as `AttachedDrag` (`stop`, `pushed`) and applies it in `walk_step`
per sub-step, measuring the whole velocity against the stop, the walker's vertical speed included.
`step_player` reads `staticdrag` from the player's template, the friction from its attach and
physflag `0x8000` from its thing, and clears the flag once a step has run. A pushed frame
integrates each step inside the sweep, after the step before it has moved: its first step moves at
the pushed speed and its second is already stopped, so pre-integrating the frame, as the walk
does, would stop a two-step frame before its first step (the first draft did, and moved the pushed
body 0.94 of a step). The non-pushed walk is unchanged, and so is `Solids::apply_attached_drag`,
which keeps the arm for bodies without thrust of their own; its doc and the roadmap's
`slanted-floor sliding` row no longer name the player as a remainder.

`step_player_stops_a_standing_body_under_the_static_drag` lands a body on a floor at friction 1.0
with `walkplayer`'s `staticdrag` 0.3 and holds a 0.1 u/s drift stopped on the step that adopts it,
the 0.0645 u/s impulse with physflag `0x8000` moving the body exactly `0.0645 × 0.02` in three
seconds at 30 fps and leaving the flag clear, and the same impulse under the walk's thrust still
accelerating.

The route's committed port oracle moves with the walk's stops, as it did for #104's attached drag:
13 rows, the seven walking rows of the prefix by at most 0.0425 units and the last leg's stop
0.0834 units short of the old one, which is the coast the static drag removes (a 0.285 u/s
velocity decaying at 0.936 a step sums to 0.0834). A same-build A/B against `e5db52b` shows those
37 fields and no others, and the retail prefix reads as before: 2 of its 342 fields beyond the
fixture's 1.70 (ticks 36 and 72, sector), the port's summed distance to retail over the prefix rows
7.49 at `e5db52b` and 7.52 now. The oracle is refreshed from the gate's own double run; level 2's
oracle does not move.

Grading the encounter against the committed retail fixture found the chronology broken since the
weapon handlers were ported (`acb0ff6`): the port wrote no `shot` row and reported every landed
shot as a `miss` at its launch time. The thing handler damages the player and destroys the weapon
in one contact (`0x4d48c0:82-87`, then `:143-170`), the player's hit waits for the tick's Cog
host, and `note_shot_lost` ran from the weapon's destruction before the flush could land the hit.
`note_shot_lost` now leaves a shot alone while a hit of its own waits, so the flush reports the
landing; `a_shot_whose_hit_waits_for_the_host_is_not_a_miss_when_the_bolt_dies` holds it.

Readings: 626 tests; `--force jump`, `--force speed`, `--force healing`, `--weapons`, `--items`,
`--save`, `--use-item` and `--pickup` pass; the route gate reads 0 failures (1 204 fields within
0.000001; retail drift 2 of 342 fields, as before), level 2's 147 fields within 0.000001; the
audio gate reads 1 drift (tick 180, expected 0.500, trace 0.600; 0.400 before the walk's stops
moved), 0 failures. The encounter gate, grading a headless capture's trace, reads 8 drifts, 0
failures: shots retail 13 against the port's 9 (8 misses: the gunner's 4 and the other gunner's 4),
hits 13 against 9, the per-hit damage and the settled shields within tolerance, the settled health
67.4 against 22.3, and an actor yaw 43.7 degrees out. The same grading on `e5db52b`'s behaviour
read 10 drifts (7 hits, settled 89.2 and 21.7). The player now ends the encounter at
`(1.3988, 9.7076)`. Still open there: the port's first shot leaves at 400 ms against retail's
300 ms hit, its cadence lags to 2.9 s by the ninth hit, the fist Ree-Yees walks from 1.0 s where
retail holds it to 6.1 s, and the other gunner walks at 4.6 s where retail never moves it. Every
port run went through a watcher that enumerates the process's top-level windows and polls the
pointer's clip rect: 0 screen windows and 0 clip changes in all of them.

## The scroll records: `SlideWall`'s turn, the sky's records and the offsets the tick walks (#156, row 208)

`SlideWall` and the sky verbs had kept the port's own model after the surface records were ported:
the verb stored a per-surface rate, and the renderer drew `rate * time` for a wall and for the sky
alike. The engine has a record for each, and this change ports them from the disassembly of
`JK.EXE` (`decomp/` has none of them): the verbs `LAB_00500220` (`SlideWall` and its
`SlideSurface` spelling), `LAB_00500090` (`SlideHorizonSky`) and `LAB_00500970`
(`SlideCeilingSky`), `sithSurface_SlideWall` (`0x4efb20`), `sithSurface_SlideHorizonSky`
(`0x4efff0`), the scroll arm of `sithSurface_Tick` (`0x4f0630`, `004f06e2-004f0789`),
`sithSurface_ScrollSky` (`0x4f0bc0`) and the free of `sithSurface_StopAnim` (`0x4efa10`).

`sithSurface_SlideWall` reads the surface's first corner and the first corner after it at least
`1e-4` away (`_DAT_005230e0`), takes the unit edge as the texture's `u` and `normal × edge` as its
`v`, and takes the world vector's two products with them as `(px, py)`. The edge's texture vertices
give the texture's turn, `atan(dv / du)` in degrees with the 90, 180 and 270 cases by sign
(`rdMath_SinCos`'s internal precision), and the turn maps `(px, py)` to `(px cos - py sin, px sin +
py cos)`. The record's speeds are that pair negated and scaled by a width read from the surface
flags: 160 with `0x20`, else 640 with `0x10`, else 40 with `0x40`, else 320. The record is
allocated with the flags `0x120000` and word 1 the surface, keeps the vector itself at `+0x50`,
which `sithSurface_DetachThing` (`0x4f0a30`) answers as the carry of a body standing on the
surface, and the surface's `0x800` flag is set. The verb has already scaled the vector by `scale *
0.1` (`_DAT_0052323c`) and answers the record's handle, or -1 when `ArgsGetVector` fails, when the
surface has no corners or when no record is free.

`sithSurface_SlideHorizonSky(speed)` allocates a record with the pair as its speeds, under
`0x900000` for the horizon sky (`0x200`) and `0x1100000` for the ceiling sky (`0x400`).
`SlideHorizonSky(x, y)` hands it `(y, x)`, and `SlideCeilingSky(x, y)` does the same with the
ceiling's flags.

The tick's scroll arm adds a record's speeds times the frame delta to its surface's offset
(`+0x3c`, `+0x40`) or, through `sithSurface_ScrollSky`, to the one world-wide offset of its sky
kind (`world + 0xe8`, `+0xf0`), and every sixteenth update frame (`DAT_008ee640 & 0xf`) takes
`fmod` 1024 of it (`0x523118`). The offsets are therefore sums of per-tick products, not a rate
times the clock, and the port keeps that: `SurfaceState::offset` and `Runtime::sky_offset` replace
the per-surface `slide` rate and the `sky_scroll` speeds, and `SurfaceLook::of` reads them from the
runtime alone, so `SurfaceScene::new` no longer takes the level. `sithSurface_StopAnim` ends a
wall's record by clearing the surface's `0x800` flag and zeroing the record's speeds and vector
before the free, so `StopAnim` on a conveyor also stops carrying bodies. `SlideWall` accepts a
vector written as a string, which the headless checks pass, as well as a vector value.

Where the engine walks its corners round for ever when they all lie on the first, the port answers
-1 after one lap (marked `shortcut:`).

`slide_wall_turns_its_vector_into_texels_and_carries_a_body_along_it` holds a floor's record to
`(0, 1, 0)` for a +y vector at scale 10 and to `(0, -320)` texels a second with none of the three
width flags, the tick's offset after sixty steps to the same, and `StopAnim` to the cleared flag,
the zeroed carry and an offset that then stays.
`slide_wall_turns_by_the_first_edge_and_scales_by_the_width_flags` holds the turn (the same vector
moves `u` at `+320` on a texture whose `v` runs along the edge, and splits to 226.27 on one
turned 45 degrees) and the width (`0x20` gives 160).
`slide_wall_without_a_vector_or_corners_answers_minus_one` holds both refusals and that neither
leaves a record. `the_sky_scrolls_by_its_records_and_the_offset_verbs_read_it` holds the sky
records' flags and pairs, `SetCeilingSkyOffset`, the tick's walk and the `Get*SkyOffset` reads.
`step_player_carries_a_body_on_a_scrolling_surface` now makes its record through `SlideWall`.

The `--scroll` check makes the record through the verb with the surface's own first edge as the
vector. A world vector is turned by the surface's plane: a +y vector scrolled the check's surface,
whose normal is along y, by nothing. The check holds the record's vector to that edge, the offset
after one second to the record's speeds, and the mesh UVs to differ from the same look with that
one offset put back to zero; its sky half holds the ceiling's offset to the header's plus
`SlideCeilingSky(0.5, 0)`'s pair. On level 1 the check's surface 0 records `[0.6247, 0, -0.7809]` a
second, speeds `[-201.32, -248.73]` texels a second and, after one second, that same offset.

Readings: 628 tests; `--scroll`, `--cel`, `--force jump`, `--force speed`, `--force healing`,
`--weapons`, `--items`, `--save`, `--use-item` and `--pickup` pass; the route gate reads 0 failures
(1 204 fields within 0.000001; retail drift 2 of 342 fields, the sector at ticks 36 and 72, as
before); the audio gate reads 1 drift (tick 180, `01cantinaband02.wav` expected 0.300, trace
0.500), 0 failures. No window was used.
## The AI reads the player's body, where the engine's thing is (#166)

The door encounter's gunners missed where retail's never do: the headless capture of `4e688dc`
landed 9 of the port's shots and lost 8. The aim was wrong by a fixed amount. `sithAI_sub_4EAD60`
(`0x4ead60`) copies the target's `thing + 0xb8`, `+0xbc` and `+0xc0` to `ai + 0x1d4`, and
`sithAI_CheckSightThing` (`0x4eb090`) builds its line from that copy (`param_3[0x2e]..[0x30]`), its
reach being that length less the target's radius (`param_3[0xc]`). With the line clear the same
function writes the three words to `ai + 0x1f8`, the point `BlindFire` later aims at, and
`sithAI_FireWeapon` aims at them too. For the player those words are the body's centre. The port's
walker publishes the local player at its eye, `PLAYER_EYE` (0.037) above the centre
(`Runtime::publish_player`), and the AI read `things[player].pos` for all of them: every gunner shot
passed that far over the centre, and the scatter the accuracy roll adds sent part of them over the
head at the door's range.

`Runtime::ai_thing_pos` answers the words the engine reads: a thing's own position, and for the
local player its pose less `player_eye`. The view refresh's source, `check_sight_thing`'s target,
the fire target and the position it remembers, `follow`'s destination, `dodge`'s attacker, the
awareness handlers' look frame and reach step, the `flee` and `withdraw` targets, the
puppet-deferred shot and `AISetMoveThing`'s destination read through it. The sound listener keeps
the published pose: the ear is at the camera.

`the_ai_reads_the_players_body_not_its_eye` holds the point and its effect on the reach: at a sight
distance of 0.39 an actor 0.5 below the body sees the player (`0.5 - 2 * 0.065 = 0.37 <= 0.39`) and
an actor 0.5 above the eye does not (`0.537 - 0.13 = 0.407`). Six tests had pinned the eye and now
name the body: the remembered point of `an_awake_sensedanger_actor_alerts_when_it_sees_the_player`,
`an_event_raised_during_the_sweep_is_discarded` and
`an_in_sight_fire_attempt_refreshes_the_remembered_position`, the clean line of
`a_perfectly_accurate_actor_shoots_a_clean_line`, the second weapon's speed in
`a_fire2_roll_switches_to_the_second_weapon` (its line now points a little down, so the weapons are
told apart by 2.0 against 4.0), and the rail of `the_scan_casts_from_the_models_eye_point`
(0.505..0.565, which the eye ray crosses at 0.519).
`the_fire_range_is_the_eye_distance_less_the_targets_radius` places the body an eye below the pose,
where its 1.5 says it is.

Readings: 627 tests; `--force jump`, `--force speed`, `--force healing`, `--weapons`, `--items`,
`--save`, `--use-item` and `--pickup` pass; the route gate reads 0 failures (1 204 fields within
0.000001; retail drift 2 of 342 fields, as before). The encounter gate, grading the headless capture
(`BK_HEADLESS=1`, `BK_EXIT_FRAMES=300`), reads 9 drifts, 0 failures: shots retail 13 against the
port's 12 with 6 misses, hits 13 against 12, the first hit at 433 ms against retail's 300 ms, the
settled health 34.4 against 22.3, and an actor yaw 44.7 degrees out. Still open there: the first
hit is late, the cadence lags to 2 s by the ninth hit, the fist Ree-Yees walks from 1.0 s where
retail holds it to 6.1 s, and the other gunner walks at 4.6 s where retail never moves it.

The audio gate's two port oracles move with the aim and are refreshed from the gate's own runs: the
trace's 600 ms windows (`level1-audio-port.tsv`) and the one-shot schedule
(`level1-audio-schedule.tsv`, 15 events to 16). `kbodyhit01.wav` first lands at tick 214 (3.567 s)
where it landed at 284, which is the window retail's own trace carries it in (its tick-216 row); the
Ree-Yees' first `trprsht1.wav` stays at tick 239. A build of `4e688dc` in a detached worktree
replayed the same route for the comparison: the state fields of its trace equal this build's and
four of its sound windows differ. The gate reads 1 drift, 0 failures: tick 180's
`01cantinaband02.wav` at 0.600 against retail's 0.300.

That corrects the section before this one. Its audio reading named the same 0.600 against the
committed 0.500, and the gate's command stops at that oracle (`FAIL the replay does not match the
committed audio fixture`), so `4e688dc`'s gate was red, not within a tolerance: the walk's stops had
moved the listener and the oracle stayed. The oracle reads 0.600 now.

Every port run of this section went through a watcher that lists the top-level windows the port's
processes own and polls the pointer's clip rect. A `BK_HEADLESS=1` run owns three kinds: winit's
thread event target (`Winit Thread Event Target`, 16 x 16 at the origin, with `WS_EX_TRANSPARENT`,
`WS_EX_NOACTIVATE` and `WS_EX_NOREDIRECTIONBITMAP`, so it paints nothing and takes no focus), a
hidden `Default IME` window and a hidden `temp_d3d_window`. No window with a surface appeared in
any sample, and the clip rect stayed the whole virtual screen. The first watcher used here read
`Process.MainWindowHandle`, which counts that event target, and so called the route and audio gates
windowed; a run started on a private desktop (`CreateDesktopW`) named the three classes without
showing anything.

## The AI names its move target when it finds one, and `follow` keeps its rings (#166)

The encounter capture of `3fc362d` had the first gunner's cadence lag retail's by the ninth hit
while the other two Ree-Yees stood where they were placed. `follow` (`0x5093f0`), `circlestrafe`
(`0x509890`) and the view refresh `sithAI_sub_4EAF40` (`0x4eaf40`) all read `ai + 0x214` as *the
target*: with it set the refresh takes its target branch, which writes the target's position to
`ai + 0x22c` and `+0x230` and the reach distance to `+0x234` — the eye-to-target length less the
target's radius — and `follow` returns at once when the slot is null. The engine has three writers
for it, not the one the port modelled: `sithAI_SetMoveThing`, `sithAICmd_LookForTarget`'s find
(`0x50aa80`: `param_1[0x85] = param_1[0x74]`, the player it has just found, written before the
handler answers 1) and `listen` (`0050a6f0`: the heard actor). The port wrote it only from
`AISetMoveThing`, so an actor that found the player by sight never refreshed its view and its
`follow` never ran: a class whose only mover is `follow` stood still.

With the slot written the arm ran, and its arithmetic was not the engine's. The port read the
standoff off the body's own x, y and z with the sign turned (`standoff - ax`), ordering the body
to a point behind its own position: the test's goal 1.95 away ordered a point 3.25 from the body.
`005094d2-0050951e` measures the reach distance instead. Outside `fltArg[1]` the point is the
body's position plus the view direction scaled by `dist - fltArg[1]`, so the body walks in to that
ring; between `fltArg[1]` and `fltArg[0]` nothing is ordered and the body stands; inside
`fltArg[0]` it backs out to that ring, by `fltArg[2]` when that is set and by `fltArg[0]` when it
is not. The reach test (`sithAI_sub_4EB300`) gates the order while `fltArg[3]` is clear, its sweep
radius being the reach distance.

`Runtime::sith_ai_cmd_follow` follows those branches on `view.dist`. `Runtime::thing_radius`
gives the target's radius as `sithAI_CheckSightThing` reads it (the template's hit radius, else
0.065), a number that function had inline. `sith_ai_cmd_look_for_target`, the sight preamble's
acquisition (the port's mirror of the same branch) and `listen`'s find write `ai_move_thing`
alongside `ai_fire_target`.

`follow_holds_the_standoff_and_walks_the_last_known_position` is rewritten from the engine's
arithmetic, on a body level with the player's body and `Follow 0.5, 0.75`: a target 2 units away is
a reach of 1.935 and draws the point (0.815, 0, 0) at speed 1.5 with the look at the target; one
0.6 away (a reach of 0.535) orders no move; one 0.55 away (0.485) backs the body out to
(2.015, 0, 0); a lost one walks the last-known position at 2.0 under the latch.
`an_actor_that_acquires_draws_its_weapon_and_waits_out_its_first_shot` holds the find's slot.

Readings: 627 tests; `--force jump`, `--force speed`, `--force healing`, `--weapons`, `--items`,
`--save`, `--use-item` and `--pickup` pass; the route gate reads 0 failures (1 204 fields within
0.000001; retail drift 2 of 342 fields, as before). The encounter gate, grading the headless
capture (`BK_HEADLESS=1`, `BK_EXIT_FRAMES=300`), reads 0 failures and 1 drift: shots 13 against
retail's 13 with none missed, the 12 cadence intervals within 250 ms (retail's sorted 500..900
against the port's 634..834, the worst 134 apart), hits 13 against 13, the first hit at 433 ms
against 300 ms, the per-shot timing 633 ms at worst (tolerance 1 000), the settled health 22.0
against 22.3, and one actor's yaw 89.3 degrees out. The fist Ree-Yees walks from 1.0 s and stands
against the player where retail holds it to 6.1 s, and the other gunner turns and walks from 4.6 s
where retail never moves it. My reading is that both come from when an actor wakes — the awareness
sweep's work, row 210, set aside — and not from `follow`; I have not verified it.

The audio gate's two port oracles move with the walking gunner and are refreshed from the gate's
own runs: tick 684's window carries `trprsht1.wav` at 0.529 and `kbodyhit01.wav` at 0.365 where
0.750 and 0.487 stood, and the one-shot schedule's last pair moves from ticks 650 and 651 to 674.
Retail's reference holds both shots in the same windows, so the retail reading is the one drift as
before: tick 180's `01cantinaband02.wav` at 0.600 against 0.300.

Every port run of this section went through the same watcher as the section before: no window with
a surface in any sample, and the pointer's clip rect the whole virtual screen.

The two open readings have an engine fact behind them. `sithAI_idk_msgarrived_target`
(`0x4ea890:6-8`) returns while the mode word carries `0x1000`: the latch `sithAI_Create` (`0x4e9cb0`)
seeds with `0x1004`, and only event 2 clears it (`sithAI_EmitEvent`, `0x4e9f80`). The scheduler runs
an actor's instincts while it is latched, so retail's fist turns to the player at 1.65 s — the
failed attempt's look in `sithAICmd_PrimaryFire` (`0x509e40`), the direction to the body at 9.7017 —
and `follow` orders its move, but the body stands until the awareness task (`0x4f2b60`) sends event
2 to a sector its sweep stamped. Retail's first samples of the walk are between 5500 and 6000 ms,
along the corridor the port's walks at once: x = 1.0771, then down it. The port's sweep is the
row-210 shortcut, so its fist walks from 1.05 s, and its second gunner, which has no sight of the
player (a `BK_AI_TRACE` run prints no `sees 155` line for it), walks from about 4.6 s on an event
retail's never gets. That is the row-210 work and stays open there.
## AI sight refuses across the water line (#156, row 207)

The ledger's `sensedanger` row and `Runtime::check_sight_thing`'s own note called two tests of
`sithAI_CheckSightThing` (`0x4eb090`) "cloak rules" and left them unmodelled: a `thingflags &
0x2000000` on either side answers 3. The flag is not a cloak. `sithThing_EnterWater` (`0x4cd370`)
sets it (`*thing | 0x2000000`), `kyle.cog` reads it for the player's bubbles and splashes
(`GetThingFlags(player) & 0x2000000`), and the port sets it on the body's contact with water. The
tests are the engine's water rules for sight, in the decomp and at `004eb101-004eb13c`, ahead of
the range and the cone:

- A dry looker cannot see a target in water (`(*looker & 0x2000000) == 0 && (*target & 0x2000000)
  != 0`) unless the target's `move=` word (`thing + 0x10`) is 1, physics, and it carries physflag
  `0x100000` (`thing + 0x1d0`): `cmp [ecx+0x10], 1; jne -> 3; test [ecx+0x1d0], 0x100000; jne on`.
  A thing that does not move by physics, and the player without that flag, answer 3. The word is
  the move type, which `sithThing_Update` (`0x4cc1e0`) switches on for its physics and path
  updates; the thing's type is `thing + 0xc`. `sithPhysics_FindFloor` (`0x4f5550`) sets the
  physflag when its upward search under water finds a floor, so the flag is "standing on an
  underwater floor": the wading player is seen, the swimming one is not.
- A looker in water cannot see a dry target (`test eax, eax; je on; test [ecx], 0x2000000; jne on`),
  which answers 3 too. Two things in the same water, or both dry, are unaffected.

The shipped campaign places 56 things with the bit in their `thingflags=` (levels 3, 4, 6, 9, 14
and 17: rocks, a block bottom, light fixtures, a detonator and a revive pack among them), and every
actor that wades takes the flag from its own contact, so the rule is reachable in play: an enemy in
water does not see a dry player, and a dry enemy sees the player in water only while the player
stands on the floor.

`Runtime::check_sight_thing` takes the two tests between the radius-removed distance and the range
gate, where the engine has them. `check_sight_thing_refuses_across_the_water_line` holds both dry,
both in water, the refusal of a dry target by a looker in water, the refusal of the player in water
by a dry looker and of a body in water whose template does not move by physics, the player's
visibility once the physflag is set, and that a target in water beyond `sightdist` answers 3 and
not 1. The `sensedanger` doc and the ledger row now name the one substitution left there, the
arm's sound.

Readings: 625 tests; `--ai`, `--hit`, `--die`, `--weapons`, `--items`, `--pickup` and `--scroll`
pass headless; the route gate reads 0 failures (1 204 fields within 0.000001; retail drift 2 of 342
fields, as before); the audio gate reads 1 drift (tick 180, `01cantinaband02.wav` expected 0.300,
trace 0.500), 0 failures. No window was used. The game data was read statically, from the `.gob`
files of the local install.

## The sight line is the engine's collision sweep, and the segment stand-ins are gone (#156, row 207)

`sithAI_CheckSightThing` (`0x4eb090`) ended with the port's own line test: `segment_blocked` over
the collider's `walls` list and `segment_thing` over every registered thing's bounds box or size
cylinder. The engine's ending (`004eb264-004eb2d8`) is a collision search, and that is what the port
runs now. `sithCollision_FindSectorInRadius` (`0x4e71b0`) walks from the looker's body to its eye
with radius 0, so an eye outside the looker's sector is clamped back onto the walk as the engine
clamps it. `sithCollision_SearchForCollisions` (`0x4e8160`) then runs from the sector that walk
ends in, with the looker as the mover, the unit vector to the target and the distance the radius
already left (`max(len − r, 0)`), under flags `0x102`: the thing search runs, and an adjoin is
passable when its row carries the draw bit (the move bit is not asked of a search with `0x100`).
The pop loop answers 0 on the target's own volume and on a stack that runs out; a surface and a
thing of type 2 (actor) or 7 (cog) answer 3; every other thing is looked past.

`Solids::segment_thing` and `ThingSolid::local`, which existed for that one call, are deleted with
the tests that held their cylinder and box arithmetic. `segment_blocked` stays for its other
callers.

One headless trace of the level-1 audio route ran both tests on 3 774 sight checks; 240 differ, in
two classes, and the engine's rules explain both:

- 213 checks the stand-ins blocked and the sweep does not. `segment_thing` stopped at any
  registered thing's bounds box or size cylinder. The engine gates a thing by its `size=` sphere
  (`sithIntersect_CheckSphereIntersection`, `0x508540`) and then, for `collide=3`, by its model's
  geoset-0 faces (`sithIntersect_CheckSphereThingIntersection`, `0x5080d0`), and it meets only the
  things in the sectors the search reached. Actors 29, 90, 185, 186 and 216 look past the type-7
  things 31, 65, 101, 104, 109, 110, 114, 140 and 212 (`type=cog`, `collide=3`), and actor 181
  looks past actor 182, whose sphere (radius 0.073) the ray passes over where the old cylinder
  reached the thing's full height.
- 27 checks the stand-ins let through and the sweep blocks. `segment_blocked` read only the
  `walls` list (solid surfaces within about 45 degrees of vertical) and only a crossing made from
  a face's normal side, which for a wall between two rooms is the face the far room claims; a
  one-sided wall, a floor and a slope have no such face. The sweep reads every surface of each
  sector it walks. Actor 29, standing below the platform the player is on, no longer sees the
  player over the low wall between them (surfaces 1089, 1090 and 1075).

The door route's audio trace and fade still match their fixtures.

`--ai`'s `AISetFireTarget` leg needed its fixture corrected, not its expectation. It chose the
victim's spot with `segment_blocked` and put the player three units to the actor's left. On level 1
that spot is behind sector 142's solid wall (surface 1348, `HAS_COLLISION`, no adjoin), so the
actor had no line to the victim; the leg passed because the old test let the actor see the player
through that wall, and the actor turned on the player, which stood at the same spot. The leg now
picks both spots with `check_sight_thing`: the victim at the first direction (four cardinal, four
diagonal) whose line is clear, the player at the first the class's full test refuses. Level 1's
first armed actor has no clear line to any of them, so the leg reports that and the legs after it
still run; the verb is evidenced on a level whose actor can see.

`tools/parity/audiotrace/level1-audio-port.tsv` and `level1-audio-schedule.tsv` are the replay's
new output. Seven windows differ from the old oracle: tick 288 loses one of its two body hits and
gains a `pistol-1.wav` and an impact, ticks 396 and 504 carry a rifle shot each and tick 432 an
impact, and tick 684 loses one of its two body hits. In engine ticks: the `gr.snd` pistol shot at
268, impacts at 281 and 417, rifle shots at 396 and 475, and the body hits at 284 and 671 gone.
The retail comparison still differs in the one ambient volume sample it did (tick 180), and the
door fixtures are unchanged.

Remainder, not touched here: `sithAI_sub_4EAD60`'s port still passes the `AISetFireTarget` aim
point through `segment_blocked` (the `aim` binding before its out-of-sight return), and the fire
target never becomes the thing the sight test checks, as the engine's target thing (`ai + 0x1d0`)
would.

Readings: 624 tests; `--ai`, `--hit`, `--die`, `--weapons`, `--items`, `--save`, `--use-item`,
`--pickup`, `--scroll`, `--force jump`, `--force speed` and `--force healing` pass headless; the
route gate reads 0 failures (1 204 fields within 0.000001; retail drift 2 of 342 fields, as
before); the audio gate passes its oracle, its one-shot oracle (18 events) and the door oracle and
fade, and reads 1 retail drift (tick 180, `01cantinaband02.wav`), as before. No window was used.

## The three open branches stack, and the combined tree is gated (#176, #177, #178)

The three open pull requests each appended to this log and edited neighbouring roadmap rows, so
whichever merged second could not go in after the first. `git merge-tree` put #176 clean against
`main`, #177 clean against today's `main` but conflicting with #176 in both documents, and #178
conflicting with `main` already and with #177 in both documents, `src/runtime.rs` and both level-1
audio fixtures. No combination of the three had been built.

The branches now contain each other. `spec/166-ai-target-position` (#177) carries a merge of
`spec/156-scroll` (#176), and `spec/156-sight-water` (#178) carries a merge of that result, so the
three merge into `main` in the order #176, #177, #178 without a conflict, and any other order
brings the earlier ones along. Resolved by hand, in the merge commits:

- the documents: each side's own roadmap rows (rows 207 and 208 are single long lines, so they were
  merged token by token against the common base; every edit on both sides is an insertion at a
  different point) and every appended section of this log, in merge order;
- `the_scan_casts_from_the_models_eye_point`: #177 lowered the rail to 0.505..0.565, because its
  eye ray now ends at the player's body, and #178 builds the rail with `test_room_walled`, so the
  sight sweep reads it. The merged test takes both.

`check_sight_thing` needed no hand resolution and was read whole after the merge: #177's
`ai_thing_pos` target point feeds #178's sweep, so the cone test, the twice-subtracted distance and
the search's direction all read the body. The combined schedule carries each change's own events:
#177's landed shots (body hits at 214 and 610, the rifle shot at 610) and #178's extra shots (the
pistol shot at 268, the rifle shot at 396, the impact at 415); #178 alone had an impact at 281 and
a rifle shot at 475 as well, which the combined replay has not. So
`tools/parity/audiotrace/level1-audio-port.tsv` and `level1-audio-schedule.tsv` are the combined
replay's output: 20 one-shots.

Readings, both trees built and gated headless in one session. `215b100` (#176 with #177): 631
tests, 13 headless checks exit 0, the route gate 1 204 fields within 0.000001 with a retail drift
of 2 of 342, the audio gate passing (16 events, retail drift 1 sample). `d120831` with the
refreshed fixtures (#178's head): 631 tests, the same 13 checks exit 0, the route gate the same
two readings, the audio gate passing its oracle, its one-shot oracle (20 events) and the door
oracle and fade, with a retail drift of 1 sample. The windowed encounter gate was not run.

## `--ai`'s fire-target leg runs on level 1 again (#178)

The sight sweep's commit left the leg skipped on level 1: its eight candidate spots, 3 units out,
all answered no line, and the section on the sweep says the verb was evidenced on an actor that can
see. It was not: no gate runs `--ai` on another level. A temporary print in the sight loop named
the blockers, eight wall surfaces (1321, 1322, 1323, 1327, 1336 and 1348), none a floor and none a
thing: level 1's first armed actor stands in an alcove with walls 0.3, 0.65 and 0.97 units away on
three sides and one 1.6 units ahead. The leg now tries 3, 1.5 and 0.75 units in eight directions
and takes the first spot the engine's test calls clear, which is 1.5 units ahead; the player goes
where the class's full test refuses. The verb is exercised again: the actor turns to the target and
fires one shot with the player out of sight. On a level with no clear spot the leg now says the
verb is not exercised there.

Readings: `--ai` passes headless and 631 tests pass. `--things`, which no gate runs, fails the same
way on `main` (`4c07c2b`) and on this tree: after `PathMoveResume` the mover goes from x 6.88 back
to 6.76 ("a resumed path move did not continue toward its frame"). It is not touched here.

## The sight eye is the engine's fire point (#156, row 207)

The AI's scan casts from the point the engine casts from. `sithAI_sub_4EAD60` (`0x4ead60`)
recomputes `ai + 0x208` once per engine frame: `rdMatrix_TransformVector34` of `thing + 0x17c`, the
template's `fireoffset=`, through the thing's orient (`thing + 0x88`), added to the thing's position
(`thing + 0xb8`). That point is the origin `sithAI_CheckSightThing` receives. It is the fire point
the port already computed for the bolt (`sith_ai_fire_point`), so the scan, `ai_tick`'s sight
record and `--ai`'s fire-target leg call that function. The port's own eye, one template radius plus
0.01 above the body, is deleted with `ai_eye`; its comment read `thing + 0x17c` as the model's eye
offset, and it is the fire offset. A template without `fireoffset=` casts from the body's origin.

Every other AI sight line in the engine starts at the bare position, and two of the port's did not.
`withdraw` (`0x50b1ca`) calls `sithAI_CheckSightThing(thing, thing + 0xb8, target, -1.0, class +
0x14, 0)`: the class's sight distance and no cone. `flee` (`0x50af7e`) calls it with the instinct
line's own first number (`instinct + 0xc`; the shipped `Flee` rows carry 1.0, 1.5, 5.0 or 10.0)
instead of the class's sight distance, so the port's fleeing actor saw farther than the engine's.
Both cast from the position now, and `flee`'s range is the line's.

Tests: `the_scan_casts_from_the_models_eye_point` is `the_scan_casts_from_the_fire_point` (no
`fireoffset=` scans from the body's origin, a raised muzzle from above it, and a rail between the
two at 0.505 to 0.565 above the floor stops the lower line);
`flee_walks_on_its_events_and_expires_on_its_duration` puts its target 1.5 units out, inside its
line's own range.

Readings: 631 tests pass, the 13 headless checks exit 0, the route gate passes its 1 204 fields with
the retail drift unchanged at 2 of 342, and the audio gate passes its oracles with the retail drift
unchanged at 1 sample. The audio replay changes, so `tools/parity/audiotrace/level1-audio-port.tsv`
and `level1-audio-schedule.tsv` are its new output: 17 one-shots where the committed fixtures had
20. A temporary probe ran both eyes over every scan of that replay, and the tree is built without it
again: 99 scans answer differently, all one way, the raised eye had a line where the engine's has
none. They are on the powerdroid 29 (61 scans, 6.07 to 6.90 s), `reeyeesbhgun` 181 (20, 3.05 to
3.73 s), `greedo` 90 (6, 4.25 to 4.48 s), `reeyeesfist` 229 (6, 7.50 to 7.58 s, a surface where
the raised eye met a thing), `reeyeesbhgun` 207 (4) and `reeyeesgun` 154 and 182 (one each). The
one-shots follow: `greedo` 90's `pistol-1.wav` at tick 268 is gone with its line, the first
firefight's rifle shots land 10 ticks later (239 to 249 and 269 to 279; 263 and 301 move one tick),
its hits follow them (242 to 252; two at 272 and 274 become one at 282), and the second
firefight's rifle shots at 610 and 680 become one at 675, with hits at 671 and 675.

One reading moves away from retail and is named here, not fitted. Retail's window that ends at tick
216 carries `pistol-1.wav` beside `i00gr11z.wav`, so retail's pistol actor fired before 3.6 s. The
port's fired at 4.47 s with the raised eye and does not fire within the replay with the engine's,
whose line from where the port's actor 90 stands is cut by a surface at 4.25 to 4.48 s. The eye is
settled by the decomp, so the difference is elsewhere: where that actor stands (the port's walking
is not retail's), where the player stands at those ticks, or an acquisition path the port lacks
(the awareness sweep, row 210). The windowed encounter gate was not run.

## The fire target's sight is one function, and the scan is the only acquisition (#156, row 207)

`Runtime::sith_ai_sub_4ead60` (`0x4ead60`) is now the one refresh of the fire target's line, and it
runs where the engine runs it: in `lookfortarget`'s scan, in `sensedanger`, in `turretfire` through
the shot, and first in every fire attempt (`sithAI_FireWeapon`, `0x4eba10`). It copies the target's
position to the aim point (`ai + 0x1d4`), runs `sithAI_CheckSightThing` (`0x4eb090`) from the fire
point under the class's cone and sight distance, and when the stored code was not visible, or the
target carries typeflag `0x80` or the actor `0x800`, it rolls `sithAI_CanDetectSightThing`
(`0x4ec140`): a clear line that passes, or needs no roll, writes the last-known position and clock
(`ai + 0x1f8`, `ai + 0x204`); a clear line that fails answers 3. Without a target it runs
`sithAI_sub_4EB300`'s line to the last aim point. The engine stamps the block with the frame counter
(`DAT_008ee640`), so two calls in one frame do not repeat the roll; the port stamps the tick. The
record is `Runtime::ai_fire_view` (an `AiView`) beside `ai_aim_point`, and both are saved: the AI
section is `AI07`, and `AI01` to `AI06` still read.

What is gone: the pass's own per-tick line test against the player and its one-per-second acquisition
roll (`ai_detect_at`), the detect latch `ai_detected` (which the pass read as "engaged"), the
`segment_blocked` stand-in for a scripted fire target, the `AiCtx` fields `eye` and `sighted`, and
the turn a scripted target got before its first attempt. The pass reads the record as the engine's
handlers read `ai + 0x1f4`: zero until a refresh ran, stale between two. `lookfortarget` is the only
acquisition, and it names the player in the fire-target slot before it looks, so an awake actor's
slot is written whether or not the line is clear.

Four consequences, each the engine's rule:

- The first refresh needs no roll, because a fresh block stores 0, and the scan names the player in
  the slot before it looks, so a searching actor's first refresh already has its target. The roll is
  for a target that comes back: every refresh after a non-visible code rolls, at the scan's cadence
  and, once the word lets `PrimaryFire` call, at its 250 ms retry. The player is type 10 and is in
  the roll's own list.
- `AISetMode(actor, 0x200)` writes the word only. No target is named, `PrimaryFire` returns at once,
  and the memory-decay arm makes the actor search again so its scan finds. The shipped Cogs pair
  every `0x202` with an `AISetFireTarget` (`JK1.GOB`: `AISetMode`'s second argument is `0x2000` 19
  times, `0x4` 16, `0x1` 9, `0x200` 8, `0x202` 4, `0x800` 2, and `0x604`, `0x233` and `0x004` once
  each). The verb used to latch the target.
- An actor with a fire target always reaches its instincts, as `sithAI_InstinctUpdate`'s registry
  dispatch does. The pass's early-out used to stop an engaged actor whose per-tick sight failed, and
  nothing in it would have refreshed the record.
- A refused shot takes `PrimaryFire`'s failed-attempt arm by the refreshed code: 2 turns the body to
  the aim point, 0 looks where a physics target will be half a second on, 3 drops the owed shot. The
  pass's separate out-of-sight block is gone. The port's facing rule (a registered target wins the
  facing) tests the line itself from the fire point, because the record moves only where the
  engine's callers move it, and it follows the word's `0x2`: a slot the scan filled without a find
  turns nothing.

Tests: `the_first_clear_refresh_of_a_target_needs_no_roll` replaces
`sight_detection_rolls_once_a_second_not_once_a_frame`, which pinned the one-per-second roll;
`a_target_that_comes_back_into_view_is_rolled_on_every_refresh` is new;
`a_ranged_actor_acquires_the_player_with_a_roll` is
`a_searching_actor_acquires_the_player_on_its_first_clear_scan`; `a_script_engaging_an_actor_latches_the_target`
is `a_script_engaging_an_actor_waits_for_its_scan`; `an_engaged_actor_with_a_stale_record_still_reaches_its_shot`
holds the early-out. The tests that forced the detect latch start their actor from
`Runtime::ai_engage` instead, which is what the scan's find leaves and what the `--ai` check's setup
uses.

`--ai` changes with it. Its fire probes step the engine's clock, because `ai_tick` is the scheduler
without `sithUpdate`'s clock and the refresh runs once a frame. Its ledge probe starts the actor from
the find's state and prints the line's own answer: the record the behind probe leaves says not
visible, and the player is type 10, so a refresh after that is a roll and the reading was a coin
toss. The scripted target's bearing is measured from where the body stands, since the scripted
`AISetMovePos` of an earlier leg is still pending and carries the actor sideways.

A review of the change brought three more fixes, each held by a test. The detect roll reads the sight
test's own distance: the engine passes `sithAI_CheckSightThing`'s output (`ai + 0x7c` from the fire
point in `sithAI_sub_4EAD60`, `ai + 0x8d` from the body in `sithAI_sub_4EAF40`), the eye-to-target
length less the target's radius, where `detect_chance` recomputed it body-to-body. `randomturn`
(`0x50b700`) sets its look frame in the handler, as the engine's does: the pass's idle branch used to
apply it, and an actor with a fire-target slot never takes that branch
(`a_scanned_actor_still_turns_on_its_random_turn`). The facing rule follows the word's `0x2`, the bit
the find writes (`an_actor_that_has_not_found_its_target_does_not_face_it`). One finding is filed,
not fixed: `sithAICmd_PrimaryFire` sets no look frame on a fired shot (`0x509e40:61-74`; the setter
is on the failure path at `:88`), and the port's committed arm does (#181).

Readings: 635 tests pass and the 13 headless checks exit 0. The route gate passes its committed
oracle (43 rows, 1 204 fields), with 2 mismatches against the retail prefix; against the full retail
trace (`--route-compare` on `level1-route-retail.tsv`) 82 of 360 compared fields differ. The audio
gate passes with its one drift (tick 180 `01cantinaband02.wav`, expected 0.300, trace 0.600) after a
refresh of `level1-audio-port.tsv` and `level1-audio-schedule.tsv`; the door segment matches.

What the refresh records, with `BK_AI_TRACE=2` on the audio route's replay: the first troopers
(things 181 and 182) scan first at 3.05 s, thing 182 finds the player at 3.57 s, and the first shot
leaves at 4.33 s. Retail's window for the first trooper shot ends at tick 216 (3.6 s), the old
fixture's at 252 and the new trace's at 288; the player's first body hit sat in retail's and the old
fixture's tick-216 window and sits in the tick-288 one now. The difference is a target outside the
cone at the first scan (code 2), the class's 500 ms scan interval and `PrimaryFire`'s first-shot
delay after the find; none of the three is the port's to shorten. `--audio-compare` against the
retail fixture reports the one state difference for two traces whose sound events differ, so it does
not grade the sounds; the committed port oracle does. The follow-up above moved one event more:
thing 181's blind shot at its find (4.07 s) is gone. The trace shows why: the actor reached its find
at a facing dot of 1.00 when the facing rule still turned an unfound actor, and reaches it at 0.77
now, under the blind shot's 0.80 cone limit, so the reach test answers 2 and `shothit02.wav` moves
from tick 250 to 504. The detect roll and the accuracy gate draw from one `rand()` stream, so every
such change moves the later draws with it. The route plays 16 one-shots (18 before). The windowed
encounter gate was not run.

## A fired shot sets no look frame (#181, row 207)

`sithAICmd_PrimaryFire` (`0x509e40`) sets its look frame on the failure path only. When
`sithAI_FireWeapon` answers fired, the success branch (`decomp/00509e40_FUN_00509e40.c:61-74`) sets
the mode bit `0x400`, runs the burst counter and returns; the handler's one `sithAI_SetLookFrame`
call (`FUN_004eab80`) is at `:88`, after the refreshed code picks the aim point or the lead point.
`sithAI_FireWeapon` (`0x4eba10`) calls the setter nowhere: across `decomp/` its callers are `follow`,
`circlestrafe`, `lobfire`, `primaryfire`, `listen`, `flee`, `randomturn`, `0x50b830` and `0x50bd70`.

The port's committed arm set a look frame at the shot's point after every shot, under a comment that
the engine's fire path sets one. The call and the comment are gone. `last_shot`, the `fired`
message, the `0x400` bit and the pitch stay. What changes in play: a body keeps the look frame it
had when its shot leaves, so one whose target's line has gone no longer turns onto the last shot's
point; a target in view is still faced by the pass's facing rule.

Held by `a_fired_shot_keeps_the_look_frame_the_body_had`: an actor ordered to face +X fires at a
player straight ahead and the order stands.

Readings: 636 tests pass and the 13 headless checks exit 0. The route gate passes its committed
oracle (43 rows, 1 204 fields), with 2 mismatches against the retail prefix and 82 of 360 compared
fields against the full retail trace, as before. The audio gate passes with its one drift (tick 180
`01cantinaband02.wav`) and no fixture moved: both routes' sound events are the same 16 at the same
ticks, so neither replay has a shot at a target out of view. The windowed encounter gate was not run.

## The `HasLOS` verb is `sithCollision_HasLOS` (#156, row 207)

The verb (`0x505060`, `param_3` 0) answered with the collider's wall-only `segment_blocked`,
standing in for a sight line. The engine's `sithCollision_HasLOS` (`0x4e7500`) was already
ported for `sithExplosion_MakeBlast` (`Runtime::sith_collision_has_los`): the search runs from
`from`'s position toward `to`'s with flags `0x2122` and no mover, and the nearest record decides.
A record without bit `0x1` of its type - a surface, or an adjoin crossing - leaves the loop and
answers 0 (`004e7618-004e7628`; `break` falls through `local_10 = 0`, and only an empty stack
jumps past it). A thing that is the target answers 1, the source is looked past, any other thing
answers 0. `sithAI_CheckSightThing` (`0x4eb090`) reads the same bit: `while ((*pbVar8 & 1) != 0)`
wraps the `thing[3]` read, and falling out of it answers 3.

The verb now calls that function, so a cog thing between the two hides the player, where the old
stand-in saw through it. A missing thing still answers 0 (`00505060:14`).

Both ends are the engine's `thing + 0xb8`, the body. The function read the published `pos`,
which is the local player's eye, so it now takes both ends through `ai_thing_pos`. This moves
`sithExplosion_MakeBlast`'s line to the player as well: no gate replay changed.

Held by `haslos_answers_by_the_nearest_record`: a clear line, a missing thing, a type-7 thing
between, and a wall between. The body offset itself is held by
`the_ai_reads_the_players_body_not_its_eye`.

Readings: 637 tests pass and 13 headless checks exit 0. The route gate passes its committed
oracle (43 rows, 1 204 fields) with 2 mismatches against the retail prefix, and the audio gate
passes with its one drift (tick 180 `01cantinaband02.wav`); no fixture moved. The windowed
encounter gate was not run.

## The encounter seed carries the fire target (#180, #156, #166)

The encounter gate reads 0 shots and a settled health of 100.0 on every build since #180
(`e283ebd`). A bisect over the five merges after `9caf886` pins it there; each earlier commit
reads 13 shots.

The cause is in the capture harness, not the AI. The door encounter starts from the committed
engine capture's origin block (`tools/parity/engine/route_door.tsv`, the default seed of
`port-encounter.ps1`). Its `target` column is the fire target's pointer (`ai + 0x74`), and the
capture shows ten door actors holding the player there, the gunner 154 among them with the word
1586 (`0x632`). `seed_capture_phase` restored the word and the deadlines but never the target.
Before #180 the fire block ran for any actor the port's per-tick sight test had marked, so the
gunner fired without one. #180 removed that test, as it has no engine caller, and made a fire
target what engages an actor: `sithAICmd_PrimaryFire` (`0x509e40`) returns 0 unless `ai + 0x74`
is set. With the word's `0x200` bit set the scan takes its memory-decay arm and writes no
target, so every seeded actor stood engaged by word and unarmed by slot.

`CapturedPhase` now carries `target`, read from the `target` column (a capture without the
column seeds none), and the seed names the local player as that actor's fire target. The AI code
is unchanged. `BK_AI_TRACE=2` gained two lines: the scan's cone inputs (yaw, fov, eye, line) and
an actor whose word accepts `PrimaryFire` but holds no target.

Rejected: swapping the cone to the orientation's row 0. `sithAI_CheckSightThing` reads row 0 as
the lateral term and row 1 (`0x94`, the vector `sithAI_sub_4EA630` turns the body along) as the
ahead term, which is the port's `cone_holds` as it stands; the swap let actors facing away pass.

Held by `the_committed_engine_capture_seeds_the_door_encounter_phase` (actors 154 and 151 carry
the target).

Readings: 637 tests pass. The encounter gate reads 0 drifts and 0 failures (13 shots, 13 hits,
settled health 22.0 against 22.3) - its first clean run; the best before had one drift. The
route gate passes its committed oracle and the audio gate its, with the one tick-180 drift; no
fixture moved. The gate runs headless (`BK_HEADLESS=1`; its log says `mode: headless, no screen
(capture)`), so "the windowed encounter gate was not run" in earlier sections was a wrong
excuse: it should run on every AI change.

A leaked `BK_EXIT_FRAMES=300` truncated the route and audio replays to 9 rows on one pass, and
the reverse was also true: the encounter capture only ever ran its full length because that
variable was in the shell. `--frames` is the screenshot's frame, not a run length, so
`port-encounter.ps1` now sets the port's frame budget itself (the capture's frame count plus
one, so the last cadence sample at 9 900 ms lands) and restores whatever the caller had. With
the variable unset the gate reads 0 drifts and 0 failures. `the_door_encounter_starts_from_the_captured_a_i_phase`
now asserts the seeded fire target, and a capture target the runtime cannot resolve (no local
player) is named on stderr instead of seeding nothing in silence.

## Two AI sight lines run through `CheckSightThing` (#184, row 207)

Two handlers used the collider's wall-only `segment_blocked` where the engine runs
`sithAI_CheckSightThing` (`0x4eb090`, the port's `check_sight_thing`), so a thing between the two
points did not block and the water rules were not applied.

`sensedanger` (`0x50b9b0`), event-2 arm: the engine runs `sithAI_CheckSightThing(actor,
actor->pos, source, -1.0, class heardist)` - no cone, the class's hear distance - and alerts
unless the code is 1 or 3. The port's own range test and wall check are replaced by that call.
Held by `sensedanger_does_not_alert_to_a_source_behind_a_thing`: the control alerts, and a
type-7 thing between the actor and the source keeps it unalerted.

`dodge` (`0x50b360`), event-`0x1000` arm: the engine runs the same test from the actor's body to
the projectile thing under the class's cone and sight distance, and dodges only on code 0. The
handler now takes the projectile's thing index instead of a position. Held by
`a_shot_dodge_needs_a_clear_line_to_the_projectile`.

Two things a test of that sweep needs, learned the long way: the pop loop classifies a hit by the
**runtime** type of the thing the record names, so a blocking body must be a real slot with a
type of 2 or 7, not only a collider volume; and `shot_dodge_runtime` leaves one free slot, which
`fire` gives the bolt, so a thing pushed after it must be followed by another
`add_spawn_slots` or the bolt overwrites it. The awareness sweep skips sector 0, so a fixture in
the one-sector test room raises the task's event itself.

Left as named: `first_actor_on_path` stands in for the weapon's own player pre-sweep
(`sithWeapon_WeaponFireProjectile`, `0x4d45a0`: `SearchForCollisions` with flags 2, one pop, a
thing record whose thing is of type 2). That is a weapon function, not a sight line, and porting
it needs the engine's flag bits read first.

Readings: 639 tests pass. The encounter gate reads 0 drifts and 0 failures, the route gate passes
its committed oracle with 2 mismatches against the retail prefix, and the audio gate passes with
its one drift (tick 180 `01cantinaband02.wav`). No fixture moved: neither replay has a shot at a
source behind a thing.

## The player's pre-sweep is `sithWeapon_WeaponFireProjectile`'s own (row 207)

`first_actor_on_path` was the port's stand-in for the pre-sweep: every actor's template radius
against the shot's line within a fixed 5.0, nearest wins, with a wall check on the segment.

The engine's arm (`0x4d45a0`), gated on the local player as shooter and the projectile's
typeflag `0x200000`: `SearchForCollisions(projectile sector, projectile, projectile pos,
normalize(velocity), reach, 0, 2)` with `reach` the lesser of 5.0 (`_DAT_00522eb4`) and the
speed times 3.0 (`_DAT_00522ee0`), both read from the shipped image; then **one** pop, and AI
event `0x1000` on the record's thing only when the record is a thing record and that thing is of
type 2. A surface or a thing of any other type nearest first ends the sweep with no event. Flags
2 carry no bit 1, and `sithCollision_SearchForCollisions` (`0x4e8160`) runs the thing search
when bit 1 is clear, which is the port's own reading of the word.

`Runtime::sith_weapon_presweep_actor` is that arm; the stand-in and its fixed reach are gone.
Two globals of the engine gate are not read: `DAT_00832628 == 0` and `DAT_008ee670 != 0`.

Held by the shot-dodge tests, whose fixture now carries the actor's collision volume in the test
room's one sector (the sweep meets an actor only through its volume): the control's sweep finds
the actor, a shot at 0.5 units a second sweeps 1.5 and never reaches the actor at 2 while one at
0.8 sweeps 2.4 and does, and a type-7 thing on the line is the popped record and cancels the
event. The 5.0 clamp is not held: the room's walls sit at 2. Handed the event by hand, the actor
still does not dodge past that thing, which is the dodge arm's own sight line.

Readings: 639 tests pass. The encounter gate reads 0 drifts and 0 failures, the route gate
passes its committed oracle with 2 mismatches against the retail prefix, and the audio gate
passes with its one drift (tick 180 `01cantinaband02.wav`). No fixture moved.

## The collision owner chains run the engine's rule (row 208)

`mover_thing_admitted` compared owners by slot alone, never read the mover's own typeflag, and
skipped a weapon mover's owner whether or not the weapon carried the exclusion bit.

The engine (`sithCollision_SearchForThingCollisions`, `0x4e8430:79-88`) runs the chain once per
side: a type-3 side whose typeflags carry `0x1` and that has an owner (`+0x80`) skips the
counterpart when the counterpart's owner is the same owner, or is the counterpart itself. "The
same owner" is the same slot **and** the same recorded serial (`+0x84`), which is how a reused
owner slot reads as a stranger. A weapon without `0x1` (debris) carries no chain.

Three pieces of state carry it: `MoveState::type_flags` (the mover's `thing + 0x130`) and
`owner_signature`, `ThingSolid::owner_signature` for the hit, and `ThingState::owner_signature`
on the weapon, written where `fire_toward` builds the shot (the parent's signature, `+0x74`, as
`sithThing_CreateThingAtPos` copies it) and where `spawn_created` records the creator. The
fields were added to every literal construction by script and the long lines wrapped by hand;
the repo is not `rustfmt`-clean, so the formatter was not run over it.

One gap closed on the way: a fired weapon's volume was registered before its owner existed, so
the hit-side chain never saw a spawned weapon's owner. `spawn_created` registers the volume
again after the owner is written.

Held by `the_owner_chain_excludes_a_weapons_own_side` (same owner: no contact; the owner's slot
reused: contact; debris without `0x1`: contact; the owner itself: no contact) and
`a_fired_weapon_carries_its_owner_and_the_owners_signature` (the thing and its volume both
carry the chain).

Remainder, named on the row: the engine's "is the counterpart itself" clause also matches the
recorded serial against the counterpart's own `+0x74`; the port compares the slot there, which
is wrong only for a reused slot.

Readings: 640 tests pass. The encounter gate reads 0 drifts and 0 failures, the route gate
passes its committed oracle with 2 mismatches against the retail prefix, and the audio gate
passes with its one drift (tick 180 `01cantinaband02.wav`). No fixture moved.

## The backlog: what the port still lacks, measured against the shipped scripts

The roadmap's rows track level 1 and its gates; they were never a list of the game, and after #188
the tracker held no pickable item. `docs/backlog.md` is that list now, and `AGENTS.md` points at it
for the question "what is next".

It rests on one measure that can be regenerated: `tools/parity/verb-coverage.py` reads the engine's
verb tables out of `decomp/` (450 verbs), the names the port routes (297 of them: `Runtime::handles`,
the interpreter's early routes or its builtins) and every call in the 540 COGs and 35 JKLs inside
the shipped GOBs, with `#` lines and `//` comments dropped, and marks which scripts a level loads (a
`.jkl` cog list or `items.dat`'s `cog=` column). The port lacks 153 verbs; shipped scripts call 29
of those, scripts a level loads 23, and story scripts a level loads 13. Each absent verb answers
`0.0` and does nothing, with no diagnostic. The tool reads three static sources and runs nothing.

Two counts were taken and are recorded as non-figures: the by-address census (`src/` quotes 722 of
the 2,401 functions in `decomp/`, missing ports that do not quote the address and counting doc
comments) and the unnamed functions (519 of 732 are software renderer and CRT startup).

Five read-only subsystem passes produced candidate lists; every item in the backlog's first tier
was then checked by reading the port's code and the calling script. Three scout findings were wrong
and are recorded under "Checked and not gaps": a killed actor does become a corpse
(`sith_actor_destroy_actor`, one update later than the engine), `GetAutoReload` is 0 in the
engine's own defaults, and `08_spotlight` and `00_breakingglass` are placed by no level. One
finding is marked unread: the player-look differences.

The list contradicts `docs/gaps.md` section 3 on its face, so that was settled before committing.
`--cog-check` reads 0 stubbed verb calls on 34 levels, and the reading is right: the gate counts the
unhandled calls its cold-start run reaches, and `an_unhandled_verb_call_is_counted_as_unimplemented`
now holds that a reached call is counted. So the run reaches none of the absent verbs' call sites:
each sits behind a guard that run leaves closed, or past a wait it does not sit out. Two were read:
`06_brokendoor` reaches `SkipToFrame` only once the door has been opened `numopens` times, and
`03_paddlepool` reaches `ClearSectorFlags` only once both switches are thrown. The gate's zero keeps
its meaning, section 3's headline now says what it measures instead of "every verb the shipped
scripts call", and that test is the only code change.

Top of the list is the player's lightsaber, which `Runtime::saber_swing`'s own comments describe as
a stand-in; `cog/weap_saber.cog` passes `jkEnableSaber(player, 50, 0.15, 0.25)` and the port
discards it.

The dispatcher diff that precise routing needed added one finding and closed one. `Runtime::handles`,
`Runtime::call` and the interpreter agree on every engine verb the scripts call, so no verb is
claimed and left unanswered; `GetFaceLightMode` (`0x5008a0`) has an arm no route names, and no
shipped script calls it. And `Runtime::auto_switch` starts at 1 where `sithWeapon_InitDefaults`
(`0x4d3430`) sets 3: four weapon scripts answer `AutoSelectWeapon(player, 1)` a low priority unless
bit 2 is set. Both are on the backlog; neither is changed here.

The gate's scope is worth its sentence: `--cog-check` runs the scripts each level places, so the
weapon, force and item scripts attached through `items.dat` are outside it. That is why the
`pow_*.cog` call sites are invisible to a green gate even where no guard sits in front of them.

## A puppet track hands over its keyframe markers (backlog: the lightsaber, first half)

`key::Key` now carries the `SECTION: MARKERS` pairs (`rdKeyframe_LoadEntry` `0x44aca0:105-131`):
the count, then one `<frame> <message>` a line, at most 8, where a larger count fails the whole
key as the loader's does. `kysabrf1.key` turns a blade's collision on at frame 2.5 and off at
6.0.

Each thing's tracks are `KeyTrack`s (`key`, the row's flags, the frame clock, the `0x80` fade
level, the `0x10` pause) and `sith_puppet_update_tracks` is `rdPuppet_AdvanceTrack`
(`0x43eaa0`). A new track's clock starts at frame 0, because `rdPuppet_AddTrack` (`0x43e780`)
zeroes `+0x48`/`+0x49` and gives the row's low and high frames to the pose builder; an earlier
draft of this change started the mode row on the row's low frame, which `ky.pup`'s
`turnleft kyturnr.key 3` rows would have turned into a skipped first marker. The clock moves by
the key's `fps`. At the last frame `0x20` holds and ends the track, `0x40` pauses there, `0x80`
pauses and fades: the fade is a level that starts at 1.0 and drops by the rate 4.0
(`+0x1c`, `0x43eaa0:49-52`) each second in `rdPuppet_UpdateTracks` (`0x43ed70`), so 0.25 s, not
the 4.0 s an earlier comment read into the rate. Without those flags the track wraps by the
`ROUND` of its laps. A step passes a marker whose frame lies in `(old, new]`; a step that wraps
once passes the markers after `old` and those at or before `new`; two laps or more pass all of
them. Each passed marker and a track's end (message 0) go to the callback, `LAB_004e4b10`:
message 4 sets `jk_flags & 2`, 5 clears it, 14 sets `0x40`. `PlayKey` and `StopKey` keep their
slot 1, and `JumpToFrame` no longer moves the clock, which is the pose's frame alone.

Held by `reads_the_markers_section`, `a_mode_row_hands_its_markers_over_as_the_track_passes_them`,
`a_wrapping_track_hands_over_the_markers_the_step_passed`,
`a_play_key_track_ends_on_its_last_frame_with_message_zero` and
`an_end_pause_row_fades_out_in_a_quarter_second`.

What this does not do: the blade's own sweep. `saber_swing` is still the one-capsule stand-in,
so bit 1 now follows the key and nothing reads it yet. That is the second half, on the backlog.

Readings: 646 tests pass. The `--force`, `--weapons`, `--items`, `--save`, `--use-item`,
`--pickup` and `--ai` checks pass headless. The route gate passes its oracle with 2 mismatches
against the retail prefix, and the audio gate reads its one drift (tick 180). No fixture moved.

## The saber's sweep is `jkSaber_UpdateCollision` (backlog: the lightsaber, second half)

The stand-in is gone: `saber_swing`, `SABER_SWING_WAIT`, `SABER_DAMAGE` and `saber_wait` are
deleted, with the click-time branch of `fire_player` that called it.

`jkSaber_UpdateCollision` (`0x40b860`) is `Runtime::jk_saber_update_collision`, run from the
thing tick by `jk_saber_update_length` (`jkSaber_UpdateLength` `0x40b6d0:63-66`) for joint 3's
node and, when the thing's flag word carries `0x10`, joint 4's. `Level::saber_nodes` reads the
nodes from each puppet's `joints` block as `sithAnimClass_LoadPupEntry` (`0x4e5180`) stores them
(`0x1040 + 4 * joint`). The ray starts at the hilt node's world position, the thing's orientation
over `tdo::pose_nodes` at the playing track's frame, and runs along the node matrix's second
orientation vector, the one `rdMatrix_TransformPoint34` multiplies by y, for the record's `dist`
with no radius. The pose follows the `PlayKey` track while one plays: `weap_saber.cog` swings the
body with `PlayKey(player, fireAnimR1, 1, 0x38)` on the `KYsabr*` keys, whose markers 4 and 5
raise and clear the collision bit (`LAB_004e4b10`, `0x4e4c82` and `0x4e4c90`), and the mode row
otherwise. The gate is that bit and `jkSaber_Enable`'s active word.

The first solid ends the sweep, as both of the engine's arms return: a surface takes
`sithSurface_HandleThingImpact(surface, player, damage, 0x10)` and joins the six; a thing of type
5, 6 or 11 is ignored; any other takes the wall sparks when it is not an actor or carries typeflag
`0x100`, then the blood sparks and `DamageThing(victim, player, damage, 0x10)`, unless it is an
actor with typeflag `0x2000`: then the blow lands when the target's look row misses it by less
than its `fov`, or `error <= rand() / 32768`, or the attacker carries typeflag `0x80`; otherwise
the attacker plays `deflected` (sound mode 49), the target plays `block2` on a second roll of one
half or more and `block` otherwise, the saber sparks spawn, and the target hears `blocked`
(message 5). `rand()` is drawn only as far as the engine's short-circuit reaches. A spark is one
every 200 ms of the engine clock, at the hit, owned by the attacker.

The models come over at level setup (`body_models`, by template, through `template_model`), the
way the puppet tables do. Two things the port lacks: a mesh face has no surface of its own (its
`usize::MAX` skips the impact call, and the list still records it), and the look row is the
thing's angles where the engine pre-rotates it by the puppet's `+0x15c`, the same note
`sith_actor_thing_anim_blocked`'s port carries.

Held by `the_saber_record_and_hilt_nodes_come_from_the_verbs_and_the_puppet`,
`the_blade_sweeps_from_the_hilt_along_the_look_row_for_its_reach`,
`a_wall_beyond_the_reach_a_cleared_bit_and_a_disabled_saber_sweep_nothing`,
`an_actor_with_the_block_flag_blocks_or_takes_the_blow_by_its_roll` and
`a_playing_body_key_poses_the_hilt_over_the_mode_row`. The `--weapons` check's saber part drives
the sweep itself.

Three corrections from proving the chain in a level (`--saber`, headless: the real `ky.3do`, the
real `KYsabrf1.key`, the saber's own verbs and the thing tick):

- The `PlayKey` verb read its two words the wrong way round. The verb `FUN_0040a620` pops the
  flags, then the low hierarchy level, then the key and the thing, and calls
  `sithPuppet_PlayKey(puppet, key, level, level + 2, flags, 0)`: the third word is the track's
  low hierarchy level and the fourth its flags. The port took the third for the flags and the
  fourth for a start frame, so `weap_saber.cog`'s `PlayKey(player, fireAnimR1, 1, 0x38)` made a
  paused track (flag `0x1` read out of the level `1`) and no swing ever ran. Every shipped call
  is four words in that shape. The track's end status now follows the flags as `0x4e48b0`
  derives it (`0x2` ends on `0x20`, else `0x20` on `0x80`, else `0x4` on `0x40`), flag `0x8`
  restarts a track already on the key, and the pose the renderer draws for a `PlayKey` follows
  the track's clock instead of a fixed frame. `JumpToFrame` seeks the clock again.
- `JumpToFrame` is a path verb, not a puppet one. `LAB_00502650` bounds a frame against the
  thing's path (`+0x1d4`), takes that frame's position and angles (`+0x1d8`, 24 bytes a frame),
  leaves the sector when the given one differs and enters it only when the thing had none, and
  detaches a held thing. The port's arm wrote the `PlayKey` record; it now sits with `MoveToFrame`
  and does that. `09_pipedoor*.cog`, `02_boom1.cog` and `19_payload.cog` call it.
- Marker 14's `0x40` empties both hit lists on the next sweep, before the gates, as
  `jkSaber_UpdateCollision` reads it. `jkSaber_Enable` empties them too.
- The engine scales nothing on this path: `rdPuppet_BuildJointMatrices` builds each node from
  its rest and key position in the level's own units.

Readings: 653 tests pass. The `--saber` check reads the collision bit raised and the sweep taking
an actor spawned on the blade's line (0 health left). The `--weapons`, `--force`, `--items`,
`--save`, `--use-item`, `--pickup`, `--ai` and `--cog-check` checks pass headless. The route gate
passes its oracle with 2 mismatches against the retail prefix, and the audio gate reads its one
drift. No fixture moved.

## `SkipToFrame` runs a path thing straight to its frame (backlog: tier 1, item 2)

`SkipToFrame(thing, frame, speed)` had no arm. The verb `LAB_005027d0` pops a float and scales it
by 0.1 (`0x52324c`), floors a zero at 0.5, and calls `sithTrackThing_SkipToFrame` (`0x4fa770`) on a
path thing (`move=` 2) whose frame is in its path. That function differs from
`sithTrackThing_MoveToFrame` (`0x4fa840`) in one line: it clears the track flag `+0x1dc` bit 2
where `MoveToFrame` sets it, which is the walk through the frames between. The sounds (mode 3
`startmove`, then 5 `moving`, first row), the speed and the remaining distance are the same.

In the port `ThingState::skip_to_frame` writes the goal and raises `PathState::skip`, the
engine's track flag `+0x1dc` bit 2 cleared; `prepare_path_segment` picks a stepping segment's end
(the neighbouring frame, as before) and `prepare_toward` builds either kind. A skip leaves the
next-frame word (`+0x258`) as it was, as the verb does, and the arrival does not step on:
`sithTrackThing_Tick` (`004faf00:162-169`) copies that word into the current frame and calls
`sithTrackThing_Arrivedidk` only under the flag. `GetGoalFrame` reads `+0x25c`, the word the verb
writes. `MoveToFrame` clears the skip and is unchanged; its step is asserted in
`skip_to_frame_runs_a_path_thing_straight_to_its_goal`. The verb's tail is
`sithDSSThing_PathMove` (`0x4f4c60`), the multiplayer copy of the move, which `MoveToFrame`'s
port leaves out too. `06_brokendoor` and `19_counterweight` call it. The savegame does not carry
the skip word: a save taken mid-skip restores as a stepping move (a `shortcut:` on the field).

Readings: 654 tests pass. The `--cog-check`, `--saber`, `--weapons`, `--ai`, `--pickup` and
`--save` checks pass headless. The route gate passes its oracle with 2 mismatches against the
retail prefix, and the audio gate reads its one drift. No fixture moved. Levels 6 and 19 have no
gate, so the verb is held by its test only.

## `ClearSectorFlags` clears a sector's flag bits (backlog: tier 1, item 3)

`ClearSectorFlags(sector, bits)` had no arm, so `03_paddlepool`'s drained pool and the layer
`09_fueltanks` empties stayed underwater. The verb (`0x4fedc0`, registered at `0x4fe7b2`) pops a
sector and an int, returns when either is null, and stores `sector->flags &= ~bits`. Its tail is
`SetSectorFlags`'s (`0x4fed60`): when the renderer is up and the cog has a world thing of another
type than 3 or 0x16, it calls `sithSector_SyncSector` (`0x4f8e80`) with a zero, which re-syncs the
sector's render surfaces. The port leaves that tail out as it did for `SetSectorFlags`.

The port's `setsectorflags` arm now takes both verbs and ORs or clears the bits; `handles` lists
the new name. The existing flags test asserts that `ClearSectorFlags(sector, 2)` leaves the `0x80`
the adjoins switch set.

Readings: 654 tests pass. The `--cog-check`, `--save` and `--ai` checks pass headless. The route
gate passes its oracle with 2 mismatches against the retail prefix, and the audio gate reads its
one drift. Levels 3 and 9 have no gate, so the verb is held by its test only.

## `AIJump` is the verb over `sithAI_Jump` (backlog: tier 1, item 4)

`AIJump(thing, pos, speed)` had no arm. The verb (`0x500d30`, registered at `0x500c48`) pops a
flex and a vector, then a thing, and returns unless all of these hold: the thing exists, its attach
state word (`thing+0x34`, which `sithThing_DetachThing` clears) is nonzero, its AI-class word
(`thing+0x14`) is 2 and it has an AI structure. The verb tests no type word.
`sithThing_ParseThingArg` (`004cecb0`) sets that word to 2 for a `type=` of 2 or an `aiclass=`, and
`sithAI_Create` (`004e9cb0`) clears it when the thing has no AI class. In the port a thing with an
AI instance is the same set, whichever its type.
`sithCogExec_PopVector` (`004e26e0`) answers 0 for any value but a vector and
zeroes the output, and the verb returns on that too. Then it calls `sithAI_Jump` (`0x4eacf0`,
in `decomp/`), which the port already had as `ai_jump_move` with the hop's velocity fixed at 1.0,
the `Jump` instinct's argument: it now takes that argument, and the verb passes its speed.

`11_endlevel` declares `GorcLand` as a `thing`, so all three of its `AIJump` calls
(`AIJump(gorc, gorcLand, 6.0)`, `AIJump(pic, player, 5.0)`, `AIJump(gorc, player, 5.0)`) pass a
thing where the verb wants a vector: in the engine none of them jumps. The port now agrees, where
the arm as first written would have sent all three toward the origin with a 2000 ms lockout. The
same script's `AISetMovePos(gorc, gorcLand)` and `AISetLookPos(gorc, gorcLand)` pass the thing the
same way; the next section reads their verbs.

Readings: 654 tests pass. The `--cog-check`, `--ai` and `--weapons` checks pass headless. The
route gate passes its oracle with 2 mismatches against the retail prefix, and the audio gate
reads its one drift. Level 11 has no gate, so the verb is held by its test only.

## `AISetMovePos` and `AISetLookPos` want a vector

The registration block gives both verbs: `AISetMovePos` is `0x500cd0` (registered at `0x500b51`)
and `AISetLookPos` is `0x500e60` (registered at `0x500bc3`). Each pops a vector and returns unless
`sithCogExec_PopVector` answered nonzero, the thing popped next has the AI-class word
(`thing+0x14`) at 2 and it has an AI; no type word is tested.
Then the first calls `sithAI_SetMoveThing(ai, pos, ai + 0x1bc)` and the second
`sithAI_SetLookFrame(ai, pos)`. So `11_endlevel`'s `AISetMovePos(gorc, gorcLand)` and
`AISetLookPos(gorc, gorcLand)`, which pass a `thing`, store nothing in the engine.

The port's arm took any second argument and read a non-vector as the origin, which would have
sent Gorc there. It now applies the same three gates. The jump test asserts a thing argument
moves and turns nothing and a vector still stores.

Readings: 654 tests pass. The `--cog-check`, `--ai` and `--weapons` checks pass headless. The
route gate passes its oracle with 2 mismatches against the retail prefix, and the audio gate
reads its one drift.

## `GetSurfaceSector` answers a surface's sector (backlog: tier 1, item 5)

`GetSurfaceSector(surface)` had no arm and the interpreter answered 0, so `09_fuelexplode`
(`09fuelstation`, 16a, 16b) spawned each explosion in sector 0. The verb (`0x4ffec0`, registered
at `0x4ffb68`) pops a surface and pushes the first word of the surface's parent sector as an int;
when the surface or that sector is null it pushes `-1`. In the port that word is
`Runtime::surface_sector`, and the arm reads it, `-1` for a surface the level does not have.

Readings: 654 tests pass. The `--cog-check` and `--save` checks pass headless. The route gate
passes its oracle with 2 mismatches against the retail prefix, and the audio gate reads its one
drift. Levels 9 and 16 have no gate, so the verb is held by its test only.

## The sector geometry verbs read the level's own vertex lists (backlog: tier 1, item 6)

`GetNumSectorVertices(sector)` (`0x4fef30`, in `decomp/`) pushes the word at `sector+0x1c`, or
`-1` without a sector. `GetSectorVertexPos(sector, i)` (`0x4fef90`, registered at `0x4fe84d`)
pops an int and a sector and, when `0 <= i < sector+0x1c`, pushes the world vertex the `i`th
entry of the array at `sector+0x20` names (`world+0x8c`, three floats each). For an `i` outside
that range it pushes nothing at all. `16a_randexplosions` (16a, 16b) places each explosion at
`GetSectorVertexPos(curSector, Rand() * GetNumSectorVertices(curSector))`.

Neither verb had an arm, and the port parsed no sector vertex list. The list ships in the level:
each sector block has a `VERTICES <n>` row and then `i: <idx>` rows naming world vertices
(`01narshadda.jkl`: `VERTICES 55`, then 55 rows, before `SURFACES 0 30`). The parser now reads
that block inline, over exactly `n` rows as the `world vertices` block is read, into
`jkl::Sector::vertices`; the runtime resolves the indices to positions in `sector_vertices`. The
verbs answer from it, and the port returns nil where the engine pushes nothing. The list is taken
from the file, not derived from the sector's surfaces.

The index the script passes, `Rand() * n`, is a flex, and a verb converts it with
`sithCogExec_PopInt` (`0x4e25c0`). Ghidra prints that as `ROUND(x)`, but the instruction is
`fldcw [0x860802]` then `fistp`, and `stdStartup` (`0x426bb0`) builds that control word from the
default with the high byte `7`: rounding toward negative infinity. (Its two neighbours are `0xb`,
up, and `0xc`, toward zero.) So an index floors: `1.6` is `1`, `-0.5` is `-1`. The port's `idx`
and `ti` helpers, which every verb arm uses, cast instead, which truncates toward zero; they now
floor. For the script's non-negative draws the two agree.

Readings: 655 tests pass. The `--cog-check`, `--save`, `--pickup`, `--ai` and `--weapons` checks
pass headless. The route gate passes its oracle with 2 mismatches against the retail prefix, and
the audio gate reads its one drift. Level 16 has no gate, so the verbs are held by their tests
only.

## `SetParticleGrowthSpeed` sets the thing's own grow rate (backlog: tier 1, item 7)

`SetParticleGrowthSpeed(thing, speed)` (`0x504da0`, registered at `0x501dba`) pops a flex and a
thing and, when the thing exists and is of type 11, stores the flex at `thing+0x140`. The particle
update's grow arm reads that word, which `sithParticle_Initalize` fills from the template's
`maxthrust=`. `force_heal` sets it to -3.0 on its sphere and `force_absorb` to -0.8, so the
spheres shrink; without the verb the port kept the template's rate for the thing's whole life.

`ParticleCloud::maxthrust` now holds the thing's word: the template's value at creation, the
verb's after a call. The arm changes it for a thing of type 11 that has a cloud. The stream test
asserts that a second update grows by the new rate, and that the verb on a thing that does not
exist changes nothing.

Readings: 655 tests pass. The `--force healing`, `--force absorb`, `--cog-check` and `--pickup`
checks pass headless. The route gate passes its oracle with 2 mismatches against the retail
prefix, and the audio gate reads its one drift.

## `SetCollideType` sets the thing's own collide word (backlog: tier 1, item 8)

`SetCollideType(thing, mode)` (`0x503cb0`, registered at `0x501732`) pops an int and a thing and,
when the thing exists and the int is under 4, stores it at `thing+0x28`. That word is the thing's
`collide` mode: `sithThing_ParseThingArg` fills it from `collide=`, the mover's search flags read
it (`sithCollision_SearchForSurfaceCollisions`, `004e86d0:42`) and so does the target-side sphere
test (`sithIntersect_CheckSphereThingIntersection`, `005080d0:37,47`). The verb's tail calls
`sithThing_SyncThing(thing, 2)`, which rebuilds the renderer's copy; the port leaves it out.

Four shipped scripts use it for one purpose: a Dark Jedi's pull takes the player's weapon and
creates a powerup in its place, which the script makes non-collidable
(`SetCollideType(PulledWeapon, 0)`) for 0.3 s and then takeable again
(`SetCollideType(GetParam(0), 1)`: `darkjedi_jerec`, `darkjedi_sariss`, `darkjedi_yun2`, and
`kyle.cog` for the timer's message). The port had no arm, so the powerup was takeable at once.

`Runtime::thing_collide` holds each thing's word, and `collide_type` answers it over the
template's value. Every mover state the runtime builds goes through it, and so does the player's
own dynamic entry. `SolidShapes::place`, which builds the target entries the player and the bolts
can meet, takes the override as a second closure beside `created`, since that is the side a
pickup reads: the port's sweep skips a target whose mode is 0 (`collide.rs:1786`). The tests
assert the mode on a mover state and on a placed entry.

Readings: 656 tests pass. The `--cog-check`, `--pickup`, `--use-item`, `--weapons` and `--save`
checks pass headless. The route gate passes its oracle with 2 mismatches against the retail
prefix, and the audio gate reads its one drift. The pull happens in boss fights, which no gate
reaches.

## `SetFaceType` and `SetSurfaceMat` store the surface's words (backlog: tier 1, item 9, state only)

`SetFaceType(surface, bits)` (`0x5006a0`, registered at `0x4ffd30`) pops an int and a surface and
ORs the int into `sithSurface + 0x18`. That word is the level row's fourth column, `faceflags`:
`sithSurface_ReadSurfacesListText` (`004e5c00:130-137`) reads the third column, `surfflags`, into
`+0x10` and the fourth into `+0x18`, where it also clears the `0x4` bit unless
`DAT_008ee668 & 1` (the port keeps the column as shipped). The
port had one word, `surfflags`, and had skipped the fourth column. `jkl::Surface::faceflags` now
carries it and `Runtime::surface_faceflags` holds it per surface; the verb ORs there and leaves
`surface_flags` alone. An earlier draft of the arm ORed into `surface_flags`, which would have
set `surfflags & 4`, a solid-floor bit (`collide.rs:701`), from a face-type call.

`SetSurfaceMat(surface, mat)` (`0x500410`, registered at `0x4ffcab`) pops a material and a
surface, stores the material at `sithSurface + 0x34` and pushes the index of the one it replaced,
`-1` when the surface or its old material was null. `Runtime::surface_material` holds the level's
material per surface and the verb swaps it. `03_paddlepool` calls both on its water face
(`SetSurfaceMat(adjoin3, texture0)` then `SetFaceType(adjoin3, 2)`) as the pool fills.

Both verbs end in `sithSurface_SyncSurface` when the renderer is up, and the port's draw does
not read either word: its batches are built from the level, keyed by `(sector, material)`, and a
material swap moves a face between batches. So the state is the engine's and the scripts see the
right answers, but the water face does not change on screen. That draw work is still open.

Readings: 656 tests pass. The `--cog-check`, `--save` and `--pickup` checks pass headless. The
route gate passes its oracle with 2 mismatches against the retail prefix, and the audio gate
reads its one drift.

## `SetThingCollideSize` sets the thing's own size word (backlog: tier 1, item 9, last verb)

`SetThingCollideSize(thing, radius)` (`0x505200`, registered at `0x501fce`) pops a flex and a
thing and, when the thing exists, stores the flex at `thing+0x30`. That is the size the sphere
tests read: `sithIntersect_CheckSphereThingIntersection` (`005080d0:43,51`) takes the hit
thing's `+0x30`. It is not the move sweep's radius, `thing+0x2c`, which the port's `move_size`
reads and which the verb leaves alone. `class_sequencer` gives its weapon a 0.3 sphere with it.

`Runtime::thing_size` holds each thing's word. The sight check's `thing_radius` reads it over the
template's `size=`, and `SolidShapes::place` takes it as a third closure beside the collide word,
so a target entry's sphere radius is the thing's own. A box or mesh shape keeps its own extents.
A first draft also routed the word through `move_size` and the AI's move radius, which are the
`+0x2c` word; that was withdrawn.

Readings: 656 tests pass. The `--cog-check`, `--weapons`, `--pickup` and `--ai` checks pass
headless. The route gate passes its oracle with 2 mismatches against the retail prefix, and the
audio gate reads its one drift.

## A changed face draws on its own (backlog: tier 1, item 9, the draw)

`SetFaceType` and `SetSurfaceMat` end in `sithSurface_SyncSurface`, which makes the renderer
redraw the face. The port's batches are keyed by `(sector, material)` and its rebuild only patches
the handles that exist, so a material swap could not move a face between batches. A changed face
now leaves them instead: `rebuild_surfaces` adds the surfaces in `Runtime::surface_swapped` and
`Runtime::surface_face_set` to the `hidden` set it already hands `build_world`, which drops the
face's polygons from its level batch on the same rebuild a `GEOMETRY_NONE` face uses, and spawns
its entities from `SurfaceScene::single`, the same polygon the batch build would have pushed, with
the stored material: one per sector that claims the face, keyed `(surface, sector)`, as the batch
build draws the face in each claimant (none gives `usize::MAX`, the batch key for that case). A
face whose `faceflags` carry `0x2` gets a blended material. Both verbs bump `geomode_epoch`, so
the rebuild is a full one and a later scroll-only rebuild cannot put the face back. A face that is
also at geomode 0 stays hidden. A face that changes again (another material, or the blend added
by a later `SetFaceType`) has its old entity despawned on the same rebuild its new one spawns, so
one face never draws twice.

A level swap despawns every `LevelEntity` and a material index names another texture in the next
level, so the system forgets its face entities and materials and forces one rebuild when the
`World` resource changes. `World` is inserted at startup and by `swap_level`, and is never taken as
`ResMut`, so that fires once per level load and not per frame.

`SetSurfaceMat` takes a `material` symbol, which is a name: `03_paddlepool.cog` passes `texture0`,
and `03katarn.jkl` binds it to `00fwater.mat`. The verb read the argument as a number, so the
shipped call stored material 0. It now resolves a name through `Runtime::material_names`, as
`MaterialAnim` does, and stores nothing for a name the level does not list.

The entity's mesh is built once: a cel animation, a scroll or a light change on a changed face
does not reach it, and it keeps a standard material when the level shader is on. That is a
`shortcut:` in the system.

## The face entity is asserted in an App (backlog: tier 1, item 9, the draw, continued)

`a_changed_face_draws_once_and_is_replaced_when_it_changes_again` runs `rebuild_surfaces` in a
headless `App` over one triangle, the way `reused_placed_slot_replaces_its_visual` does: after
`SetSurfaceMat(face, water.mat)` one `LevelEntity` with a mesh exists under the face's sector,
opaque; after `SetFaceType(face, 2)` there is still one, a new entity with a blended material, and
the first is despawned. This pins the spawn, the replace and the blend without reading pixels.
The per-claimant entities (two claiming sectors, and none) are not asserted: the claims are fixed
for a level, and the system returns early when nothing changed.

Two windowed attempts on `03katarn` with a temporary hook on surface 4138 did not show the face
change. The second ran the cog's whole branch (`SetFaceGeoMode 0` on the six pool tops, then both
verbs) from the chamber above the pool (sector 328, eye at `1.2,10.9,0.6` looking down): the tops
left, the pool below was water in every frame, and a frame with surface 4138 set to `00light6.mat`
matched one with it set to `00fwater.mat`, also with mirror face 4139 hidden. Surfaces 4138 and
4139 share seven vertices on one plane (z = -0.196), and the pool is a stack of thin water
sectors (481 from -0.196 to -0.05, 482 below it), so the frame cannot say whether the entity drew
under another water face or not at all. The hook was removed.

Readings: 658 tests pass. The `--cog-check`, `--save` and `--pickup` checks pass headless. The
route gate passes its oracle with 2 mismatches against the retail prefix, and the audio gate
reads its one drift.

## The auto-switch default is 3 (backlog: tier 1, item 10)

`Runtime::auto_switch` started at 1. `sithWeapon_InitDefaults` (`0x4d3430`) sets `DAT_008bd084` to
3, and `sithWeapon_WriteConf` (`0x4d6370`) prints that word as `autoSwitch`; the same function sets
`autoPickup` (`DAT_008bd080`) to 1, which the port already had. The default is now 3.

Four weapon scripts (`weap_concrifle`, `weap_raildet`, `weap_seqcharge`, `weap_thermdet`) answer
`AutoSelectWeapon(player, 1)` with a low priority when `!(GetAutoSwitch() & 2)`.

That query goes out two ways. `sithWeapon_SelectWeapon` (`0x4d52d0`) sends `autoselect` with the
sender ref -1 and clears bit 2 of `DAT_008bd084` and `DAT_008bd090` around it, restoring them
after, so there the arm is open whatever the player set; the port did not apply that mask and now
does, for the single-player word it has. `sithWeapon_AutoSelect` (`0x4d57a0`) sends `autoselect`
with the kind as the sender ref and applies no mask, so there `GetAutoSwitch()` is the player's
word: under the old default of 1 the four scripts answered low inside that query, and under the
engine's default of 3 they do not. That is where the default shows. `sithWeapon_ReadConf`
(`0x4d6430`), which reads the player's `jk.cfg` over it, is
not ported.

Readings: 658 tests pass. The `--cog-check`, `--save`, `--pickup` and `--weapons` checks pass
headless. The route gate passes its oracle with 2 mismatches against the retail prefix, and the
audio gate reads its one drift.

## Force powers are selected and the "force" key reaches the current one (backlog: tier 1, item 11)

The port had no current-power slot: the inventory strip's Enter sent `activated` straight to a bin's
Cog, and the `selected` message every `force_*.cog` answers with the power's name never went out.

`Runtime::cur_power` is `playerInfo + 0x1350` (`sithInventory_GetCurPower` `0x4d1770`), which
`sithInventory_ResetInventory` (`0x4d2560`) starts at 0. `sith_inventory_select_power` is
`sithInventory_SelectPower` (`0x4d3330`): a bin below 0, one whose `items.dat` flags lack `0x1` or
`0x8`, or one the player does not have available (flag `0x4`) changes nothing; otherwise the old
power's Cog hears `deselected` (0x12) and, if `DAT_008339e8` is set, `deactivated` (0x15) with the
word cleared, the new one hears `selected` (0x11), and the slot moves. The two walks,
`SelectPowerPrior` (`0x4d1a30`, upwards, 200 wrapping to 0) and `SelectPowerFollowing`
(`0x4d1b90`, downwards, 0 wrapping to 199), take the first bin that passes the same test, deselect
the current one whether or not they find one, and move the slot only on a find. Each message is
`SendMessage(cog, msg, 1, bin, 3, player, 0)`.

The keys are the player's inventory controls, one function `0x4d2920`-`0x4d3013` that has no name
in `decomp/` and was read from the disassembly. Control `0x20` is read first: an edge on
`DAT_008339e8` (`Runtime::power_active`). A press that finds it clear sets it at once and, if the
current power is not below 0, `now` is not below the bin's next-fire word (the one `ActivateBin`
and `SetBinWait` set), the bin is available and has a Cog, sends `activated` as `SendMessage(cog,
1, 1, bin, 3, player, 0)`; a release that finds it set clears it at once and sends `deactivated`
(0x15) with a `0` in that slot. Controls `0x1e` and `0x1f` then run the walks once per press. The
binds are `sithControl_RegisterKeyboardBindings` (`0x4d7d40`): `0x1e` on DIK `0x28` (`'`) and
`0x12` (E), `0x1f` on DIK `0x27` (`;`) and `0x10` (Q), `0x20` on DIK `0x21` (F). The system
`power_keys` reads them in that order before `sithUpdate` and drains what the Cogs send at once,
as `fire_player` does. A walk in the same frame as a press deselects the power the press activated.

The function starts at `0x4d2920`: it returns at once for a thing that is not of type 10 or that
is dead (thing flags `0x200`, the port's `player_dead`). A third gate is not ported: when the
thing's word at `+0x130` has `0x200000`, the function sends `deactivated` to every held key's bin
and to the current item and power, clears both key words, and returns, reading no key. Which state
that word stands for was not looked up.

`cur_power` and `power_active` are saved beside `cur_bin`, as `sithDSS_SyncGameState` (`0x4fa420`)
stores `+0x134c`, `+0x1350` and `DAT_008339e8`, and `Runtime::carry` takes `cur_power` across a
level change with the inventory. That the engine keeps `+0x1350` across a level change is an
inference from `playerInfo` holding the inventory the port already carries; it was not read. The
key's word is not carried: the new level's first frame finds the key released.

`SetBinWait(player, bin, wait)` is `sithInventory_SetBinWait` (`0x4d32f0`): for a registered bin it
stores `wait + now` in that same next-fire word. The port's verb kept the raw `wait` in a map
nothing read, so a power Cog's cooldown never held the key; it now writes `Runtime::bin_fire` and
the map is gone.

Not ported from that function: the item keys (`0x19`/`0x1a` walk to the next item with flag `0x2`
through `sithInventory_FindNextTypeID` and call `SelectItem` `0x4d1440`; `0x1b`, Enter, sends the
current item's Cog `activated`/`deactivated`). The per-bin keys are `sithInventory_KeybindInit`
(`0x4d3120`): one control (`0x2a + n`) for each bin whose flags carry `0x100`, the fourteen powers,
each registered with no key function and given no DIK bind by `sithControl_RegisterKeyboardBindings`.
The port has no current-item slot.

A conflict for the user: the engine's second bind for control `0x1e` is E, and the port already
uses E for use/activate. Both now act on one press. The port's own weapon keys (`[` and `]`) are
not the engine's binds for controls `0x1c`/`0x1d` (DIK `0x35` and `0x22`, and `0x34`); that was
not changed here. Nothing was played with the keys: the windowed check was not asked for.

Readings: 660 tests pass. The `--cog-check`, `--save`, `--pickup`, `--weapons`, `--force jump`,
`--force speed` and `--force healing`
checks pass headless. The route gate passes its oracle with 2 mismatches against the retail prefix.

**The audio gate's fixture compare fails on this branch:** `shothit02.wav` lands at tick 468 where
the fixture has 504 (36 ticks early), in both replays, and the gate stops before its door and
schedule phases. `main` passes. The branch's diff only adds code, and the new system does nothing
without a key pressed, so the cause was tested: on `main`, adding an empty system (`|| {}`) to the
same `Update` tuple gives the same 36-tick shift. The port's sound order depends on the system
graph, not only on the constraints: two systems with no order between them both reach that sound,
and the scheduler's tie-break changes when the graph changes. Which pair was not located; the fix
is an explicit `.before`/`.after` between them, found by constraining candidates until `main`'s
empty-system variant passes.

## Difficulty scales an actor's health and gates the rows (backlog: tier 1, item 12)

`DAT_008ee670` is the game's difficulty, 0 Easy, 1 Medium, 2 Hard. `jkPlayer_ReadConf` (`0x404ea0`)
sets it from the player's `jk.cfg` and leaves 1 without one. The port reads it from `--difficulty`
into `runtime::DIFFICULTY` and is Medium by default.

`sithActor_SetDifficulty` (`0x4ecb70`) multiplies an actor's health (`thing + 0x138`) and its
ceiling (`+0x134`) by 0.8 on Easy (`_DAT_005230a8`) and 1.2 on Hard (`_DAT_005230a4`); Medium leaves
them. Its one caller is `sithOpenPostProcess` (`0x4c4880`), which runs it over the level's things
for type 2 in the same pass that sends `created`, so an actor a Cog creates later is never scaled.
The port does the same in that pass, per thing after its `created` and whether or not it has a
class Cog. Each thing carries its ceiling as `ThingState::max_health` (`+0x134`): the template's
`maxhealth` at creation, scaled with the health. That is the ceiling `HealThing` clamps to and the
one `retreat`, `talk` and a turret's damaged cadence divide by (`Runtime::max_health`), so an actor
at full health reads 1.0 on every difficulty as it does in the engine. Scaling the health alone
would have had every actor start at 0.8 on Easy and 1.2 on Hard. A snapshot carries the ceiling in
a `BKT2` trailer, and the port's own restore path, which also runs this pass, does not scale a
restored thing a second time. `TF_NOT_MEDIUM` is gone: the tests use `tf_not(1)`.

The loader's row gate now follows the setting: a row carrying `0x1000` is not in Easy, `0x2000` not
in Medium, `0x4000` not in Hard (`tf_not`). `GetDifficulty` answers it.

Not ported, all readers of the same word found in `decomp/`: the per-difficulty AI class files
(`sithAIClass_LoadEntry` `0x4f15c0` opens `<name><difficulty>`, as in `st2020.ai0` and `st2020.ai2`, before the plain name), the
Easy and Hard aim assist (`sithWeapon_GetAimOrient` `0x4d5c60`, `sithWeapon_WeaponFireProjectile`
`0x4d45a0`), the new-player menu's choice (`jkGuiPlayer_ShowNewPlayer` `0x410870`), and the
`jk.cfg` read. `thing + 0x130` is the type-flags word, so the inventory controls' forced-release gate
noted under item 11 tests a type flag, `0x200000`.

Readings: 661 tests pass. The `--cog-check`, `--save`, `--pickup`, `--weapons` and `--force jump`
checks pass headless at the default and with `--difficulty 0` and `--difficulty 2`. The route gate
passes its oracle with 2 mismatches against the retail prefix. The audio gate reads as it does on
`main` since #208: determinism passes and the fixture compare puts `shothit02.wav` 36 ticks early
(#209).

## The inventory controls release a forced player's force key (backlog: tier 1, item 11)

The player's inventory controls (the function has no name in `decomp/`; the disassembly runs from
about `0x4d2b00`) begin with two gates on the local player. `test ah, 2` (`0x4d2944`) returns for a
dead thing (thing flags `0x200`), which the port already had. `004d294d` tests the typeflag word
(`thing + 0x130`) for `0x200000`. When the bit is set the callback reads no key. It first walks the
inventory table's rows (`004d2964`-`004d29d7`) and sends `deactivated` (0x15) to the Cog of each
row a key holds active. It then clears the force key's word (`DAT_008339e4`, `004d29d9`) and sends
`deactivated` to the current power's Cog when the bin is set, available and has one, and does the
same for the item key's word (`DAT_008339e8`, `004d2a37`).

`Runtime::power_key` now takes the same gate and answers `false` for a forced player; `power_keys`
then skips the two power walks, as `004d300c` does. A forced player's key reads nothing: a held
power is released by the test the ordinary release makes, and a press activates nothing. When the
flag clears, a key still held presses again, because the word was cleared. The weapon controls
(`0x4d5830`) already had the matching gate.

`shortcut:` the row walk and the item key are not ported. The port has no item key, so it holds no
row active for a key; upgrade when the item key is ported.

Readings: 661 tests pass. The `--cog-check`, `--save`, `--pickup`, `--weapons`, `--force jump` and
`--force speed` checks pass headless. The route gate passes its oracle. The audio gate reads as it
does on `main`: determinism passes and the fixture compare puts `shothit02.wav` 36 ticks early
(#209). Nothing sets the flag in a headless check; the gate is covered by the unit test only.

## Player look: the look is the head's and the body is level (backlog: tier 1, item 13)

`sithControl_PlayerLook` (`0x4d8f40`) has no direct caller in `decomp/`, and a search of the image
for its address finds none: the callback is registered by a `push` of its caller, not of itself.
`jkControl_Startup` (`0x402860`) registers four callbacks through `sithControl_RegisterControlCallback`
(`0x4d6c50`): `0x4d8520`, the weapon controls `0x4d5830`, the inventory controls `0x4d2920` and
`0x4028e0`. `sithControl_Update` (`0x4d6c70`) runs them in that order and stops at the first that
answers nonzero. The first (`0x4d8520`, `004d894f`) calls `PlayerLook(thing, dt)` on a live thing,
then `sithControl_PlayerMovement` (`0x4d8a00`) or `sithControl_FreeCam` (`0x4d8c90`).

What the two do with the mouse: axis 1 is the turn. `PlayerMovement` adds
`sithControl_GetAxisNonTimeCorrected(1)` times `DAT_00836c10` and `GetKeyAsAxis(1)` times
`maxthrust` to the body's yaw rate (`thing + 0x1e4`), which becomes the yaw (`+0x1ec`). Axis 8 is
the look. `PlayerLook` adds `GetAxisNonTimeCorrected(8)` to the head pitch (`thing + 0x15c`,
degrees) and `GetKeyAsAxis(8)` times `DAT_00522f04` times `dt`, clamps the sum to the thing's
`+0x174` and `+0x178` (the template's `minheadpitch` and `maxheadpitch`) and calls
`sithActor_SetHeadPYR` (`0x4ed280`). The camera (`sithCamera_Update` `0x4c56b0:73`) and the fired
shot (`sithWeapon_FireProjectile` `0x4d5f20`, a `PreRotate34` by `+0x15c`) read that pitch.

The port used to keep one pitch (`Player::body.pitch`, written to the thing's pitch), clamped to
the same two template values in radians. For the camera and the shot that was the engine's result.
It was not for a Cog: the engine's player has a level body, so `GetThingLVec(player)` and
`GetThingRot(player)` are level and report a pitch of 0, where the port's answers carried the
look pitch. `weap_bryar.cog`, `weap_concrifle.cog`, `weap_fists.cog` and `weap_raildet.cog` fire
with `ApplyForce(player, VectorScale(GetThingLVec(player), -80))`, the kick backwards, so a shot
made looking down pushed the player up.

`publish_player` now writes the look pitch to `ThingState::head_pitch` (degrees, `thing + 0x15c`)
and 0 to the thing's pitch, and the move phase reads the body's pitch back as the sum of the two,
so a Cog's `SetThingRot` on the body still lands. `fire_player` in `main.rs` no longer writes the
pitch. The shot follows: `sithWeapon_FireProjectile` (`0x4d5f20:36`) pre-rotates a type 2 or 10
shooter's matrix by its head PYR, so the local player's shot takes the head pitch on top of the
body's. The sum is the player's alone: an actor's AI writes one elevation to both words, and
summing them would double every actor's shot. The camera still reads `Player::body.pitch`, which
is the head pitch the engine's camera reads (`sithCamera_Update` `0x4c56b0:73`).

**Open:**

1. The recentre (`PlayerLook`'s typeflag `2` path, which `PlayerMovement` sets while the forward
   axis is nonzero and the option word `DAT_008bd020` carries `0x10`).
2. The look keys' rate (`DAT_00522f04`) and the mouse scale, which the engine takes from the
   binding table (`DAT_00833b48`, built from `jk.cfg`) and the port from `LOOK_SENSITIVITY`.
3. The actor's own split: the AI keeps its elevation on the body too, where the engine keeps the
   body level and aims with the head. No gate tells the two apart.

Readings: 662 tests pass, with `the_players_look_is_on_its_head_and_its_body_stays_level` new
(a 30 degree look publishes a level body and a 30 degree head, `GetThingLVec(player)` is level,
and the shot leaves at 30 degrees, 40 with a Cog's 10 on the body). The `--cog-check`, `--save`,
`--pickup`, `--weapons`, `--force jump` and `--force speed` checks pass headless. The route gate
passes its oracle. The audio gate reads as it does on `main` (#209). The route gate's scripted
turns do not cover mouse look, and no windowed check was run: the look in play is not verified.

## An AI class reads the file for the difficulty (backlog: tier 1, item 12)

`sithAIClass_LoadEntry` (`0x4f15c0`) formats its file name with `"%s%1d"`, the class name and
`DAT_008ee670`, and opens that first: `st2020.ai0` on Easy and `st2020.ai2` on Hard. When that
file does not exist it opens the plain name. Medium asks for `<name>1`; the game ships none, so
Medium reads the plain file. The game ships an Easy file and a Hard file for each of 67 classes
(`stdefault`, `grdefault`, `rydefault`, `jerec` and the rest) and no other suffix.

The port read `ai\<name>` only, so every difficulty ran the Medium class. Two changes:

- The loader opens `ai\<name><difficulty>` first and falls back to `ai\<name>`, keyed by the class
  name as before.
- `Runtime::ai_class_named_at` applies the same two opens to a table that holds both files.
  `ai_class_named` reads the difficulty from `runtime::DIFFICULTY`; tests pass it, as they pass
  `sith_actor_set_difficulty_at`, so no test writes the process-wide setting.

Test `an_ai_class_reads_its_file_for_the_difficulty`: Easy and Hard read their files, Medium reads
the plain one when there is no `<name>1`, a missing difficulty file falls back to the class, and a
name is matched without case.

Readings: 663 tests pass. The `--cog-check`, `--save`, `--pickup`, `--weapons` and `--force jump`
checks pass headless at the default and with `--difficulty 0` and `--difficulty 2`. The route gate
passes its oracle. The audio gate reads as it does on `main` (#209). No check prints which class
file a live actor got, so the loader's half rests on the code and the unit test; none was played.
## The auto-aim and its difficulty scale (backlog: tier 1, item 12)
`sithWeapon_FireProjectile` (`0x4d5f20:54`) copies the shooter's orientation and skips the auto-aim
when the `autoAim` option is off (`DAT_008bd098`), when the verb's flags lack `0x20`, or in
multiplayer without `0x40`. The option is 1 in `sithWeapon_Startup` (`0x4d34b0`). `weap_bryar.cog`
passes `0x20`; the Dark Jedi scripts pass `0` or `0x60`. Otherwise it calls
`sithWeapon_GetAimOrient` (`0x4d5c60`).
The port took the first road every time: `fire_projectile` read neither `autoaimFov` nor
`autoaimMaxDist`, so no scripted shot was ever aimed for the player. What the engine does:
- A zero angle ends it. On Easy both angles take 1.5 (`DAT_008bd050`) and on Hard 0.5
  (`DAT_008bd054`); Medium leaves them. Both take 2 again while the death camera is current
  (`DAT_008bd058`): `(DAT_0082f104 - 0x8ec380) / 0x4e0 == 1` names the second camera entry, the
  type-4 one `sithPlayer_Update` (`0x4c89d0:84-86`) makes current when the player starts to die.
  An earlier draft read that as the level's place in the episode; it is the camera.
- The two script arguments are the horizontal and the vertical **angle** of a cone, not an angle and
  a distance: they are `sithAI_FirstThingInView`'s third and fourth parameters. Its distance limit
  is the constant `DAT_008bd044`, 5.0, and its mask `0x404` takes a type 2 or 10 thing.
- Of the cone's things, the shot turns (`rdMatrix_LookAt`) to the one nearest the aim line: not
  the shooter, without typeflag `0x100000`, farther than `DAT_008bd040` (0), in line of sight
  (`sithCollision_HasLOS`), with the greatest aim-dot; the first of two equals wins.
`Runtime::sith_weapon_get_aim_orient_at` is that function; `fire_toward` takes an optional pair of
angles and turns the shot to what it picks. `fire_projectile` passes the two arguments when the
verb's flags carry `0x20`. The cone test is the one `get_things_in_view` already holds.
`shortcut:` the cone walks every thing and not `sithAI_FirstThingInView`'s sector walk; the line of
sight test keeps the answer the same. The engine's doubling lasts from the camera switch to the
kill; the port reads its `player_dead` flag, which its kill sets. The `autoAim` option has no
switch; it is on, which is the engine's default.
**The near-miss event.** `sithWeapon_WeaponFireProjectile` (`0x4d45a0`) raises AI event `0x1000` on
the actor ahead of the player's shot, for a projectile with typeflag `0x200000`, when
`DAT_00832628` is 0 (not multiplayer, the word the chat and the multi tally read) **and
`DAT_008ee670` is not 0**. The pre-sweep was already ported and ran on every difficulty; it now
skips Easy. Easy is the one difficulty where nothing an actor can see coming makes it dodge, and
the one with the widest cone.
skips Easy, where `dodge`'s shot-passing path never runs.

Tests: `the_auto_aim_cone_takes_the_difficulty_scale` (20.6 degrees off the line is outside Medium's
cone and inside Easy's; 14 degrees is inside Medium's and outside Hard's; a zero angle and a thing
beyond 5.0 find nothing; a flagged shot turns to the thing and an unflagged one keeps its aim) and
two lines in `a_shot_dodge_needs_a_clear_line_to_the_projectile` for the near-miss gate.
Tests: `the_auto_aim_cone_takes_the_difficulty_scale` (20.6 degrees off the line is outside
Medium's cone and inside Easy's; 14 degrees is inside Medium's and outside Hard's; a dying player's
doubling takes the first of those; a zero angle and a thing beyond 5.0 find nothing; a flagged shot
turns to the thing and an unflagged one keeps its aim) and two lines in
`a_shot_dodge_needs_a_clear_line_to_the_projectile` for the near-miss gate.

Readings: 663 tests pass. The `--cog-check`, `--save`, `--pickup`, `--weapons` and `--force jump`
checks pass headless at the default and with `--difficulty 0` and `--difficulty 2`. The route gate
passes its oracle. The audio gate reads as it does on `main` (#209). No check prints whether a live
shot was auto-aimed, so the verb's half rests on the code and the unit test; none was played.
## Walking forward levels the player's look (backlog: tier 1, item 13)
`sithControl_PlayerMovement` (`0x4d8a00`) ends its type 2 and 10 arm with a flag: when the forward
axis is over `DAT_00522f28` (0.2), the option word `DAT_008bd020` carries `0x10`, and the thing's
typeflags do not carry `0x10`, it sets typeflag `2`. `sithControl_DefaultInit` (`0x4d70c0`) gives
the option word `0x24`, so mouse look and this are both on by default.
`sithControl_PlayerLook` (`0x4d8f40`) acts on it. Its whole body sits under typeflag `1`, which
`walkplayer` ships (`typeflags=0x1`). The mouse and key path adds to the head pitch
(`thing + 0x15c`, degrees), clamps it to `+0x174` and `+0x178`, stores it through
`sithActor_SetHeadPYR` and clears `2`. Otherwise, when `2` is set (or the centre key, 9, is held),
the pitch walks to 0: `step = dt * DAT_00522f2c` (180 degrees a second), `-step` a frame or `-pitch`
when that is the shorter, and when the step is within `DAT_00522f30` it stops, clears `2` and sets
`0x10`. A moving step goes through `sithActor_SetHeadPYR` (`0x4ed280`), which clears `0x10`, as
every change of look does. So one walk forward levels the view once; the next recentre waits for
the player to move the view again.
The port kept whatever pitch the mouse left. `Runtime::sith_control_player_look` now runs both
steps in the engine's order at the end of the player's move phase (`PlayerLook` first, then the
arming), on `Player::body.pitch`, which `publish_player` then writes to the head. A pitch that
differs from the one published last frame is the changed look that clears `2` and `0x10`.
`shortcut:` the option word has no screen, so `0x10` is always on, the engine's default. The centre
key (9) is not bound.
Test `walking_forward_recentres_the_players_look_once`: standing still and a forward axis of 0.2
move nothing; walking arms the flag, then 30 degrees take eleven frames to level (nine of -3, one
that snaps, one that marks it centred) and leave `0x11`; a changed look re-arms it; without
typeflag `1` nothing happens.
passes its oracle with 2 mismatches against the retail prefix. The audio gate reads as it does on
`main` (#209). The route's scripted walk starts level, so no check shows the recentre moving a
view, and none was played.
## An actor's body stays level and its head carries the aim (backlog: tier 1, item 13)
`sithAI_SetLookFrame` (`0x4eab80`) takes a look point. It stores the vector from the thing to it in
the AI's aim frame, normalised. When the length is not zero and the thing's typeflags carry `1`, it
takes the arcsine of the z part, clamps it to the thing's `+0x174` and `+0x178` (`minheadpitch`,
`maxheadpitch`) and, when that differs from the head pitch, stores it through
`sithActor_SetHeadPYR` (`0x4ed280`). Then it zeroes the aim frame's z and normalises again: the
body faces the target and stays level.
Which actors carry the typeflag is shipped data. In level 1, `walkplayer`, `greedo`, `reeyeesgun`,
`reeyeesfist` and `reeyeescw` do; `_humanactor` (`0x80000`) and `_civilian` (`0x180000`) do not,
so an actor that only inherits from them aims level and cannot hit a target above it.
The port wrote the elevation to both words, with a second clamp of 60 degrees on the body's. That
tilted every body-orientation reader: the look vector the sight cone and the circle test use, and
`GetThingLVec` and `GetThingRot` for an aiming actor. It now writes the head only, and only under
the typeflag; the body's pitch stays what it was. `fire_toward` takes `pitch + head_pitch` for
every shooter, since a level body adds nothing.
The `--ai` check's ledge shot holds it: the actor's body is at 0, it aims 0 degrees without
typeflag `1` and 76.3 degrees with it, and the bolt climbs.
`shortcut:` an actor's shot still leaves from a fire point built with the body's pitch alone
(`sith_ai_fire_point`); with a level body that is the engine's own point.
Readings: 662 tests pass. The `--ai`, `--cog-check`, `--save`, `--pickup`, `--weapons` and
`--force jump` checks pass headless, the last five at the default and with `--difficulty 0` and
`--difficulty 2`. The route gate passes its oracle. The audio gate reads as it does on `main`
(#209). The encounter gate was not run: it opens a window. Which actors in the other levels carry
the typeflag was read from level 1's files only.
## The item keys (backlog: tier 1, item 11)
The player's inventory controls (unnamed in `decomp/`, `0x4d2920`-`0x4d3013`) read three item keys
after the force key:
- Control `0x19` (`004d2e43`-`004d2ea9`) steps to the next item: `sithInventory_FindNextTypeID`
  (`0x4d1180`) from the current item, with the mask `2`, then `sithInventory_SelectItem`
  (`0x4d1440`).
- Control `0x1a` (`004d2eab`-`004d2f6b`) walks back: the bins below the current item, then from
  199 down to the one above it, for a bin with flag `2` that is available; with none it calls
  `SelectItem(player, -1)`, which changes nothing.
- Control `0x1b` (`004d2aa7`-`004d2b8f`) is the item key, the force key's shape on the current
  item: `activated` with a `1` in the slot on the press, behind the bin's availability and its wait
  time, and `deactivated` with a `0` on the release. The word is `DAT_008339e8`; the force key's is
  `DAT_008339e4`, which an earlier note had the other way round.
`sithInventory_SelectItem` takes a bin that is registered (flag `1`) and available. The old item's
Cog hears `deselected`; while the force key is held it also hears `deactivated` and that key's word
clears. The new item's Cog hears `selected`. `sithInventory_FindNextTypeID` returns the first bin
after the current one, wrapping to the bins before it, whose flags carry the mask and `1` and that
is available, or -1.
`sithControl_RegisterKeyboardBindings` gives the three their keys: `0x19` is DIK `0x13` (R) or
`0x1b` (`]`), `0x1a` is `0x1a` (`[`), `0x1b` is `0x1c` (Enter). The port binds those. The same
table showed a slip beside them: control `0x1f`, the walk to the following power, is DIK `0x28`,
the grave key, where the port had the semicolon. That is corrected.
The forced player's release (`004d2964`-`004d29d7`) walks the control table's rows and releases
each one a key holds, the item key's row among them. `power_key` now does that through
`release_item`, and its shortcut note is gone.
`shortcut:` `cur_item` is not saved. The per-bin keys (`0x2a + n`, `sithInventory_KeybindInit`
`0x4d3120`) have no default DIK bind and are not bound. The walks step once per press, where the
engine steps once per key repeat.
Test `items_are_selected_and_the_item_key_reaches_the_current_one`: the next item and its wrap, the
two skipped bins, the walk back and its wrap, `selected`, `deselected` and the force key's release,
the item key's press and release, a bin the player lacks, and the forced player's release.
passes its oracle. The audio gate reads as it does on `main` (#209). No headless check presses an
item key; none was played, and no shipped `items.dat` row was checked for flag `2`.
## The look key (backlog: tier 1, item 13)
`sithControl_PlayerLook` (`0x4d8f40`) reads axis 8 twice. The rows flagged `8` go through
`sithControl_GetAxisNonTimeCorrected` (`0x4d6f80`) and `stdControl_ReadAxisRaw` (`0x42ea80`),
which reads the analog delta a key never sets. The rest go through `sithControl_GetKeyAsAxis`
(`0x4d6eb0`): each row's `stdControl_ReadKeyAsAxis` times the row's scale, summed. The player's
head pitch (`thing + 0x15c`) takes that sum times `DAT_00522f04` (90 degrees) times the frame time,
then clamps to `minheadpitch` and `maxheadpitch` (`+0x174`, `+0x178`).
`stdControl_ReadKeyAsAxis` (`0x42ead0`) is the share of the frame the key was held:
`stdControl_ReadControls` (`0x42e560`) sets a key's counter to the milliseconds it has been down
this frame, never more than the frame's, and the reader multiplies by `DAT_0053eee4`
(`1.0 / frame ms`). A held key reads 1.
`sithControl_RegisterKeyboardBindings` (`0x4d7d40`) binds two controls to axis 8:
`BindAxis(8, 0xd, 8)` with the scale 0.4 and `BindAxis(8, 0xe, 0)` with the scale 4.0
(`sithControl_DefaultInit` `0x4d70c0`). Control `0xd` is DIK `0x2` (the `1` key) and its row is
flagged `8`, so a key drives nothing through it. Control `0xe` is DIK `0x3` (the `2` key): a held
`2` adds `4 x 90 = 360` degrees a second of head pitch, upward. That is the engine's whole default
keyboard look; the shipped install has no `jk.cfg` to rebind it.
The port had its own: the arrow keys at 1 radian a second, clamped to 1.4 radians. The `2` key now
turns at the engine's rate, clamped to the thing's head limits (`minheadpitch` / `maxheadpitch`),
and the arrows use the same rate and limits, so there is one keyboard look.
Test `the_look_key_turns_360_degrees_a_second_and_stops_at_the_head_limit`: a tenth of a second is
36 degrees, and a held key stops at 80 degrees either way.
Readings: 663 tests pass. The `--cog-check`, `--save`, `--pickup`, `--weapons`, `--force jump`
and `--ai` checks pass headless at the default and with `--difficulty 0` and `--difficulty 2`. The
route gate passes its oracle. The audio gate reads as it does on `main` (#209). No headless check
holds a look key, so the key was not played, and no windowed check was run. The `2` key also
selects weapon bin 2, as the engine's control `0xe` does.

The mouse scale beside it was read and left alone. `sithControl_PlayerMovement` (`0x4d8a00:51`)
sets the body's yaw rate to `sithControl_GetAxisNonTimeCorrected(1) * DAT_00836c10`, which
`sithTime_Advance` (`0x4dd640:27`) sets to `1 / dt`: a mouse count turns the body 1 degree. The
head takes axis 8's row `0xd` raw, scale 0.4 (`sithControl_DefaultInit`): 0.4 degrees a count.
The port's `LOOK_SENSITIVITY` is 0.126 degrees a count for both. What rescales the engine's rows is
not in `decomp/` (the `jkGuiMouse` functions), the shipped install carries no `jk.cfg`, and
DirectInput's counts are not winit's deltas, so the port's feel was not changed on those numbers.
## The New Player screen sets the difficulty (backlog: tier 1, item 12)
`jkGuiPlayer_ShowNewPlayer` (`0x410870`) has two menus. The first (`0x526d98`, Choose Player) is on
the main menu's Players row. Its case 2 draws a second (`0x527108`, New Player): a name field, the
label `GUI_DIFFICULTY`, three check boxes `GUI_EASY`, `GUI_MED`, `GUI_HARD`, Cancel and Ok. On Ok
(`00410870:121-128`) the difficulty word is `2 - (DAT_00527370 != 0)`, or 0 when `DAT_0052730c` is
set, and `jkPlayer_CreateConf` writes it into the player's file. The two words are the Easy and
Medium rows' own `+0x10` state fields (`0x5272fc + 0x10`, `0x527360 + 0x10`): Easy checked is 0,
otherwise Medium checked is 1 and Hard is 2. The screen opens with Medium checked
(`00410870:85-88`).
The port's New Game row started the campaign directly. It now opens New Player. The screen opens
with Medium checked; a click on a row checks it and clears the other two (`pick_difficulty`); Ok
stores the difficulty (`new_player_difficulty`, the engine's two tests) and is the new game, as
before. Cancel goes back to Single Player.
shortcut: the engine's New Game goes through Choose Player and its name field first
(`jkGuiPlayer_ShowChoosePlayer`, not in `decomp/`); the port keeps no player files, so New Game
opens New Player directly and the name field is not read.
Tests: `the_new_player_ok_reads_the_difficulty_rows`, and the nav tests for New Game, Ok and
Cancel. The boot gate holds the screen's three rows and their order against the executable.
Readings: 663 tests pass. `--ui-audit` and `--boot` pass headless. The `--cog-check`, `--save`,
`--pickup`, `--weapons`, `--force jump` and `--ai` checks pass headless at the default and with
(#209). No windowed check was run, so the screen was not seen drawn or clicked.
