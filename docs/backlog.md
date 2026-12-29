# Port backlog

Ranked list of what the port still lacks, measured on 2026-12-05 against the engine's verb tables and the
shipped scripts. Read this to pick work when no issue names it. Take the first item, port it from `decomp/`,
hold it with one test, then strike its line here.

## What the numbers are

The table comes from three static sources; the gate run and the unit test named below it are separate.

| Measure | Value | What it covers |
|---|---|---|
| Engine COG verbs registered (`sithCogFunction*_Startup`, `jkCog_RegisterVerbs`) | 450 | every verb a script can call |
| Of those, routed by the port (`Runtime::handles`, the interpreter's early routes or its builtins) | 374 | routed means answered, not correct |
| Absent from the port | 76 | each answers `0.0` and does nothing |
| Absent and called by a shipped script | 10 | the multiplayer scripts: `ctf_main` and the CTF levels' |
| Absent and called by a script a level loads | 10 | placed in a `.jkl` cog list, or attached by `items.dat`'s `cog=` column |
| Absent and called by a story script a level loads | 0 | the campaign: every one is ported |

Regenerate with `python tools/parity/verb-coverage.py` (`--all` lists the never-called verbs too).

**This list and `--cog-check` measure different things.** The gate reads 0 stubbed verb calls on all 34
levels. It counts the unhandled calls its cold-start run reaches (`an_unhandled_verb_call_is_counted_as_unimplemented`
holds that a reached call is counted), so it reaches none of the call sites below: each sits behind a
guard that run leaves closed, or past a wait it does not sit out. Two were read: `06_brokendoor` reaches
`SkipToFrame` only once the door has been opened `numopens` times, and `03_paddlepool` reaches
`ClearSectorFlags` only once both switches are thrown. The gate also runs only the scripts a level
places: the weapon, force and item scripts attached through `items.dat` are outside it (`--weapons`
runs those). The gate's zero is true of what the placed scripts execute with no player; it says
nothing about the call sites.

Two other counts were taken and are **not** coverage figures. By address, `src/` quotes 722 of the 2,401
functions in `decomp/`: the search misses ports that do not quote the address (`sithThing_SetSector`) and
counts doc-comment mentions. Of the 732 unnamed `FUN_`/`LAB_` functions, 519 (71,776 lines) are `rdClip`,
`rdActive` and CRT startup, which Bevy replaces; 154 are COG verb bodies.

## Tier 1: campaign-visible, engine code available

Ordered by what a player notices. "Verified" means the port's code and the shipped script were both read.

1. **The player's lightsaber** (ported, PRs #190, #191 and #192): `saber_swing` is gone, the sweep is
   `jkSaber_UpdateCollision` and the `PlayKey` verb reads its words as the engine does. The ignition and retract
   are ported too (`jkSaber_UpdateLength` `0x40b6d0:8-61`: 0.3 units of blade a second, lit when fully out;
   the blade is no longer tied to `jkDisableSaber`, so a drawn saber shows before its first fire). What
   remains, and it is drawing. A body's lit blade is drawn (`draw_saber_blades`): the extra thing
   callback `sithRender_RenderThing` (`0x4c8070`) runs for every thing flagged `0x200000`
   (`jkPlayer_renderSaberWeaponMesh` `0x405520`), which draws `jkThing + 0x2a8` bit 0 from the hilt
   node (`actor + 0x104c`, a second at `+0x1050` under bit `0x10`) through `rdPolyline_Draw`
   (`0x448b10`): a strip across the view from the node's origin `jkThing + 0xbc` up its second
   axis, and a square at each end. The flag is `jkPlayer_InitThings`' (`00404830`): every player and
   every actor whose typeflags carry `0x200` take it at load, and no template carries it. A blade
   has been seen on screen: Kyle's own, green, in third person at `07yun`, and Yun's there, yellow,
   raised in front of him once his `saberfighting` head (`0x40fabc`) has extended it. What had kept
   every dark Jedi's blade dark was the cog parser: a COG label is a position in one linear code
   array (`sithCogExec_ExecuteMessage`, `0x4e2350`), and the port cut each label's body at the next
   label, so `startup:` sitting directly above `newplayer:` ran nothing. The draw is ported further
   (`draw_saber_blades`, `draw_weapon_meshes`): the strip's walk is `jkSaber_PolylineRand`
   (`0x40b590`) and its reader `rdPrimit3_ClipFace` (`0x447a60`), the texel corners are
   `rdPolyline_NewEntry`'s (`0x448770`), both end squares take the tip material and the strip the
   side's, the second blade of a `0x10` body is drawn from `actor + 0x1050`, and the mesh
   `jkSetWeaponMesh` (`0x40a4f0`) names is drawn at the hilt node (`draw_weapon_meshes`). Boc's
   two purple blades and Kyle's hilt have been seen on screen. The callback draws only while the
   body's geometry mode is above 0 (`thing + 0xf8`, which `SetThingCurGeoMode` `0x5042c0` writes),
   and the port reads the same. Still to do under it: the face's blend, which the port replaces
   with an unlit additive face; and the walk, which the port steps once per update frame where
   retail steps it once per render pass. The first-person weapon is drawn where `jkPlayer_DrawPov`
   puts it, on its own puppet's slots.
   **A question for the blend:** `rdCache_SendFaceListToHardware` (`0x43b1c0`) gives each cached
   face a state word (`0x33`; `| 0x8000` while fog is on or `rdSetColorEffects` (`0x43abb0`) has
   a colour set; `| 0x200` for a textured face; `| 0x400` when the texture info's first flag is set
   and `DAT_0055c7dc + 0x10` is not 0), and `std3D_AddRenderListTrisAttributes` (`0x429c80`) turns
   its bits `0x600` into the Direct3D render states `0x13`, `0x14`, `0x15` and `0x1b`, set to
   `2, 1, 2, 0` when the bits are clear and `5, 6, (2 or 4), 1` when one is set. Which
   `D3DRENDERSTATE_*` are those in the `d3d.h` Jedi Knight was built against? The header is in
   neither the repo nor the image, and its numbering moved between DirectX releases, so whether a
   blade is alpha blended, alpha tested or additive cannot be named from this read.
   The first-person blade is still the plain quad (`saber_blade`): retail's level-14 spawn frame
   (`tools/parity/retail-level14-spawn.png`) shows a blade rising from the bottom, a little left of
   centre and leaning left, with no hand or arm about it.
   **A question for a retail capture:** `jkSaber_Draw` (`0x40b5e0`) draws the first-person blade at
   joint 8 of the POV puppet (its joint array plus `0xf0`), and `sabv.3do` has 7 nodes, so that read
   lands past the array. Where does retail's first-person blade start, and does it follow the mount
   clip? The answer decides whether the port mounts it on `K_Rhand` (joint 5) or elsewhere.
   The original finding:
   An actor's arming is ported too: a live dark Jedi with a saber takes armed mode 2 and the extend
   bit on every pass of `saberfighting` (`0040fabc-0040faec`, `saberfighting_arms_a_live_body_with_its_saber_block`);
   its dead arm (`thingflags & 0x202`) is dead content, `sithAI_Process` (`0x4e9e20`) admitting no `0x202` body.
   one capsule test on click, `SABER_DAMAGE = 35`, a 0.45 s wait, no walls, no blocking. The engine sweeps the
   blade every frame: `jkSaber_UpdateCollision` (`0x40b860`, 265 lines: up to 6 things and 6 surfaces, the
   block branch for actors with typeflag `0x2000`, damage from the script's `jkEnableSaber` argument),
   `jkSaber_UpdateLength` (`0x40b6d0`, ignition and retract), `jkSaber_Enable` (`0x40bfc0`), and the
   defaults of `jkPlayer_InitSaber` (`0x404760`). `cog/weap_saber.cog` passes `jkEnableSaber(player, 50,
   0.15, 0.25)`, and 40, 60 and 160 on its other rows; the port discards the arguments. Size M to L, in
   `src/runtime.rs` and `saber_blade` in `src/main.rs`.
2. **`SkipToFrame`** (ported): the verb `LAB_005027d0` and `sithTrackThing_SkipToFrame` `0x4fa770`, in `decomp/`. Called by
   `06_brokendoor` (06bbarons) and `19_counterweight` with `19_counterweight2` (19b). Size S, a new arm in
   `Runtime::call` beside `jumptoframe`.
3. **`ClearSectorFlags`** (ported): the verb `0x4fedc0`, read from the disassembly. `03_paddlepool`
   (03katarn) clears the water bit as the pool drains and `09_fueltanks` (09fuelstation) moves it
   between layers. The `sithSector_SyncSector` tail is left out, as for `SetSectorFlags`.
4. **`AIJump`** (ported): the verb `0x500d30`, read from the disassembly, over `sithAI_Jump` `0x4eacf0`.
   `11_endlevel` (11gorc) calls it three times, each time with a thing where the verb wants a
   vector, so in the engine none of those jumps. Its `AISetMovePos(gorc, gorcLand)` and
   `AISetLookPos(gorc, gorcLand)` pass a thing too, and both verbs (`0x500cd0`, `0x500e60`) test
   `PopVector`'s answer; the port now does the same.
5. **`GetSurfaceSector`** (ported): the verb `0x4ffec0`, in `decomp/`. `09_fuelexplode` (09fuelstation,
   16a, 16b) spawns each explosion in the surface's sector.
6. **Sector geometry verbs** (ported): `GetNumSectorVertices` `0x4fef30` and `GetSectorVertexPos`
   `0x4fef90`, over the `VERTICES` rows each sector block ships. `16a_randexplosions` (16a, 16b)
   places its explosions with them.
7. **`SetParticleGrowthSpeed`** (ported): `0x504da0`; `force_heal` and `force_absorb` shrink their spheres with it.
8. **`SetCollideType`** (ported): `0x503cb0`; the three Dark Jedi cogs and `kyle.cog` use it to keep a
   pulled weapon's powerup untakeable for 0.3 s.
9. **`SetFaceType`** `0x5006a0` and **`SetSurfaceMat`** `0x500410` (ported, draw included; seen on
   screen with the verbs called by hand, not through the pool's two keyed switches):
   `03_paddlepool` swaps its water face's material and marks it translucent. A changed face leaves
   the level's batches and draws as its own entity, with the level's own material under
   `--level-shader`, and a translucent one at the engine's `0x5a` alpha. **`SetThingCollideSize`** `0x505200`
   is ported: the thing's `+0x30` size, read by the sphere tests.
10. **The auto-switch default** (ported). `Runtime::auto_switch` starts at 3, the word
    `sithWeapon_InitDefaults` (`0x4d3430`) sets (`DAT_008bd084`, the one `sithWeapon_WriteConf` prints
    as `autoSwitch`). `sithWeapon_SelectWeapon` (`0x4d52d0`) clears bit 2 of that word (and of the
    multiplayer one) around its `autoselect` query and restores it; the port now does the same for
    its one word, so the four weapon scripts (`weap_concrifle`, `weap_raildet`, `weap_seqcharge`,
    `weap_thermdet`) that answer `AutoSelectWeapon(player, 1)` with a low priority when
    `!(GetAutoSwitch() & 2)` answer inside that query whatever the default. The earlier note here,
    that the default of 1 kept them out of the automatic switch, was wrong: the mask decides.
    `sithWeapon_ReadConf` (`0x4d6430`) is read in Ghidra, not ported: it takes a player file's
    `autoPickup`, `autoSwitch`, `autoReload`, `multiAutoPickup`, `multiAutoSwitch`, `multiAutoReload`
    and `autoAim` lines into `DAT_008bd080` to `DAT_008bd098` (`sithWeapon_InitDefaults`, `0x4d3430`,
    sets 1, 3, 0 and 0xf, 3, 3, 1), so the defaults are the port's only source. `GetAutoReload`
    (`0x4e1420`) is ported over `Runtime::auto_reload`: 0 by default, so the twenty `pow_*.cog`
    pickups' "Check for Auto Reload" arm stays closed until a player file opens it. `SetAutoReload`
    (`0x4e1460`) is the engine's own copy fault and is ported as it is: `004e1477` stores the argument
    into the **autoPickup** word, so the getter never sees it.
11. **Force-power selection** (ported; **not played**). `Runtime::cur_power` (`playerInfo + 0x1350`) is
    set by `sithInventory_SelectPower` `0x4d3330`, `SelectPowerPrior` `0x4d1a30` and
    `SelectPowerFollowing` `0x4d1b90`: the old power's Cog hears `deselected`, the new one
    `selected`. The "force" key (control `0x20`, DIK `0x21`, F) sends the current power's Cog
    `activated` on the press and `deactivated` on the release, from the player's inventory controls
    (`0x4d2920`-`0x4d3013`, unnamed in `decomp/`). The item keys are ported too: control `0x19` (R
    or `]`) is `sithInventory_FindNextTypeID` `0x4d1180` and `SelectItem` `0x4d1440`, `0x1a` (`[`)
    is the walk back, and the "item" key `0x1b` (Enter) sends the current item's Cog `activated` and
    `deactivated`; `Runtime::cur_item` is the slot. The press arm gates on the bin's wait clock,
    `playerInfo + bin * 0x18 + 0x9c`: `SetBinWait` (`0x4e1690` through `sithInventory_SetBinWait`
    `0x4d32f0`) sets it to `secWait + gameTime` on a registered bin, and the port's `setbinwait`
    is that write. **Not ported, closed on 26 December:** the per-bin keys (`0x2a + n`, one per bin
    with flag `0x100`, from `sithInventory_KeybindInit` `0x4d3120`), which have no default DIK bind;
    the port has no controls menu to bind them in.
12. **Difficulty** (ported). `--difficulty 0|1|2` sets `runtime::DIFFICULTY` (`DAT_008ee670`),
    which the loader's `thingflags` gate, `sithActor_SetDifficulty` `0x4ecb70` (an actor's health
    takes 0.8 on Easy, 1.2 on Hard, at level open) and `GetDifficulty` read. The per-difficulty AI
    class files are ported (#213): `sithAIClass_LoadEntry` `0x4f15c0` opens `<name><difficulty>`, as in
    `st2020.ai0` and `st2020.ai2`, before the plain name. The Easy and Hard aim assist is ported
    (#214, `sithWeapon_GetAimOrient` `0x4d5c60`). The new-player menu's choice is ported (#220,
    `jkGuiPlayer_ShowNewPlayer` `0x410870`): New Game opens the New Player screen (`0x527108`),
    Medium checked as the engine opens it, a click checks that row alone, and Ok sets the difficulty
    from the Easy and Medium rows before the campaign starts. shortcut: no Choose Player screen and
    no player name, since the port keeps no player files. Not seen in a window.
13. **Player look** (the head-pitch split ported; **not played**). The control callback `0x4d8520`, the first
    registered (`jkControl_Startup` `0x402860`), calls `sithControl_PlayerLook` (`0x4d8f40`) on
    every live thing. Mouse X is axis 1, which turns the body (`sithControl_PlayerMovement`
    `0x4d8a00`, the yaw rate at `thing + 0x1ec`). Mouse Y and the look keys are axis 8, which moves
    the head pitch (`thing + 0x15c`, degrees) and clamps it to `minheadpitch` / `maxheadpitch`
    (`+0x174`, `+0x178`). The camera (`sithCamera_Update` `0x4c56b0`) and the fired shot
    (`sithWeapon_FireProjectile` `0x4d5f20`) read that head pitch. The port now does the same:
    the look lives in `ThingState::head_pitch`, the player's body is level (so `GetThingLVec` and
    `GetThingRot` are level, and the weapon Cogs' kick is horizontal), and the shot takes the head
    pitch. The recentre is ported (#215: typeflag `2`, set while the forward axis is nonzero when
    the option word `DAT_008bd020` carries `0x10`, one pass at 180 degrees a second), and so is
    an actor's own elevation (`sithAI_SetLookFrame` `0x4eab80`: the body stays level, the head
    carries the aim, and only for a template whose typeflags carry `1`). The look key is ported:
    `sithControl_PlayerLook` (`0x4d8f40`) adds `keyAxis * DAT_00522f04 (90 degrees) * dt` to the
    head pitch, and the one default key row (`0x4d7d40`: control `0xe`, the `2` key, scale 4.0)
    turns 360 degrees a second to the thing's head limits.
    **Read in Ghidra, not ported.** The option word `DAT_008bd020` is the control profile's
    `flags=%x` line (`sithControl_WriteConf` `0x4d78e0`, `sithControl_ReadConf` `0x4d79a0`),
    `0x24` from `sithControl_DefaultInit` (`0x4d70c0`). The mouse scale is the fourth column of a
    `bind <key> <control> 0x<flags> <scale>` row: `DAT_00833b54` is the first bind of control 0,
    and the shipped `Controls/*.CTL` give both mouse rows `1.000000` (`bind 0 1 0x5`, `bind 1 0
    0x5`). `sithControl_DefaultInit` itself leaves those two scales at 0 (its bind helper
    `0x4d6a30` writes none) and the options screen's sensitivity slider writes them, so a player
    with no profile does not turn with the mouse. The engine's default rows turn the body 1 degree
    a count (`sithControl_PlayerMovement` `0x4d8a00`: `GetAxisNonTimeCorrected(1) *
    `DAT_00836c10`, and `sithTime_Advance` `0x4dd640` sets that to `1 / dt`) and the head 0.4
    degrees a count (axis 8's row `0xd`, scale 0.4). The port reads no profile and counts winit's
    deltas, not DirectInput's, so it keeps `LOOK_SENSITIVITY` until the user says whether the
    defaults should set its feel.

14. **The campaign's decision fork** (ported). The `DECIDE` row after the Maw has no button: the
    GUI's state `0xb` enters on that row (`jkMain_cd_swap_reverify`, `0x403120:99`) and its entry
    callback (`0x4044f0`, in the state table at `0x525478`) runs `jkGuiForce_Show`'s third mode
    (`0x416480`): `jkPlayer_CalcAlignment(0)` (`0x405cf0`) at 0 or more is the light arm (1,
    `gotoA`, `+0x38`), under 0 the dark one (0, `gotoB`, `+0x3c`), handed to
    `jkMain_StartNextLevelInEpisode`. The alignment is -6.25 a dark rank (bins 30 to 33) and 6.25 a
    light one (25 to 28), less 100 times the share of pedestrians killed (72 of 73) on a base of
    +20, clamped to ±100 and stored in bin 75; `jkPlayer_GetAlignment` (`0x406570`) 1 gives
    protection (29) and 2 deadly sight (34), available at rank 3. Nothing in single-player play
    writes bin `0x12` (`jkPlayer_CreateConf` zeroes it; a player file's bins are the only other
    writer), so `jkGetChoice()` stays 0. `Runtime::jk_player_calc_alignment`,
    `jk_player_get_alignment` and `jk_gui_force_decision` are the port, run on a `DECIDE` row alone
    before the carry (`the_episode_fork_follows_the_force_alignment`). The decision screen itself
    (its title names the path) is not drawn.
15. **The force economy** (ported; **not played**). A finished level sets the *carries* bit of its
    row's powers (`jkMain_EndLevel` `0x402eb0` through `sithInventory_SetCarries` `0x4d21e0`: flag
    `0x8` of the bin record, a different bit from the available `0x4`) and writes no amount; the
    level load's `jkPlayer_InitForceBins` (`0x4064e0`) makes a power available exactly when it has a
    rank and that bit. The stars and the rank are the shipped `NN_endlevel.cog` scripts' writes.
    The tally's state (`0x4041a0`) opens the force screen after the tally while the player has a
    star (`0x10` or `0x11` above 0.0), with `jkGuiForce_Show(1, 0, ...)`; the menu's own entry
    (`0x411c30`) passes a 0, and the power row's handler (`0x416250`) returns at once on a 0. A
    click asks only for a pool point and room under four, for any of the twelve powers: the carries
    copies the screen makes are read by no code, and the rank ladder (`jkPlayer_SetAccessiblePowers`
    `0x406860`), the mastery (`0x407040`) and the side lockout (`0x407210`) run only in the second
    mode, whose one caller is multiplayer's character screen (`0x419230`). The decision screen's
    return element (`0x415f70`) then makes the other side's four powers unavailable and gives their
    ranks back to the pool one a second (`0x415e90`), and writes the side into bin `0x12`
    (`0x405cc0`). The savegame's bin record carries the flag word in its second word (`+0x08`).
    Port: `Runtime::inv_carries`, `sith_inventory_set_carries`, `jk_main_end_level`,
    `jk_player_init_force_bins`, the row's `spend_force_point`, `FlowPhase::Force` after the
    tally, the strip in `jk_gui_force_decision`, and the flag word in `inventory_sections`. The
    decision screen's pacing (a rank a second, with its sound) is not drawn.

16. **`FireProjectile`'s sixth argument** (ported; **not seen on screen**). The verb (`0x507650`) pops
    it as a vector and `sithWeapon_FireProjectile` (`004d6041-004d6082`) pre-rotates the aim by it,
    `rdMatrix_PreRotate34` (`0x4419d0`) with the vector's pitch, yaw and roll in degrees, unless it
    is the zero vector. `weap_crossbow.cog` fans its four bolts with `'0 6 0'`, `'0 -6 0'`,
    `'0 12 0'` and `'0 -12 0'`; `weap_repeater.cog` passes `'4.0 0 0'`, `'-2.5 2.5 0'` and
    `'-2.5 -2.5 0'`; `weap_strifle.cog` rolls its own pair, `((Rand() - 0.5) * 5, (Rand() - 0.5) * 5,
    0)`. The port had read the vector's roll as a random cone to roll, and every shipped call leaves
    that at 0, so no scripted shot turned. `fire_projectile` now turns the spawned bolt's velocity
    by the vector (`a_fire_projectile_sixth_argument_turns_the_shot`).

## Tier 1, second pass: the camera, the HUD and the sound

The three subsystems `sithCamera`, `jkHud` and `sithSound` were read whole on 2026-12-25 (98 functions
in `decomp/`: 18 camera, 23 HUD and 57 sound; 61 of the 98 were cited by nothing in `src/`, and the
sixteen `rdCamera_*` files and `rdThing_SetCamera` were sorted with the camera) and compared with the
port, as tier 1 was. Each row names the engine function and lines that own the behaviour, what the
port did instead, and a size (S an afternoon, M a few days). Ordered by what a player notices. The
constants were read from the image, not from a capture. Every row as surveyed is closed since (PRs
#255 to #274, each with a progress-log section), none of it heard or seen in a windowed run; the
last, a question rather than a gap, is answered by a reading in PR #275, and nothing in it is
ported. The row that reading added, the cap's count being a player option, is ported in PR #276.

| Item | Engine | Size |
|---|---|---|
| A sound that is playing fades and stops (ported, PR #255; **not heard on screen**). `ChangeSoundVol(channel, volume, seconds)` and `StopSound(handle, seconds)` reach `sithSoundMixer_FadeVolume`, which stores the change over the time as the channel's rate with a direction bit, or writes the volume at once for a time of 0; `sithSoundMixer_TickPlayingSound` moves the channel's volume by `rate * dt` each frame, writes the buffer's volume times 0.75, and releases the channel when a stop fade lands on 0. The port's channel is `Runtime::sound_volume[handle]`: `advance_sound_fades` moves it and releases a channel `StopSound` flagged, `play_script_loops` and `sound_channels_follow_their_fades` move each playing loop and one-shot with it, and a released channel's player ends. A loop at volume 0 stays spawned, so the shipped force powers' loop (`PlaySoundThing(sound, player, 0.0, -1, -1, 0x81)`, `ChangeSoundVol(channel, 1.0, 0.75)`, `StopSound(channel, 0.1)`) fades in and out. The first channel is 1: the engine's handle is never 0, and a refused play answers 0. Held by `a_script_loop_follows_its_channels_fades_and_stop`, `a_stopped_sound_releases_and_a_refused_play_names_no_channel` and the `PlayingChannel` checks in `static_template_class_cog_is_shared_across_level_things`. Shipped scripts call `StopSound` 38 times and `ChangeSoundVol` 11 times | `sithSoundMixer_FadeVolume` `0x4dc170`, `sithSoundMixer_TickPlayingSound` `0x4dc790:25-72`, the `StopSound` verb `FUN_004ff7d0`, `sithSoundMixer_StopSound` `0x4dce80` | closed |
| Most shipped sound rows take the engine's defaults, and the port read them as zeros (ported, PR #256; **not heard on screen**). `sithSoundClass_LoadEntry` sets `playflags 0x40`, `minRadius 0.5`, `maxRadius 2.5` and `maxVolume 1.0` on every row before the optional columns (`004e67d0:62-65`), so a row with two or three fields keeps the radii and the flag. Of the 1976 rows in the install's 105 `.snd` files, 75 have two fields and 312 have three. `snd::parse` read a missing column as `0`, `0.0`, `0.0`: those 387 rows never faded, and with a maximum radius of 0 the listener's cull (`004dba60:36-47`) refused every non-looping row whose thing was not on the listener, so most of them were silent. It now reads the engine's defaults, and with `0x40` a row plays by position through `sithSoundClass_PlayModeEntry` (`004e6cd0:34-46`) and raises no awareness event. Level 1's audio route plays six one-shots it did not, which retail's trace carries too. Held by `a_short_row_takes_the_engines_defaults` | `sithSoundClass_LoadEntry` `0x4e67d0` | closed |
| The force meter, the battery meter, the field-light lamp and the super states were never fed (ported, PR #257; the live values **not seen on screen**). `jkHud_Draw` draws bin `0xe` clamped to 0..400 on `stFrc.bm` at `(400 - v) * (mips - 1) / 400`, bin `0xd` clamped to 0..200 on `stBat.bm` at `(mips - 1) * v / 200`, `stFieldLite.bm` on the frame `IsInventoryActivated(player, 0x2a)` selects, `stFrcSuper.bm` while `jkGetSuperFlags`'s bit 4 is set, the `ArmorNumsSuper` font for the shield and health numbers under bit 2 and the `AmoNumsSuper` font for the ammo number under bit 1 (`0x407c10:104-220`; the words are set by `jkSetSuperFlags`, `LAB_0040a970`). The port's `Hud` had a field for each and nothing wrote them: the force meter sat at 200 of 400 and the battery at 100 of 200 through a whole level. `Runtime::hud_readings` reads them now, each `ftol` of a registered bin, and `health_follows_damage` copies them into the HUD; `number_font` makes the two swaps. Held by `the_status_bar_reads_the_bins_and_the_super_words` and `a_super_word_swaps_its_number_font` | `jkHud_Draw` `0x407c10` | closed |
| The external camera was the port's own, not the engine's (ported, PR #258; **not seen on screen**). Camera 1 (type 4) sits at the focus's eye offset plus its orientation times `(0, -0.2, 0.06)` (`sithCamera_Startup` `0x4c4de0:13-15`), is turned to look at the focus (`rdMatrix_LookAt`), and is pulled in from the focus to the eye (`SearchSectorInRadius`, radius 0.02, flags `0x2200`) (`sithCamera_Update` `0x4c56b0:111-153`). The port's third person was a 3-unit boom straight back along the aim at eye height, with the body hidden nearer than 0.6 and the velocity lean applied. `camera_placement` now backs off 0.2 along the aim and 0.06 up in the frame of the aim without the shake's angles, looks back at the focus, leans not (`0x4c56b0:82-92` gives the roll to camera mode 1 alone), and `draw_player_body` draws the body at any distance under camera 1: the camera is outside `ky.3do`'s head, and pulled into it the near plane outmatches the head. `BK_CHASE_DIST` still overrides the 0.2. Held by `the_external_camera_backs_off_and_looks_back`, `scripted_focus_is_boomed_in_third_person`, `--controls` and `--camera-pull` | `sithCamera_Update` `0x4c56b0` | closed |
| A sound's gain was fixed when it was requested (ported, PR #259; **not heard on screen**). The engine measures each channel from its thing's current position every frame unless the channel's `0x40` is set (`sithSoundMixer_UpdatePlayingSoundPosition` `0x4dd190:22-46`), and `sithSoundMixer_UpdateSoundPos` then applies the rear pull `(1 + dot * 0.3)` for a sound behind unless the flags carry `0x4`, the ramp `1 - clamp((distance - min) * atan, 0, 1)`, a clamp to 1.5 and the final 0.75, and pans by the listener's right vector (`0x4dcc00:33-62`). A source outside the box of half-size `maxRadius` reads `maxRadius + 1.0` (`0x4dd190:47-56, 86-88`), which the ramp takes to silence, and a one-shot there is freed (`sithSoundMixer_TickPlayingSound` `0x4dc790:96-125`). The port computed distance and facing once, at the request, from the body's position and a two-axis facing, clamped to 1, and nothing panned. `snd::measure`, `snd::volume(…, flags)` and `channel_gain` are the engine's arithmetic now; `sound_channels_follow_their_fades` places each one-shot again every frame and ends it outside its box, `play_script_loops` reads the same functions, and `src/pan.rs` applies the pan in the decoder, since `bevy_audio`'s sink has none. `SoundRequest::flags` carries the channel's flags as `PlaySoundThing` (`0x80`), `PlaySoundPos` (`0x40`) and the class paths store them. Held by `the_distance_is_measured_inside_a_box`, the pan tests, and the per-frame block of `static_template_class_cog_is_shared_across_level_things` | `sithSoundMixer_UpdatePlayingSoundPosition` `0x4dd190`, `sithSoundMixer_UpdateSoundPos` `0x4dcc00` | closed |
| Two details of the placed mixer (ported, PR #273 and PR #274; **not heard on screen**). The listener is the current `sithCamera` (`DAT_0082f104`, written by `sithCamera_SetCurrentCamera` `0x4c5420:19` and `CycleCamera` `0x4c54d0:24`), camera 1 when the external camera is on: `sithSoundMixer_UpdateSoundPos` pans by its first row and takes the forward from its second (`0x4dcc00:40-46`), and `sithSoundMixer_UpdatePlayingSoundPosition` measures from its position at `+0x64` (`0x4dd190:27-36`). The port's is the camera `place_camera` placed (`ListenerFrame`); its aim had been `camera_aim` of a yaw already in radians, and a thing's one-shot had played where the thing was queued, so the player's own steps read behind the listener. A loop out of its box: `sithSoundMixer_TickPlayingSound` releases the buffer when the distance passes `maxRadius` (`0x4dc790:96-107`), and a loop keeps its channel without one until it is back; the port ended and restarted the player as much, and #270 counted it: the cap now skips it. The sector ambient still follows the player's sector, where the engine follows the camera's | `sithSoundMixer_TickPlayingSound` `0x4dc790` | closed |
| The item slot is the engine's (ported, PR #260; **not seen on screen**). The engine shows it for 5000 ms after the player's item walk or power walk changes the current one (`jkHudInv_Draw` `0x4094a0:76-114`; the two words are written at `0x4d2e93`, `0x4d2f58`, `0x4d2fa8` and `0x4d2ff4` of the inventory controls, `0x4d2920`, unnamed in `decomp/`), draws the bracket art the change's class names in `jkHudInv_LoadItemRes` (`forcebrack` for a force power) and advances its frame every 100 ms (`0x4094a0:128-133`), draws the previous and next types at 0x20, 0x40 and 0x60 (`0x4094a0:171-200`, `255-265`), and a count only for a type with word `0x2` from two rounds (`0x4094a0:153-166`). In the shipped `items.dat` that word is the items (`bactatank`, `irgoggles`, the keys), never a weapon (`0x0a4`). The port's `ItemSlot::update` is that frame over `hud::SlotBins`, `Runtime::hud_item_changed` and `hud_power_changed` are the two words, and `draw_item` copies the list. Still the port's own: the clock is the game time, not the platform's, and the hide word `DAT_008339ec`, which only the unbound per-bin keys write (item 11), is not ported | `jkHudInv_Draw` `0x4094a0` | closed |
| The inventory strip lists the engine's bins (ported, PR #261; **not seen on screen**). The engine draws the activated force powers in `items.dat` order (`jkHudInv_InitItems` `0x409c10:19-44`), then the activated items (the word's `0x2`: the keys, the goggles, the field light; never a weapon, `0x0a4`) by bin number, each only while it is activated (`sithInventory_IsInventoryActivated` `0x4d2110`, set by `SetInvActivated` or `ActivateBin`) and has its own art, at most `(height - 0x4c) / 0x1c` of them, `0x1c` apart from `y = 8` at `x = width - 0x20` (`jkHudInv_Draw` `0x4094a0:27-66`, `jkHudInv_LoadItemRes` `0x409cb0:167-168`). The port's `hud::carried` is that list of bins over the runtime's words and activated bits; `draw_carried` copies it and the inventory's selection walks it. A held item no script activates, a bacta tank say, is not in it, as in the engine | `jkHudInv_Draw` `0x4094a0` | closed |
| After 30 seconds without input the camera orbits (ported, PR #262; **not seen on screen**). `sithControl_Update` adds the frame time to `DAT_00835830` on every frame that read no axis or key, while the player is alive, not flagged `0x800000`, and camera state bit 0 is clear; past 30000 ms it makes camera 3 current (`0x4d6c70:13-29`). `sithCamera_SetCurrentCamera` seeds that camera's orbit with the focus's orientation yawed -45 degrees (`0x4c5420:22-34`), and its update puts the eye at the focus plus `(0, 0, 0.05)` plus `orbit * (0, 0.2, 0)`, looks at that point, pulls the eye in (radius 0.02, flags `0x2200`) and turns the orbit about X by 8 degrees a second (`0x4c56b0:154-172`). The first frame with input clears the timer and returns to the cycle camera (`sithCamera_SetCurrentToCycleCamera` `0x4c5590`). The port's `Runtime::sith_control_idle` is that arm, `idle_camera_frame` the `0x20` case over the ported `rdMatrix_BuildRotate34`, `PostMultiply34` and `TransformVector34`, and `SetCameraStateFlags`'s bit 0 its stop. Still the port's own: an unbound key counts as input, and a capture never idles | `sithControl_Update` `0x4d6c70`, `sithCamera_Update` `0x4c56b0` | closed |
| The sector ambient cross-fades (ported, PR #263; **not heard on screen**). On a sector change `sithSoundMixer_Update` fades the old loop out at `2 * volume` a second and frees it at 0, starts the new one at 0 and fades it to the sector's volume, clamped to 1.5, over 0.5 s (`sithSoundMixer_FadeVolume` `0x4dc170`), and fades the same loop at a new volume by the difference (`0x4dc2f0:50-197`). The port now keeps each loop as a mixer channel and steps the fades by the game time; the audio trace keeps the sector's own volume, so no oracle moved | `sithSoundMixer_Update` `0x4dc2f0` | closed |
| A sound across the water line is measured one and a half times as far (ported, PR #264; **not heard on screen**). A channel placed by its thing carries `0x2000` when the thing's sector has the under-water bit (`sector + 0x34`, bit 2; `sithSoundMixer_UpdatePlayingSoundPosition` `0x4dd190:36-42`), and inside its box its distance is times 1.5 when exactly one of it and the camera's sector is under water (`:72-84`); a `0x40` channel keeps the word it had. The port's `channel_gain` takes the two words from `runtime::Runtime::sector_flags`, the listener's from the player's sector | `sithSoundMixer_UpdatePlayingSoundPosition` `0x4dd190` | closed |
| The listener's under-water call is identified (answered in Ghidra, PR #275; nothing ported). When the camera's sector changes, `sithSoundMixer_Update` (`0x4dc2f0:35-44`) calls `stdSound_IA3D_idk` (`0x437540`) with 2.0 when the new sector has the under-water bit and 1.0 when it does not. The method is `IA3d::SetHFAbsorbFactor`: slot 7 (vtable `+0x1c`) of the `IA3d` interface that `stdSound_Startup` (`0x436e80`) queries from the DirectSound object it makes of Aureal's `CLSID_A3d`. It is a setting of that object, not of the listener: the scale of the high frequencies' absorption over distance, whose filter is Aureal's driver's. Nothing is ported: the filter is in no binary that can be read, the retail captures were taken through the Creative shim registered on this machine, whose `SetHFAbsorbFactor` only stores the value, and the port has no A3D | `stdSound_IA3D_idk` `0x437540` | closed |
| A save carries the looping sounds (ported, PR #265; **not heard on screen**). `sithGamesave_SaveCurrentWorld` runs `sithSoundMixer_SyncSounds` (`0x4dd360:12-21`), which writes every looping channel but the sector loop's through the message `sithDSSThing_PlaySound` builds (`0x4f37b0:20-36`): its thing or its place, the sound, the volume and rate it was played at, its flags and its handle. `sithGamesave_RestoreFile` (`0x4dab70:62`) runs `sithSoundMixer_Reset` (`0x4dbf90:18-53`) first, freeing every channel and the sector loop's, and the receiver (`0x4f3870`) replays the saved ones as the `PlaySound*` that started them, handle and all. The port's `BKSL` block carries `Runtime::sound_loops` with each channel's rate, and `Runtime::restore` resets the mixer and replays them; `sound_resets` counts the resets for the app's loop and sector players. Left the port's own: a one-shot a sound class started plays out its length | `sithSoundMixer_SyncSounds` `0x4dd360`, `sithSoundMixer_Reset` `0x4dbf90` | closed |
| A sound class stop frees the thing's channels (ported, PR #266; **not heard on screen**). `sithSoundClass_StopSound(thing, sound)` (`0x4dd080:19-50`) frees every channel bound to the thing (`0x80`) whose sound is the one named, or every channel on it for sound 0, and `sithSoundClass_StopMode` (`0x4e6ca0:11-14`) names the mode's first sound, so a row the mode drew instead plays on. The port's `Runtime::sound_bound` keeps each channel's thing and sound after the app took its request; `KillActor` and `KillPlayer`'s all-modes call, `StopMode` and `FreeThing`'s unbind all read it | `sithSoundClass_StopSound` `0x4dd080` | closed |
| The hurt sound is drawn by the blow's severity (ported, PR #267; **not heard on screen**). `sithSoundClass_PlayMode(thing, mode, severity)` (`0x4e6c10`) takes a severity, not a chance, as the image shows (`fild` of the count, `fmul` with the argument, `__ftol`): `idx = (int)(severity * count)` clamped to `count - 1`, and the list is stepped `idx - 1` times, so the first row serves 0 and 1 and the last is never played; `PlayModeEntry` plays it at 1.0. Its one caller, `sithActor_PlayDamageSoundFx` (`0x4ece90`), fills the severity with `clamp(damage / health * 1.5, 0, 1)` for a blow of 3 or more over 0.01. The port's `Runtime::play_mode_row` is the draw, used by the hurt arm in place of the random walk and the severity-as-volume | `sithSoundClass_PlayMode` `0x4e6c10` | closed |
| The ammo readout counts the engine's table (ported, PR #268; **not seen on screen**). `jkHud_GetWeaponAmmo` (`0x408cc0:13-39`) maps the armed weapon bin (`playerInfo + 0x134c`, which `sithInventory_SetCurrentWeapon` writes) through `[-1, -1, 11, 11, 4, 12, 12, 15, 8, 12, -1]` (`:13-24`); a bin past 10, a `-1` and an empty bin are the marker -999, otherwise `ftol` of the amount, not below 0 (`:25-39`). The port's `jk_hud_get_weapon_ammo` is the readout; `ammo_bin_for_bin` stays for the spend and the `--ammo` probe, which are the scripts' own, and the probe shows this level's cogs name the table's bins | `jkHud_GetWeaponAmmo` `0x408cc0` | closed |
| The POV shake turns on the engine's three axes (ported, PR #269; **not seen on screen**). `sithCamera_Update`'s case 1 (`0x4c56b0:73-103`) adds `SetPOVShake`'s triple, (pitch, yaw, roll), to the head's angles for the local player (`:93-96`), builds the frame from the sum (`rdMatrix_PreRotate34`, `:98`), and moves the eye by the shake's offset through that frame (`rdMatrix_PreTranslate34` of `DAT_008ee5ac`, `:103`); the boom, case 4, reads the head angles alone (`:111-117`). The port's `camera_placement` builds the shaken frame with the ported `rdMatrix_Build34`, `CameraPose::up` carries the frame's up axis so a roll tilts the horizon, and the boom, the death camera, the orbit camera and a capture's shot stay upright. The verb's argument mapping and the decay rates were already the engine's | `sithCamera_Update` `0x4c56b0` | closed |
| The mixer plays at most sixteen sounds at once (ported, PR #270; **not heard on screen**). `sithSoundMixer_sub_4DD3F0` (`0x4dd3f0`) lets a new sound take a buffer while fewer than 16 (`DAT_0054a680`) are in play (`:17`); at the cap it frees, from the mark `DAT_00836c04` on and wrapping to the table's start (`:19-73`), the first channel whose buffer flag `0x20000` is set and whose flags carry none of `0x301` (`:25`), the mark moving past it (`:63`), and refuses the sound when there is none (`:76-78`). The port's `Runtime::take_sound_buffer` runs before any channel is taken, `SoundChannel` carrying the handle and flags; the sector loop counts through `ambient_playing`. The port's own: a one-shot with no wav length counts as ended, and the ambient's own take of a buffer is not modelled | `sithSoundMixer_sub_4DD3F0` `0x4dd3f0` | closed |
| The cap on sounds is the player's `numChannels` (ported, PR #276; **not heard on screen**). `jkGuiSound_Startup` (`0x410d70:16`) reads the registry's `numChannels` into `DAT_0054a680` over its static 16, the count `sithSoundMixer_sub_4DD3F0` (`0x4dd3f0:17`) caps at; the sound setup offers it on a slider that shows the count less 8 (`jkGuiSound_Show` `0x410e70:20`) and stores it back plus 8 (`:33`), so 8 is the least, and `jkGuiSound_Shutdown` (`0x410e30`) saves it. The port's `Runtime::sound_buffers` is 16 from `Runtime::new` and the player's value in the live game, read once a run by `gamepath::num_channels` through `reg query` on the key `wuRegistry_Startup` (`0x50eeb0`) opens, in the 32-bit view; nothing is written, since the port has no sound setup | `jkGuiSound_Startup` `0x410d70` | closed |
| The in-game command line (ported, PR #271; **not seen on screen**). The player's control callback (`LAB_004028e0`, `0x4028fe`-`0x40291e`) opens it on control `0x26`'s key, which `sithControl_RegisterKeyboardBindings` binds to DIK `0x14` (T), for a live player who is not already typing; `jkHud_Chat` (`0x408d80`) sets `DAT_0055d5d0`, under which `stdControl_ReadKey` (`0x42eba0:9`) reads nothing, and prints the prompt `HUD_COMMAND` (`Command: `). `jkHud_SendChat` (`0x408e50`) appends a character up to 127 (`:48-52`), removes on Backspace (`:36-42`), and on Enter runs the line (`:15-35`) through `jkDev_TryCommand`, then `sithConsole_ExeCommand` (`0x4da000`), which lower-cases the line and dispatches its first word. The port's `command_line` is the line, with `Runtime::sith_console_exe_command` behind it for `coords`, `help`, `invul`, `warp` and `activate`; the other controls read nothing while it is open. Not ported: the dev console's commands, the multiplayer tables, Tab's toggle and the debug toggles | `jkHud_Chat` `0x408d80`, `jkHud_SendChat` `0x408e50` | closed |
| The HUD reads its art once (ported, PR #272; **not seen on screen**). `jkHud_Open` (`0x407560`) returns at once when the HUD is already open (`:21-26`), then loads the status bar's bitmaps (`:27-48`) and its fonts (`:59-79`) once each, the 8-bit or the 16-bit name by the screen's depth, with a message box for one that fails; `jkHudInv_LoadItemRes` (`0x409cb0`) loads the item art and `misc\items.dat` once a level. The port's `hud::Art::load` is the one read, held by `UiAssets` from `setup`; `hud::draw_selected`, `draw_item` and `draw_carried` take `&Art` and no GOB, and the item slot's frame step reads `Art::bracket_cells`. The 8-bit pair, for the port's indexed canvas; no frame time was measured | `jkHud_Open` `0x407560` | closed |

**Ported, and checked against the engine in this pass.** Camera: `sithCamera_NewEntry`, `CycleCamera`,
`SetCameraFocus`, `GetPrimaryFocus` and `GetSecondaryFocus`, the POV case of `sithCamera_Update` (the
head's angles, the lean `5 * dot(velocity, right)` clamped to 8 degrees, the eye offset), the death
camera (type `0x40`; the port measures from the eye where the engine measures from `thing + 0xb8`,
0.037 apart), `SetPOVShake`'s verb and decay, `sithCamera_SearchSectorInRadius` as
`collide::camera_pull`, and the projection (FOV 90, near 1/64, far 64). HUD: the status bar's shield
meter and health number, the reticle for a live player in the POV camera, the force target marker, and
`jkHud_Open`'s layout. Sound: `PlaySong`, `StopSong`, `ResumeMusic`, `SetMusicVol`,
`UpdateMusicVolume`, `PlaySound`, `PlaySoundPos`, `PlaySoundThing` (listener cull, replay gate,
awareness arm), `GetThingSoundIdx`, the class `PlayMode*` verbs and `StopMode`, `sithSoundClass_Load`
and `sithSound_Load`'s length.

**Dead in the shipped game** (no caller in `decomp/`): `sithCamera_ResetAllCameras`,
`sithSoundMixer_ClearAll`, `ResumeAll`, `jkHud_Tally`. **Console only**: `sithSoundMixer_SetPitch`,
`GetFromIdx`, `InitFromPath`. **Multiplayer**: `sithSoundClass_SetThingClass`
(`jkDSS_ProcessSetSaberInfo`) and `rdThing_SetCamera` (the setup screen's model). **Plumbing Bevy
replaces**: `sithCamera_Open`, `Close` and `RenderScene`, the sixteen `rdCamera_*` files (attenuation
0.4 and 0.8, the camera's lights), the mixer's open, close, startup, shutdown and buffer loaders,
DirectSound and MCI, `SetVelocity` (Doppler) and `StopAll` (`jk_GameplayLeave`).

**Not read.** Camera: for a `move=path` focus, what the POV case reads at `thing + 0xe4`
(`0x4c56b0:63-70`); whether the port selects the camera again after a restore
(`sithGamesave_RestoreFile` `0x4dab70:104` calls `SetCurrentCamera`); the thing filter in
`sithCamera_SearchSectorInRadius` (collide types 5 and 3 at zero distance, `0x4c6050:37-50`) against
`collide::camera_pull`; and the sixteen `rdCamera_*` files one by one (read as a group: attenuation
0.4 and 0.8, the camera's lights). HUD: the effect of the panels' blit coming after the meters
(`0x407c10:437-442`); `jkHudInv_InputInit`'s control bindings `0x3b` to `0x42` against the port's
keys; `sithOverlayMap_Draw`'s placement; whether `jkHudInv_ItemDatLoad` takes a `cog <path>` pair (the
port reads `cog=` alone); what sets the super-shield and force-surge player words; and `HUD_SCALE = 2`,
which has no scale behind it in `decomp/` (the port cites `jkHud.c:147`). Sound: the `chatter_wav`
draw and `sithSound_FreeUpMemory`'s eviction order.

**The not-read list, read** (the progress log's "The MAP key's overlay map, and the second pass's
not-read list read"). Two rows came out of it: `sithOverlayMap` (`0x4d9180`-`0x4d9c40`), the map the
MAP key draws over the view, was not ported at all and now is (`src/overlay_map.rs`, Tab and `=`/`-`);
and `sithCamera_SearchSectorInRadius`'s thing filter (`0x4c60d9-0x4c60fb`: a thing hit at distance 0
is passed over) is in `collide::camera_passes`. The rest: the `move=path` focus, a restore's camera,
the panels' blit order, `jkHudInv_InputInit`'s F1 to F8, the item table's `cog` pair and the
`chatter_wav` draw are as the port has them or need nothing; the super words are the scripts' own;
`sithSound_FreeUpMemory` has no ceiling to work under in the port. One is the owner's to rule on:
`HUD_SCALE = 2` — the engine copies its panels 1:1, so on a 640x480 canvas retail's panel is 59x60
where the port's is 118x120.

**Checked and are not gaps.** The status bar's meters: the engine draws bin `0xd` on `stBat.bm` at
`(mips - 1) * v / 200` and bin `0x3c` on `stShield.bm` at `(200 - v) * (mips - 1) / 200` (the bitmap
table in `jkHud_Open` at `0x5259e8` names the slots), and the port's `Fill` for `stBat` and `Deplete`
for `stShield` (`src/hud.rs:290-300`) are those two. The sound distance box: its half-size is
`maxRadius` (`PlaySoundPos` `0x4db880:82-84` writes the channel's `+0x1c` from its sixth argument),
and a source outside it reads `maxRadius + 1.0`, the silence `snd::fade` already gives.

## Tier 2: the tracker's own items

The three `shortcut:` comments left in `src/runtime.rs` and `src/main.rs`, and the roadmap rows that
still name a remainder. The rest of the ledger was read and closed in the progress log (the link
mask in #44, the song after a restore, the drag under water, the pit-fall arm, the unplaced shot,
the owner chain, a dead player's controls, the thing life clock, the selection slots at a level open
and in the save, the saber head's blade test):

| Item | Engine | Size |
|---|---|---|
| A turret's aim joints are held: `sithActor_turretfireidk` (`0x4ed3a0`) writes the head pitch into the pitch slot of joint 7's node and the head yaw into the yaw slot of joint 8's (`thing + 0xe8`), and `rdPuppet_BuildJointMatrices` pre-rotates each by it (`0043eeb0:295-298`). The port builds that table from the head each frame it poses a body (`Level::aim_nodes`, `tdo::pose_nodes_pre`), and a turret's parts are rebuilt when its head moves, though its template has no `animclass` and so no keyfile; seen on screen in `10cargo` | `sithActor_turretfireidk` `0x4ed3a0` | closed |
| The reach test's wall crossing is held for both walls the test room gives a polygon. The wall's polygon coverage was never a 2D mask: the test room's two wall faces were wound the other way from the shipped levels, and `sithIntersect_TestSphereFaceHit`'s edge walk reads that order, so a sweep into them recorded nothing | `sithAI_sub_4EB300` `0x4eb300`, its `0x2102` sweep | closed |
| `--walk all`'s nine off-path lines sit under the sweep's own bounds. Every walk now ends resting on the level's floor in its last second: attached to a surface the landing probe also finds under the body, `GetThingHeight` above its plane measured straight up, as the engine's hold keeps it (`LevelGeometry::height_above_surface`, `WalkResult::rested`). The `WALK_OFF_THE_EDGE` drop table, re-recorded on three collision changes, is gone | `sithPhysics_UpdateAttachedThingPhysics` `0x4f7430` | closed |
| A face changed by `SetFaceType` or `SetSurfaceMat` draws from its own entity, laid again with the scene's cel, scroll and light on every rebuild, with the level's own material under `--level-shader` and at the engine's `0x5a` alpha when translucent (`a_changed_face_draws_once_and_is_replaced_when_it_changes_again`, `a_changed_face_takes_the_level_material_under_the_level_shader`); seen on screen | the surface pass of `sithRender_Draw` `0x4c63b0` | closed |
| A face shipped translucent blends in the level's batches at the engine's alpha. `03katarn` has 18 with faceflags `0x2` (eight of `00fwater.mat`, nine of `00fsldge.mat`, one of `dflt.mat`), each the underside of a water surface or an ice ledge. The batch build files them under their own `(sector, material, blending)` key, and they draw with the level's material under either renderer at `0x5a` (`a_translucent_face_batches_apart_from_the_opaque_faces`). Seen on screen from under the water and under the ice. That took the engine's back-face rule too: a face draws only from the side its normal points to (`sithRender_RenderSectors` `004c6c40:86-99`), so the level's materials now cull back faces and `Batch::push_polygon` winds every polygon to the normal the level ships. Left: the engine keeps 32 alpha adjoins a frame, and it draws the room behind such an adjoin through the portal where the port draws the world in place | `sithRender_RenderSectors` `0x4c6c40`, `sithRender_RenderAlphaAdjoins` `0x4c8220`, `rdCache_SendFaceListToHardware` `0043b1c0` | closed |

The AI awareness remainder (row 210) is closed. `sithAIAwareness_ProcessEvent` (`0x4f2c30:37-52`)
re-broadcasts an event through each surface of the sector's list (`sector + 0x2c`, `+0x10` next) to the
surface's adjoined sector (`+0x4`) at strength less the mirror surface's `dist` (`+0x18`). What it
passes as the arrival point is `surface + 0x1c`, which is the `rdFace`'s vertex count
(`puVar3[2] = uVar8`, `sithSurface_ReadSurfacesListText` `0x4e5c00:249`; the arrays follow at `+0x20`
and `+0x24`), not a position. There is no engine value for the port to match, so the port's
re-broadcast keeps the event's own position.

## Tier 3: multiplayer only

`SetTeamScore`, `PlaySoundGlobal`, `AddScoreToTeammembers`, `SetPlayerKills`, `SetPlayerKilled`,
`SetPlayerSuicides`, `SyncThingAttachment`, `GetScoreLimit`, `GetTimeLimit`, `jkStringConcatFormattedInt`
(all `ctf_main.cog`), `ClearSurfaceFlags` (16 calls, all CTF) and `GetColormap` (`c3_fanspuzzle`). The
port has no netcode, so these are gaps only if multiplayer is wanted.

## Checked and not gaps

- `sithSurface_SlideWall` (`0x4efb20`) on a surface whose corners all lie on the first: the engine's
  `do` loop wraps its corner index to 0 and has no other exit, so it spins for ever. The port answers
  no record after one lap.
- A puppet row without `0x20` (`sithPuppet_UpdatePuppet` `0x4e3de0`): the track wraps by its laps and
  holds the slot until the stride changes, in the port as in the engine. The shipped `fidget` rows
  all carry the flag.
- `sithAI_Create` (`0x4e9cb0`) with no class clears the thing's control type (`thing+0x14`). The type
  is read only where an AI block is made or freed (`sithThing_Initialize`, `sithThing_RemoveThing`,
  `sithThing_FreeThing` and the world's two sweeps), and in the port the block is the type.
- `sithPhysics_ResetThingMovement` (`0x4f61a0`) also zeroes the thrust (`thing+0x1ec`) and the walk
  offsets (`thing+0x1f8`). The port's physics has no per-thing thrust, and its `remainder` is a
  `MoveState` field built fresh for each move, so at every caller (the two deaths, the new player, the
  move to a position and the stuck move) the velocity is all there is to zero.
- `sithAI_CanWalk_ExplicitSector` (`0x4eb640`) attach out-parameter: the retail image has two call sites,
  `0x50ad1d` (`sithAI_CanWalk`, third argument 0) and `0x50ae71` in the `jump` handler (`0x50abf0`), which passes a
  stack local that no instruction between that call and the next one reads. No reachable caller uses the value.
- `collide::Solids::step_body`'s `MoveState` carries the walkplayer template's values: every caller simulates the
  walkplayer (the walker's fall probes and the walker tests).
- `PathState::skip`: `sithDSSThing_PathMove` (`0x4f4c60`) writes no flag word, so a thing saved mid-skip steps after
  the restore in the engine as in the port.
- Two engine hangs on degenerate data, which the port leaves instead: the weapon walk's `004d5997-004d59f3` (in
  `0x4d5830`) has no exit while every stop answers -1.0, and a beam trail's zero `elementsize` never advances its loop.
- The auto-aim cone (the port's `sith_weapon_get_aim_orient_at`, over `sithAI_FirstThingInView` `0x4eb790`) walks
  every thing rather than the sectors in view; the line of sight test keeps the answer the same.
- `sithSoundMixer_ResumeMusic(1)` (`0x4db0f0`) after a restore: ported as `Runtime::music_resume`.
- `GetAutoReload` (58 calls, every `pow_*.cog`): `sithWeapon_InitDefaults` sets it to 0, so the port's `0.0`
  is the engine's default. Only the option toggle is missing.
- `GetAutoPickup`: the port starts at 1, the engine's default.
- A killed actor becoming a corpse: present. `sith_actor_destroy_actor` converts it on the next update; the
  engine does it in `sithActor_KillActor` at once.
- `PrintFlex` and `PrintVector`: console debug output.
- Scripts no level loads: `08_spotlight` (`SkipToFrame`), `00_breakingglass` (`GetNumSurfaceVertices`,
  `GetSurfaceNormal`, `GetSurfaceVertexPos`), `vectortest`. They are in `Res2.gob` and placed nowhere.
- `GetFaceLightMode` (`0x5008a0`): routed, answering the mode `SetFaceLightMode` stored or `3`
  (`RD_LIGHTMODE_GOURAUD`). No shipped script calls it; the tool lists it last.
- `jkPlayer_renderSaberTwinkle` (`0x405720`): every 40 ms it asks `sithTemplate_GetTemplate` for
  `_twinkle`, a template neither the engine's defaults nor any shipped `.dat` or `.jkl` defines (the
  levels define `+twinkle`, `sprite=twinkle.spr`), so retail would pass 0 to `sithThing_CreateThingAtPos`,
  which would then read address `0xc`. Its only caller, `jkPlayer_renderSaberWeaponMesh` (`0x405520`),
  reaches it when the saber's flag `0x20` is clear and the word at `DAT_008319a8 + 0x2b8` lacks
  flag `2`.
- `jkPlayer_ResetPowers` (`0x406990`, bins 21 to 34 cleared) and `jkHud_Tally` (`0x4091c0`): reached
  from the multiplayer setup and the multiplayer HUD only.
- `jkHud_idk_time` (`0x4090a0`): a second close of the chat mode (`DAT_00553e94`, cleared as
  `jkHud_Close` `0x407980` and `jkHud_SendChat` `0x408e50` clear it) that no function calls by name.
- A thing's thrust word (`thing + 0x1ec`, the absent `SetThingThrust` `0x504540`): only two writers
  set it, the verb and `sithTrackThing_SkipToFrame` (`0x4fa770:30`); no shipped script calls the
  verb, and the shipped script that calls `SkipToFrame`, `08_spotlight`, is placed nowhere. The rest scale it
  (`sithControl_PlayerMovement` `0x4d8a00:96`, the drag in `sithPhysics_UpdateThingPhysics`
  `0x4f6270:123`, `sithPhysics_UpdatePlayerPhysics` `0x4f6860:112`,
  `sithPhysics_UpdateAttachedThingPhysics` `0x4f7430:349`) or zero it (`sithPhysics_UpdateThing`
  `0x4f5900:18`, `sithPhysics_ResetThingMovement` `0x4f61a0:18`).
- Software renderer (`rdClip`, `rdActive`, `std3D`), DirectPlay and DSS sync, Win32 and GOB plumbing:
  replaced by Bevy or not needed.

## Tier 1, third pass: a census of the engine's functions

Every function in `decomp/INDEX.txt` (2459) was checked for its address in `src/`: 507 are cited. All
from `0x4c0000` up, the engine and the verb bodies, are. The 857 uncited from `0x402000` to
`0x47595f` are the shell, replaced by Bevy or not needed (the menus `jkGui*`, startup and shutdown,
GOB and resource loading, DirectPlay and `jkDSS`, the Smacker cutscenes and credits, the dev
console's drawing, the options `jkGame_Screenshot`, `_Gamma` and `_Screensize*`, the platform's
`std*`, `rd*` and `std3D`), and the gameplay functions read under "Checked and not gaps" above.
The census left three rows. All are closed: the thrust word by its writers, the other two by the
owner's decision of 26 December. Beyond the fourth pass's one remainder (a model's directional term), nothing in this
backlog is open; the multiplayer verbs of tier 3 stay gaps only if multiplayer is wanted.

| Item | Engine | Size |
|---|---|---|
| The player's file is not read. `jkPlayer_ReadConf` reads `player.<name>.plr`: `version`, `diff` (clamped 0 to 2), `fullsubtitles`, `disablecutscenes`, `rotateoverlaymap`, then through `sithWeapon_ReadConf` the weapon options `autopickup`, `autoswitch`, `autoreload` and their multiplayer twins, each a bit mask (`jkGuiGameplay_Show` `0x41c220` shows the bits). With no file the engine keeps `sithWeapon_InitDefaults` (`0x4d3430`): auto pickup 1, auto switch 3, auto reload 0, which are the port's answers to `GetAutoPickup`, `GetAutoSwitch` and `GetAutoReload`. No such file is on this machine, so a retail capture here ran on the defaults. Closed: the port has no options menus and none are wanted, so there is nothing to write the file and no name to find it by | `jkPlayer_ReadConf` `0x404ea0`, `sithWeapon_ReadConf` `0x4d6430` | closed |
| A thing's light and texture modes (`SetThingLightMode` to `SetThingCurTexMode`) and the headlight. A face's light mode is routed (`Runtime::call`'s `setfacelightmode`, `surface.rs`'s `light_modes`); the thing's modes have no render state, and the headlight is the software renderer's (`rdActive_BuildSpans` `0x44be00`). No shipped script calls the verbs. Closed: nothing a script or a capture can see | `rdActive_BuildSpans` `0x44be00`, the verb bodies `SetThingLightMode` to `SetThingCurTexMode` | closed |
| A thing's thrust, the third bullet: not a gap, the word's writers are filed under "Checked and not gaps" | `SetThingThrust` `0x504540` | closed |

## Tier 1, fourth pass: the per-pixel rendering the port drew its own way

The second pass left the renderer's own passes unread. Read now, against the port's level shader:

| Item | Engine | Size |
|---|---|---|
| The sky pass. Ported (#297): a horizon face is a screen texture turned with the view, a ceiling face the line of sight projected onto `z = Ceiling Sky Z` (`sky.rs`, `level.wesl`). The face keeps its own depth where the engine gives it the far plane's or its plane's | `sithRenderSky_*` `0x4f2d30`-`0x4f2f60` | closed |
| The camera's dynamic lights. Ported (#298): a thing's `light` reaches `intensity / 0.8` units and falls off at 0.8 a unit; the port summed it into the sector. The nearest thirty-two lights, not the visible sectors' first thirty-two; the headlight arm left out | `sithRender_BuildVisibleSectorList` `0x4c6650:67-92`, `rdCamera_AddLight` `0x443c80`, `sithRender_BuildDynamicLights` `0x4c79a0` | closed |
| A thing's model takes its sector's light. Ported (#299): the level through the level's ramp as the material's colour, a material of each part's own; the weapon model at the player's. Before, every model was full-bright (`StandardMaterial { unlit: true }`). The engine also shades each model vertex by the dynamic lights: `sithRender_RenderThings` (`0x4c7be0:33-40, 131-150`) sets the ambient per visible sector to `clamp(ambient + extraLight, 0, 1)` and, for a thing with `light > 0`, to `max(that, clamp(light, 0, 1))`; `sithRender_Open` sets lighting mode 3, so `rdModel3_DrawMesh` (`0x446110:100-146`) gathers the lights within `radius + model radius` of the model's centre and `rdLight_CalcVertexIntensities` (`0x44b710`) gives each vertex `sum((intensity - distance * 0.8) * max(0, dot(normal, to_light)))`, cut at 1. The face then draws through the sector's colormap at that level. The weapon model is drawn the same way from the player's sector (`jkPlayer_DrawPov` `0x405520:69`). Port: per-entity materials (`mat_cache` shares one per material name across every thing), a level per thing from its sector, `light_scale` as the level's ramp, the directional term from `lights::LightList` | `sithRender_RenderThings` `0x4c7be0`, `rdLight_CalcVertexIntensities` `0x44b710` | the directional term open |

## Read, not ported

The 66 absent verbs no shipped script calls were decompiled whole in Ghidra. Each is a field getter
or setter, and what a port needs sorts them:

- No new state: ported. `GetNumSurfaceVertices` first; then the thing, sector, surface and world
  fields (`the_thing_field_verbs_read_and_write_the_fields_the_engine_names`,
  `the_sector_surface_and_world_verbs_read_the_fields_the_engine_names`); then the inventory and
  thing words, the surface light, the material cel, the attach and the sound class (`GetInvMin`,
  `GetInvCog`, `SetInvFlags`, `GetThingTemplateCount`, `SetThingType`, `SetThingClassCog`,
  `Get/SetThingCaptureCog`, `GetThingRespawn`, `GetParticleGrowthSpeed`, `GetCollideType`,
  `GetColormap`, `Get/SetSurfaceLight`, `Get/SetMaterialCel`, `AttachThingToSurf`,
  `PlaySoundClass`: `the_inventory_and_thing_word_verbs_move_the_engine_fields`,
  `the_surface_material_attach_and_sound_verbs_run_the_engine_paths`).
- Fields the port has no render state for: a thing's and a face's light and texture modes
  (`SetThingLightMode` to `SetThingCurTexMode`, `GetFaceTexMode`/`SetFaceTexMode`), and
  `Get/SetHeadLightIntensity`: the headlight (`thing + 0x194`) that the software renderer adds to
  each span's light (`rdActive_BuildSpans`, `0x44be00`) and `sithRender_BuildVisibleSectorList:76-87`
  makes a camera light of, at the thing's `+0x188`; the port's camera lights
  (`Runtime::camera_lights`) leave that arm out with them.
- `SetThingGeoMode` (`0x5041a0`) writes the desired mode (`thing + 0xcc`) that `jkSetInvis`
  (`0x40a730`) copies to the drawn one (`+ 0xf8`); the port's `SetThingCurGeoMode` writes the drawn
  mode itself.
- `SetThingThrust` (`0x504540`): the physics thrust (`thing + 0x1ec`) the engine's movers write and
  `sithPhysics_UpdateThingPhysics` (`0x4f6270`) reads; the port's physics has no per-thing thrust.
- `Get/SetParticleSystemSize`: `rdParticle_New` reads the size once, at creation
  (`sithParticle_Initalize`, `0x4f1da0`), so a later setter changes nothing drawn.
  `Get/SetParticleTimeoutRate`: a word only `sithParticle_ParseArg` (`0x4f1a60`) writes.
- `GetThingModel` (`0x5039b0`): the model's joint array pointer (`rdModel3 + 0x20`) pushed as an int,
  which no script can read back.
- Multiplayer: the player, score, team, backpack and sync verbs (`0x4e0d40` to `0x4e1490`,
  `SyncThingState`, `SyncSector`, `ReleaseThing`) and the ten a CTF script calls.
- Debug and tooling: `heapNew`/`heapSet`/`heapGet`/`heapFree`, the sub-mode and debug-mode flag
  words, `GetSithMode`, `GetGameTime`, `Reset`, `ParseArg`, `LoadKeyframe`, `LoadModel`, `Rotate`,
  `AIGetMovePos`, `IsAITargetInSight`, `jkSetForceSpeed`, `jkSetInvis`, `jkSetInvulnerable`,
  `jkStringConcatFormattedFlex`.

The unnamed functions outside the renderer are counted (a Ghidra census of `decomp/INDEX.txt` against the
verb tables). Of the 769 `FUN_`/`LAB_` entries before this round, 194 are COG verb bodies, 403 the
renderer's and the CRT's, 160 the platform layer's (DirectSound and the `std*` file, GOB, bitmap and
config code from `0x475960` to `0x4bffff`, which the port replaces) and 12 the engine's own: the COG
string pool's load and free (`0x40a0f0` reads `misc\cogStrings.uni`, `0x40a0d0` frees it), three
single-caller helpers of `0x4237b0` (`0x424750`, `0x424bc0`, `0x424e80`), six 2834-byte table entries
from `0x4c0370` to `0x4c3b10` that nothing calls, and one unregistered verb body (`0x5022b0`, a
create-at-position-with-angles that no table names).

`SithSound`, `sithCamera` and the HUD are read: their gaps are the second pass of tier 1 above, with
what was ported, dead, replaced and left unread.