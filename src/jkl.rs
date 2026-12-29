//! `.jkl` level parser.
//!
//! Recovered from the shipped levels. The format is plain ASCII with
//! `SECTION: <name>` blocks. Only the blocks needed to draw the world are
//! parsed here:
//!
//!   SECTION: HEADER      - gravity, sky Z, mipmap/LOD distances
//!   SECTION: MATERIALS   - `<idx>: <file>.mat <xTile> <yTile>`
//!   SECTION: GEORESOURCE - colormaps, world vertices, texture vertices,
//!                          adjoins, surfaces
//!   Section: Things      - placed objects
//!
//! Everything else (SOUNDS, AICLASS, cog*, TEMPLATES, ...) is skipped.

use crate::rows::{fields, floats_in, read_names, read_rows};

/// A named template: `<name> <class> key=value ...`
#[derive(Clone)]
pub struct Template {
    pub name: String,
    /// The template this one is `Based On:`, if any: `walkplayer` derives from `_actor`,
    /// which is where `jumpspeed` and `eyeoffset` live.
    pub base: Option<String>,
    /// Every `key=value` pair in the row, in file order.
    pub params: Vec<(String, String)>,
    /// The `model3d=` value, i.e. the `.3do` a placed object of this template uses.
    pub model3d: Option<String>,
    /// The `sprite=` value. Effect templates (`+laserhit`, `+grenade_exp`) use this
    /// instead of a model; nothing *placed* in the shipped levels does, because
    /// sprites are spawned at runtime by the scripts.
    pub sprite: Option<String>,
}

/// One placed `.cog`: the script and the values bound to its symbols, in the
/// declaration order of the script's non-message, non-local symbols.
#[derive(Clone)]
pub struct CogInstance {
    pub script: String,
    pub values: Vec<String>,
}

/// An asset the level references by name, resolved through the archive index.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum AssetKind {
    Model,
    Sprite,
    Keyframe,
    Puppet,
    AiClass,
    SoundClass,
    Cog,
    Sound,
}

impl AssetKind {
    /// File extension this kind resolves to, when the reference omits one.
    pub fn ext(self) -> &'static str {
        match self {
            AssetKind::Model => "3do",
            AssetKind::Sprite => "spr",
            AssetKind::Keyframe => "key",
            AssetKind::Puppet => "pup",
            AssetKind::AiClass => "ai",
            AssetKind::SoundClass => "snd",
            AssetKind::Cog => "cog",
            AssetKind::Sound => "wav",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            AssetKind::Model => "model",
            AssetKind::Sprite => "sprite",
            AssetKind::Keyframe => "keyframe",
            AssetKind::Puppet => "puppet",
            AssetKind::AiClass => "aiclass",
            AssetKind::SoundClass => "soundclass",
            AssetKind::Cog => "cog",
            AssetKind::Sound => "sound",
        }
    }
}

pub struct Asset {
    pub kind: AssetKind,
    pub name: String,
}

/// Cog allocations occur while each world section is read, not in a separate pass.
pub(crate) enum CogAllocation {
    Row(usize),
    Template(usize),
}

#[derive(Default)]
pub struct Level {
    pub vertices: Vec<[f32; 3]>,
    pub texverts: Vec<[f32; 2]>,
    pub surfaces: Vec<Surface>,
    /// `World adjoins`: the portal links between surfaces, in file order. A surface's
    /// `adjoin` indexes this table; `mirror` names the adjoin on the other side.
    pub adjoins: Vec<Adjoin>,
    pub materials: Vec<String>,
    pub colormaps: Vec<String>,
    pub sectors: Vec<Sector>,
    pub things: Vec<Thing>,
    /// `World things` allocates this many slots, independent of the number of rows.
    pub thing_capacity: usize,
    pub templates: Vec<Template>,
    pub assets: Vec<Asset>,
    /// Placed script instances: which `.cog` and the symbol values bound to it.
    pub cogs: Vec<CogInstance>,
    pub(crate) cog_allocations: Vec<CogAllocation>,
    pub gravity: f32,
    pub sky_z: f32,
    /// `Horizon Distance`: the horizon sky's texel reach across half the screen. `sithRenderSky_Open`
    /// (`0x4f2d30`) keeps it as `world + 0xe0`, and `sithRenderSky_Update` (`0x4f2dd0`) divides it by
    /// the camera's projection distance in pixels (`rdCamera_BuildFOV`'s `w / tan(fov / 2)`), which is
    /// the texels a screen pixel of the horizon sky spans.
    pub horizon_distance: f32,
    /// `Horizon Sky Offset`: the horizon sky plane's starting texel offset.
    pub horizon_sky_offset: [f32; 2],
    /// `Ceiling Sky Offset`: the same for the ceiling sky plane.
    pub ceiling_sky_offset: [f32; 2],
    /// `Horizon Pixels per Rev`: how many texels the horizon sky travels per full turn.
    pub sky_pixels_per_rev: f32,
    /// Lowercase `.pup` name -> the parsed puppet, for the puppets the loader read for this level's
    /// templates and placed things. Empty in a level that was not loaded from disk.
    pub puppets: std::collections::HashMap<String, std::sync::Arc<crate::pup::Pup>>,
}

/// A convex room. `center` is inside it by construction, which makes it the one
/// reliable place to put a camera when the surrounding geometry is unknown.
#[derive(Default, Clone)]
pub struct Sector {
    pub flags: u32,
    pub center: [f32; 3],
    pub radius: f32,
    pub colormap: u32,
    /// `(first, count)` into `Level::surfaces`, from the sector's own `SURFACES` row.
    pub surfaces: (usize, usize),
    /// The sector's `VERTICES <n>` rows (`i: <idx>`), its world vertices: what `GetNumSectorVertices`
    /// (`0x4fef30`) counts and `GetSectorVertexPos` (`0x4fef90`) indexes.
    pub vertices: Vec<usize>,
    /// `COLLIDEBOX minx miny minz maxx maxy maxz` — the box the level ships, and the one
    /// `sithIntersect_IsSphereInSector` tests first: a sphere inside it is *inside* the sector with
    /// no surface test at all (`sithIntersect.c:58`). The enclosing `BOUNDBOX` is only the fallback
    /// when no collide box is present; `COLLIDEBOX` must not be overwritten by that substring match.
    pub boundbox: Option<([f32; 3], [f32; 3])>,
    /// `AMBIENT LIGHT <v>` and `EXTRA LIGHT <v>`: what the editor baked into this room. Retail sums
    /// them into the POV pass's ambient (`jkPlayer_DrawPov`), which is why the weapon is as bright as
    /// the room it is held in.
    pub ambient_light: f32,
    pub extra_light: f32,
    /// The sector's ambient loop: `SOUND <wav> <volume>`, played on loop while the
    /// player is in this sector. Most sectors have none.
    pub sound: Option<(String, f32)>,
}

/// One row of the `World adjoins` table: a portal link.
#[derive(Clone, Default)]
pub struct Adjoin {
    /// `SithSurfaceAdjoin::flags`: `0x1` visible, `0x2` allow movement, `0x4` allow sound,
    /// `0x8`/`0x10` player-only/AI-only. Shipped rows are `0x7` (everything on) unless the
    /// opening starts closed, and `SetAdjoinFlags`/`ClearAdjoinFlags` switch bits at run time.
    pub flags: u16,
    /// Index of the adjoin on the other side of the same opening, or `-1`.
    pub mirror: i32,
    /// Mirror distance, used by the engine's reflection pass. Parsed so the field order
    /// is documented; nothing here reflects yet.
    #[allow(dead_code)]
    pub dist: f32,
}

#[derive(Clone)]
pub struct Surface {
    pub material: i32,
    /// Raw `surfflags` word. Which bit marks a sky face is not yet established.
    pub surfflags: u32,
    /// Raw `faceflags` word (`sithSurface + 0x18`, the row's fourth column): what `SetFaceType`
    /// (`0x5006a0`) ORs into. The loader clears its `0x4` bit unless `DAT_008ee668 & 1`; the port
    /// keeps the column as shipped.
    pub faceflags: u32,
    pub geo: i32,
    pub adjoin: i32,
    /// (world vertex, texture vertex or -1)
    pub verts: Vec<(u32, i32)>,
    /// Per-vertex shading scalar baked by the level editor's lightmapper.
    pub intensities: Vec<f32>,
    /// The plane normal the level **ships**, from the `#--- Surface normals ---` block that follows
    /// the surface rows: `sithSurface_ReadSurfacesListText` reads one `"%d: %f %f %f"` line per
    /// surface into `face.normal` (JK.EXE `0x4e5c00`), and every consumer — `IsSphereInSector`, the
    /// collision search, the renderer — uses that field. Deriving it from the vertices was this
    /// port's invention, and its failure mode was silent: collinear first vertices, wrong winding,
    /// and doorways oriented for one side of a shared wall.
    pub normal: [f32; 3],
}

pub enum ThingArg {
    Cog(String),
    Flags(u32),
}

#[derive(Default)]
pub struct Thing {
    pub template: String,
    pub pos: [f32; 3],
    /// The thing's full orientation in degrees: `pitch` about X, `yaw` about Z, `roll` about Y — the three
    /// numbers the row carries after the position (`rdMatrix_Build34(pyr)` in the engine, whose `x/y/z` are
    /// these in order). Only `yaw` was read for a long time, which draws every tilted thing flat.
    pub pitch: f32,
    pub yaw: f32,
    pub roll: f32,
    pub sector: i32,
    /// `thingflags=` — the engine's per-thing state bits.
    pub flags: u32,
    /// Placement `typeflags=` override; `None` retains the inherited template word.
    pub type_flags: Option<u32>,
    /// Explosion flag bits added by placement arguments after the last `typeflags=` override.
    pub explosion_type_flags: u32,
    /// `frame=(x/y/z:pitch/yaw/roll)…` — the thing's keyframe path, written straight
    /// into the level. Doors and lifts are exactly these lists: `MoveToFrame`
    /// interpolates them, and frame 0 is the position above. `.key` files are for
    /// actors.
    pub frames: Vec<[f32; 6]>,
    /// `vel=(x/y/z)`.
    pub vel: [f32; 3],
    /// `aiclass=` on the **placement**, which overrides the template's. Level 1's door room ships
    /// `powerdroid` thing 331 with `aiclass=gonkroam.ai` over its template's `gonk.ai`, and the
    /// roaming variant is the one retail turns with (`RandomTurn`/`Roam`).
    pub aiclass: Option<String>,
    /// Placement `cog=` and `thingflags=` declarations, in argument order.
    pub cogs: Vec<ThingArg>,
}

impl Thing {
    /// `frame=(x/y/z:p/y/r)` → six numbers.
    fn parse_frame(s: &str) -> Option<[f32; 6]> {
        let inner = s.strip_prefix("frame=(")?.trim_end_matches(')');
        // Two spellings ship: a path frame carries its angles (`x/y/z:p/y/r`, what a door or lift is
        // drawn at), and an **actor's** `numframes` list carries the position alone — level 1's 8t88 is
        // `frame=(-4.476/15.877/3.840)`. Dropping the second form left every actor with an empty frame
        // list, which is what `AISetMoveFrame` indexes.
        let (pos, rot) = match inner.split_once(':') {
            Some((pos, rot)) => (pos, Some(rot)),
            None => (inner, None),
        };
        let p: Vec<f32> = pos.split('/').filter_map(|v| v.trim().parse().ok()).collect();
        if p.len() != 3 {
            return None;
        }
        let r: Vec<f32> = rot
            .map(|rot| rot.split('/').filter_map(|v| v.trim().parse().ok()).collect())
            .unwrap_or_default();
        if r.is_empty() {
            // No angles: the actor's frame is a position, and its facing stays what it was.
            return Some([p[0], p[1], p[2], 0.0, 0.0, 0.0]);
        }
        if r.len() != 3 {
            return None;
        }
        Some([p[0], p[1], p[2], r[0], r[1], r[2]])
    }
}

impl Level {
    /// A template's raw parameter, following its `Based On:` chain.
    pub fn template_param(&self, name: &str, key: &str) -> Option<&str> {
        let mut current = name;
        // The shipped chains are at most three deep (`walkplayer` -> `_actor`), so a
        // fixed cut-off is enough and also stops a malformed file from looping.
        for _ in 0..8 {
            let template = self
                .templates
                .iter()
                .find(|t| t.name.eq_ignore_ascii_case(current))?;
            if let Some((_, value)) = template
                .params
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
            {
                return Some(value);
            }
            current = template.base.as_deref()?;
        }
        None
    }

    /// The engine's puppet tables (`thing+0x128`): `(lowercase template name, block)` -> the
    /// block's rows by animation index, each with its key and flags. A `.pup`'s `mode=N` is table
    /// block `N`; the block a thing reads is its armed mode plus 3 in water (`sithPuppet_SetArmedMode`
    /// `0x4e47a0`: `armed + move_mode * 3`), and a block takes the rows it does not define from the
    /// mode its `basedon=` names (`sithAnimClass_LoadPupEntry` `0x4e5180` copies the base mode's 43
    /// slots before the new mode's own rows are read). `sithPuppet_PlayMode` (`0x4e47d0:17-20`) and
    /// `sithPuppet_UpdatePuppet`'s idle arm (`0x4e3de0:50-92`) read a block's slot.
    pub fn puppet_tables(
        &self,
    ) -> std::collections::BTreeMap<(String, u32), std::collections::BTreeMap<usize, (String, u32, u8, u8)>> {
        self.templates
            .iter()
            .filter_map(|t| {
                let name = self.template_param(&t.name, "puppet")?.to_ascii_lowercase();
                let puppet = self.puppets.get(&name)?;
                Some((0..puppet.modes).map(move |m| {
                    let rows = puppet
                        .rows_in_mode(m)
                        .into_iter()
                        .filter_map(|s| {
                            crate::pup::MODE_NAMES.iter().position(|n| *n == s.name)
                                .map(|i| (i, (s.key.to_ascii_lowercase(), s.flags, s.low, s.high)))
                        })
                        .collect();
                    ((t.name.to_ascii_lowercase(), m as u32), rows)
                }))
            })
            .flatten()
            .collect()
    }

    /// Each template's nodes for two puppet joints, or -1 where the puppet names none.
    /// `sithAnimClass_LoadPupEntry` (`0x4e5180`) stores every `joints` line's node at
    /// `0x1040 + 4 * joint`.
    fn joint_nodes(&self, joints: [u8; 2]) -> std::collections::BTreeMap<String, [i32; 2]> {
        self.templates
            .iter()
            .filter_map(|t| {
                let name = self.template_param(&t.name, "puppet")?.to_ascii_lowercase();
                let puppet = self.puppets.get(&name)?;
                let node = |joint: u8| {
                    puppet.joints.iter().find(|(j, _)| *j == joint).map_or(-1, |(_, n)| i32::from(*n))
                };
                Some((t.name.to_ascii_lowercase(), [node(joints[0]), node(joints[1])]))
            })
            .collect()
    }

    /// Each template's saber hilt nodes `[joint 3, joint 4]`: `jkSaber_UpdateLength`
    /// (`0x40b6d0:63-66`) sweeps `+0x104c` (joint 3, `ky.pup`'s "primary weapon fire") and, for a
    /// `0x10` double blade, `+0x1050` (joint 4).
    pub fn saber_nodes(&self) -> std::collections::BTreeMap<String, [i32; 2]> {
        self.joint_nodes([3, 4])
    }

    /// Each template's aim joints `[joint 7, joint 8]` — "aim pitch" and "aim yaw" in `tur1.pup`
    /// and `tur2.pup`: `sithActor_turretfireidk` (`0x4ed3a0`) writes the head pitch into
    /// `+0x105c`'s node and the head yaw into `+0x1060`'s.
    pub fn aim_nodes(&self) -> std::collections::BTreeMap<String, [i32; 2]> {
        self.joint_nodes([7, 8])
    }

    /// A numeric template parameter, following the same chain.
    pub fn template_f32(&self, name: &str, key: &str) -> Option<f32> {
        self.template_param(name, key).and_then(|v| v.parse().ok())
    }

    /// Axis-aligned bounds of the world geometry.
    pub fn bounds(&self) -> ([f32; 3], [f32; 3]) {
        let mut lo = [f32::MAX; 3];
        let mut hi = [f32::MIN; 3];
        for v in &self.vertices {
            for a in 0..3 {
                lo[a] = lo[a].min(v[a]);
                hi[a] = hi[a].max(v[a]);
            }
        }
        if self.vertices.is_empty() {
            ([0.0; 3], [0.0; 3])
        } else {
            (lo, hi)
        }
    }
}

pub fn parse(text: &str) -> Level {
    let mut level = Level {
        gravity: 4.0,
        sky_z: 20.0,
        horizon_distance: 100.0,
        sky_pixels_per_rev: 768.0,
        ..Default::default()
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0usize;

    while i < lines.len() {
        let line = lines[i].trim();
        let lower = line.to_ascii_lowercase();

        if lower.starts_with("section:") {
            i += 1;
            continue;
        }

        // ---- HEADER scalars ------------------------------------------------
        if lower.starts_with("world gravity") {
            if let Some(v) = nth_f32(line, 2) {
                level.gravity = v;
            }
        } else if lower.starts_with("ceiling sky z") {
            if let Some(v) = nth_f32(line, 3) {
                level.sky_z = v;
            }
        } else if lower.starts_with("horizon distance") {
            if let Some(v) = nth_f32(line, 2) {
                level.horizon_distance = v;
            }
        } else if lower.starts_with("horizon sky offset") {
            // `Horizon Sky Offset   0.000000 0.000000`: the plane's starting texel offset.
            if let (Some(x), Some(y)) = (nth_f32(line, 3), nth_f32(line, 4)) {
                level.horizon_sky_offset = [x, y];
            }
        } else if lower.starts_with("ceiling sky offset") {
            if let (Some(x), Some(y)) = (nth_f32(line, 3), nth_f32(line, 4)) {
                level.ceiling_sky_offset = [x, y];
            }
        } else if lower.starts_with("horizon pixels per rev") {
            if let Some(v) = nth_f32(line, 4) {
                level.sky_pixels_per_rev = v;
            }
        }
        // ---- colormaps -----------------------------------------------------
        else if lower.starts_with("world colormaps") {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                if let Some(name) = indexed_name(row) {
                    level.colormaps.push(name);
                }
            }
            continue;
        }
        // ---- world vertices -------------------------------------------------
        else if lower.starts_with("world vertices") {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                let f = floats_in(row, 1, 3);
                if f.len() >= 3 {
                    level.vertices.push([f[0], f[1], f[2]]);
                }
            }
            continue;
        }
        // ---- texture vertices -----------------------------------------------
        else if lower.starts_with("world texture vertices") {
            let n = nth_f32(line, 3).unwrap_or(0.0) as usize;
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                let f = floats_in(row, 1, 2);
                if f.len() >= 2 {
                    level.texverts.push([f[0], f[1]]);
                }
            }
            continue;
        }
        // ---- adjoins ---------------------------------------------------------
        // `World adjoins N` then `num: flags mirror dist` per row. A surface's `adjoin`
        // field indexes this table, and `mirror` names the adjoin on the *other* side of
        // the same portal — which is how two rooms are linked.
        else if lower.starts_with("world adjoins") {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                let f = fields(row);
                let flags = u16::from_str_radix(
                    f.get(1).unwrap_or(&"0").trim_start_matches("0x"),
                    16,
                )
                .unwrap_or(0);
                let mirror: i32 = f.get(2).and_then(|v| v.parse().ok()).unwrap_or(-1);
                let dist: f32 = f.get(3).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                level.adjoins.push(Adjoin { flags, mirror, dist });
            }
            continue;
        }
        // ---- surfaces --------------------------------------------------------
        else if lower.starts_with("world surfaces") {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                if let Some(s) = parse_surface(row) {
                    level.surfaces.push(s);
                }
            }
            // The engine reads a *second* block here (`sithSurface.c:502`): one `idx: nx ny nz` line
            // per surface, and stores it as `surfaceInfo.face.normal`. It is the only normal the
            // engine ever uses, so the port takes it too rather than deriving one.
            let mut read_normals = 0;
            while read_normals < n && i < lines.len() {
                let row = lines[i].trim();
                if row.is_empty() || row.starts_with('#') {
                    i += 1;
                    continue;
                }
                let Some((idx, normal)) = parse_surface_normal(row) else { break };
                if let Some(surface) = level.surfaces.get_mut(idx) {
                    surface.normal = normal;
                }
                read_normals += 1;
                i += 1;
            }
            continue;
        }
        // ---- materials -------------------------------------------------------
        else if lower.starts_with("world materials") {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                level.materials.push(indexed_name(row).unwrap_or_default());
            }
            continue;
        }
        // ---- things ----------------------------------------------------------
        else if lower.starts_with("world things") {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            level.thing_capacity = n;
            i += 1;
            for row in read_rows(&lines, &mut i, usize::MAX) {
                let Some(index) = row.split_once(':').and_then(|(index, _)| index.trim().parse::<usize>().ok()) else { continue };
                if index >= n { continue; }
                if let Some(thing) = parse_thing(row) {
                    level.things.resize_with(level.things.len().max(index + 1), Thing::default);
                    level.things[index] = thing;
                }
            }
            continue;
        }

        // ---- placed scripts ---------------------------------------------------
        else if lower.starts_with("world cogs") {
            // `<index>: <tab> <script> <tab> <symbol values…>`, bound positionally to
            // the script's non-message, non-local symbols in declaration order. A
            // `-1` leaves a thing or sector unbound.
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            // The row's own index **is** the cog's id in the engine, and ids start at **0**: retail's
            // `cogstatus 0` names the row numbered 0 (`00_door.cog`) and `cogstatus 1` the row numbered 1
            // (`00_std_elev.cog`). Pushing in file order gave every script the wrong id - message
            // routing, `getselfcog` and `setmastercog` all ride on it. Place by index instead; a level
            // whose section is contiguous (all observed so far) gets no empty slots.
            let mut rows_found: Vec<(usize, CogInstance)> = Vec::new();
            for row in read_rows(&lines, &mut i, n) {
                let Some((head, rest)) = row.split_once(':') else { continue };
                let index = head.trim().parse::<usize>().unwrap_or(0);
                let mut it = rest.split_whitespace();
                let Some(script) = it.next() else { continue };
                level.cog_allocations.push(CogAllocation::Row(index));
                rows_found.push((
                    index,
                    CogInstance {
                        script: script.to_string(),
                        values: it.map(|v| v.to_string()).collect(),
                    },
                ));
            }
            if let Some(last) = rows_found.iter().map(|(index, _)| *index).max() {
                level.cogs.resize(last + 1, CogInstance { script: String::new(), values: Vec::new() });
                for (index, instance) in rows_found {
                    level.cogs[index] = instance;
                }
            }
            continue;
        }

        // ---- referenced assets -----------------------------------------------
        else if let Some(kind) = asset_kind(&lower) {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            if kind == AssetKind::Sound {
                // Sound rows are bare filenames with no `<index>:` prefix.
                for row in read_names(&lines, &mut i, n) {
                    level.assets.push(Asset { kind, name: row.to_string() });
                }
            } else {
                for row in read_rows(&lines, &mut i, n) {
                    if let Some(name) = indexed_name(row) {
                        level.assets.push(Asset { kind, name });
                    }
                }
            }
            continue;
        }
        // ---- templates -------------------------------------------------------
        else if lower.starts_with("world templates") {
            let n = nth_f32(line, 2).unwrap_or(0.0) as usize;
            i += 1;
            for row in crate::rows::read_block(&lines, &mut i, n) {
                let f = fields(row);
                let Some(name) = f.first() else { continue };
                let mut model3d = None;
                let mut sprite = None;
                let mut params = Vec::new();
                let base = f
                    .get(1)
                    .map(|s| s.to_string())
                    .filter(|s| !s.eq_ignore_ascii_case("none"));
                for kv in f.iter().skip(2) {
                    if let Some((k, v)) = kv.split_once('=') {
                        params.push((k.to_string(), v.to_string()));
                        if k.eq_ignore_ascii_case("model3d") {
                            model3d = Some(v.to_string());
                        } else if k.eq_ignore_ascii_case("sprite") {
                            sprite = Some(v.to_string());
                        }
                    }
                }
                level.cog_allocations.push(CogAllocation::Template(level.templates.len()));
                level.templates.push(Template {
                    name: name.to_string(),
                    base,
                    params,
                    model3d,
                    sprite,
                });
            }
            continue;
        }
        // ---- sectors ---------------------------------------------------------
        else if lower.starts_with("sector") {
            level.sectors.push(Sector::default());
        } else if lower.starts_with("flags") {
            if let Some(s) = level.sectors.last_mut() {
                s.flags = u32::from_str_radix(
                    fields(line).get(1).unwrap_or(&"0").trim_start_matches("0x"),
                    16,
                )
                .unwrap_or(0);
            }
        } else if lower.starts_with("center") {
            if let Some(s) = level.sectors.last_mut() {
                let f = floats_in(line, 1, 3);
                if f.len() == 3 {
                    s.center = [f[0], f[1], f[2]];
                }
            }
        } else if lower.starts_with("ambient light") {
            // `AMBIENT LIGHT <v>`: the sector`s ambient, which is what `rdCamera_SetAmbientLight`
            // hands the POV pass (added to `EXTRA LIGHT`, per `jkPlayer_DrawPov`).
            if let Some(s) = level.sectors.last_mut() {
                s.ambient_light = nth_f32(line, 2).unwrap_or(0.0);
            }
        } else if lower.starts_with("extra light") {
            if let Some(s) = level.sectors.last_mut() {
                s.extra_light = nth_f32(line, 2).unwrap_or(0.0);
            }
        } else if lower.starts_with("radius") {
            if let Some(s) = level.sectors.last_mut() {
                s.radius = nth_f32(line, 1).unwrap_or(0.0);
            }
        } else if lower.starts_with("colormap") {
            if let Some(s) = level.sectors.last_mut() {
                s.colormap = nth_f32(line, 1).unwrap_or(0.0) as u32;
            }
        } else if lower.starts_with("boundbox") || lower.starts_with("collidebox") {
            if let Some(s) = level.sectors.last_mut() {
                let f = fields(line);
                let v: Vec<f32> = (1..7).filter_map(|k| f.get(k).and_then(|x| x.parse().ok())).collect();
                if v.len() == 6 {
                    let bounds = ([v[0], v[1], v[2]], [v[3], v[4], v[5]]);
                    // `COLLIDEBOX` contains `BOUNDBOX` as a substring, and follows it in
                    // the shipped sectors. The engine's `IsSphereInSector` short-circuit
                    // reads the collide box, so it must win over the enclosing bounds.
                    if lower.starts_with("collidebox") || s.boundbox.is_none() {
                        s.boundbox = Some(bounds);
                    }
                }
            }
        } else if lower.starts_with("vertices") {
            // `VERTICES <n>` then `i: <idx>` rows: the world vertices the sector owns, the list
            // `GetNumSectorVertices` (`0x4fef30`) counts and `GetSectorVertexPos` (`0x4fef90`)
            // indexes. Read ahead over exactly `n` rows, as the `world vertices` block is.
            let n = line.split_whitespace().nth(1).and_then(|n| n.parse::<usize>().ok()).unwrap_or(0);
            i += 1;
            let rows = read_rows(&lines, &mut i, n);
            if let Some(s) = level.sectors.last_mut() {
                s.vertices = rows
                    .iter()
                    .filter_map(|row| row.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
                    .collect();
            }
            continue;
        } else if lower.starts_with("surfaces") {
            // `SURFACES <first> <count>`: the sector's slice of the world surface list.
            if let Some(s) = level.sectors.last_mut() {
                let f = fields(line);
                let first = f.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                let count = f.get(2).and_then(|v| v.parse().ok()).unwrap_or(0);
                s.surfaces = (first, count);
            }
        } else if lower.starts_with("sound") {
            // `SOUND <wav> [volume]` inside a sector block. (Section headers start
            // with `Section:`, which the earlier arm matches first.)
            if let Some(s) = level.sectors.last_mut() {
                let f = fields(line);
                if let Some(wav) = f.get(1) {
                    let volume = f.get(2).and_then(|v| v.parse().ok()).unwrap_or(1.0);
                    s.sound = Some((wav.to_string(), volume));
                }
            }
        }

        i += 1;
    }

    level
}


/// Map a `World <list> <n>` header to the asset kind it enumerates.
fn asset_kind(lower: &str) -> Option<AssetKind> {
    // The geometry and sector headers (`world vertices`, `world surfaces`,
    // `world materials`, `world sectors`) must not match here.
    let rest = lower.strip_prefix("world ")?;
    Some(match rest.split_whitespace().next()? {
        "models" => AssetKind::Model,
        "sprites" => AssetKind::Sprite,
        "keyframes" => AssetKind::Keyframe,
        "puppets" => AssetKind::Puppet,
        "aiclasses" => AssetKind::AiClass,
        "soundclasses" => AssetKind::SoundClass,
        "scripts" | "cogs" => AssetKind::Cog,
        "sounds" => AssetKind::Sound,
        _ => return None,
    })
}

/// `n`-th whitespace field parsed as f32 (`n == 0` is the `idx:` token).
fn nth_f32(line: &str, n: usize) -> Option<f32> {
    fields(line).get(n)?.parse().ok()
}

/// `<idx>:\t<name>\t...` -> `name`
fn indexed_name(line: &str) -> Option<String> {
    let f = fields(line);
    let name = f.get(1)?;
    if *name == "mat:" {
        return f.get(2).map(|s| s.to_string());
    }
    Some(name.trim().to_string())
}

/// Surface record:
/// `num: mat: surfflags: faceflags: geo: light: tex: adjoin: extralight:
///  nverts: <vertex,texvert>...  <intensity>...`
fn parse_surface(line: &str) -> Option<Surface> {
    let f = fields(line);
    if f.len() < 11 {
        return None;
    }
    let material: i32 = f[1].parse().ok()?;
    let surfflags = u32::from_str_radix(f[2].trim_start_matches("0x"), 16).unwrap_or(0);
    let faceflags = u32::from_str_radix(f[3].trim_start_matches("0x"), 16).unwrap_or(0);
    let geo: i32 = f[4].parse().ok()?;
    let adjoin: i32 = f[7].parse().ok()?;
    let nverts: usize = f[9].parse().ok()?;
    let start = 10;
    if start + nverts * 2 > f.len() {
        return None;
    }

    let mut verts = Vec::with_capacity(nverts);
    for k in 0..nverts {
        let pair = f[start + k];
        let (v, t) = pair.split_once(',').unwrap_or((pair, "-1"));
        verts.push((v.parse().ok()?, t.parse().unwrap_or(-1)));
    }

    let intensities = (0..nverts)
        .filter_map(|k| f.get(start + nverts + k).and_then(|s| s.parse().ok()))
        .collect();

    Some(Surface { material, surfflags, faceflags, geo, adjoin, verts, intensities, normal: [0.0; 3] })
}

/// `idx: nx ny nz` from the surface-normal block.
fn parse_surface_normal(line: &str) -> Option<(usize, [f32; 3])> {
    let f = fields(line);
    if f.len() != 4 {
        return None;
    }
    let idx: usize = f[0].strip_suffix(':')?.parse().ok()?;
    Some((idx, [f[1].parse().ok()?, f[2].parse().ok()?, f[3].parse().ok()?]))
}

/// `sithExplosion_ParseArg` (`0x4fbbd0`): flags added by an explosion argument.
pub(crate) fn explosion_argument_flags(key: &str) -> u32 {
    if key.eq_ignore_ascii_case("damage") {
        6
    } else if key.eq_ignore_ascii_case("blasttime")
        || key.eq_ignore_ascii_case("force")
        || key.eq_ignore_ascii_case("range")
    {
        2
    } else if key.eq_ignore_ascii_case("maxlight") {
        0x10
    } else {
        0
    }
}

/// `num: template name X Y Z Pitch Yaw Roll Sector [extra...]`
fn parse_thing(line: &str) -> Option<Thing> {
    // `BK_THING_ROW=1`: the raw row, so the keys the engine writes after the sector column can be
    // read without guessing which ones this parser keeps (`thingflags=`, `frame=`, `vel=`).
    if std::env::var_os("BK_THING_ROW").is_some() {
        eprintln!("thing row: {line}");
    }
    let f = fields(line);
    if f.len() < 10 {
        return None;
    }
    // Per-thing state follows the sector column as `key=value` items; `frame=` may
    // repeat, one entry per keyframe.
    let mut flags = 0;
    let mut type_flags = None;
    let mut explosion_type_flags = 0;
    let mut frames = Vec::new();
    let mut vel = [0.0; 3];
    let mut aiclass = None;
    let mut cogs = Vec::new();
    for word in f[9..].iter() {
        if let Some((key, _)) = word.split_once('=') {
            explosion_type_flags |= explosion_argument_flags(key);
        }
        if let Some(v) = word.strip_prefix("thingflags=0x") {
            flags = u32::from_str_radix(v, 16).unwrap_or(0);
            cogs.push(ThingArg::Flags(flags));
        } else if let Some(v) = word.strip_prefix("typeflags=") {
            let v = v.strip_prefix("0x").or_else(|| v.strip_prefix("0X")).unwrap_or(v);
            if let Ok(value) = u32::from_str_radix(v, 16) {
                type_flags = Some(value);
                explosion_type_flags = 0;
            }
        } else if word.starts_with("frame=") {
            if let Some(fr) = Thing::parse_frame(word) {
                frames.push(fr);
            }
        } else if let Some(v) = word.strip_prefix("vel=(") {
            let nums: Vec<f32> =
                v.trim_end_matches(')').split('/').filter_map(|n| n.trim().parse().ok()).collect();
            if nums.len() == 3 {
                vel = [nums[0], nums[1], nums[2]];
            }
        } else if let Some(v) = word.strip_prefix("cog=") {
            cogs.push(ThingArg::Cog(v.trim().to_ascii_lowercase()));
        } else if let Some(v) = word.strip_prefix("aiclass=") {
            let v = v.trim();
            if !v.is_empty() {
                aiclass = Some(v.to_string());
            }
        }
    }
    Some(Thing {
        template: f[1].to_string(),
        pos: [f[3].parse().ok()?, f[4].parse().ok()?, f[5].parse().ok()?],
        pitch: f[6].parse().unwrap_or(0.0),
        yaw: f[7].parse().unwrap_or(0.0),
        roll: f[8].parse().unwrap_or(0.0),
        sector: f[9].parse().unwrap_or(-1),
        flags,
        type_flags,
        explosion_type_flags,
        frames,
        vel,
        aiclass,
        cogs,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Two `frame=` spellings ship: a path frame carries its angles (`x/y/z:yaw/…`, what a door or lift
    /// is drawn at), an actor's `numframes` list is a position alone (level 1's 8t88). The second used to
    /// be dropped, which left every actor's frame list empty — and `AISetMoveFrame` indexes that list.
    /// `AMBIENT LIGHT` and `EXTRA LIGHT` are what retail sums into the POV pass's ambient
    /// (`jkPlayer_DrawPov`), so the parser has to read both or the weapon draws black.
    #[test]
    fn reads_the_sector_lights() {
        let text = "\nSECTORS 1\n\n0: 0 0 0\n  AMBIENT LIGHT 0.75\n  EXTRA LIGHT 0.13\n  RADIUS 4\n";
        let level = parse(text);
        assert_eq!(level.sectors.len(), 1);
        assert!((level.sectors[0].ambient_light - 0.75).abs() < 1e-5, "ambient light not read");
        assert!((level.sectors[0].extra_light - 0.13).abs() < 1e-5, "extra light not read");
    }
    #[test]
    fn collidebox_is_not_overwritten_by_boundbox() {
        let text = "\nSECTOR 0\nBOUNDBOX 0 0 0 10 10 10\nCOLLIDEBOX 1 2 3 4 5 6\n";
        let level = parse(text);
        assert_eq!(level.sectors[0].boundbox, Some(([1.0, 2.0, 3.0], [4.0, 5.0, 6.0])));
    }

    /// The header's sky block, verbatim from `jkl\04escapehouse.jkl`: the plane pass starts at these
    /// offsets and `SlideHorizonSky`/`SlideCeilingSky` move them from there.
    #[test]
    fn reads_the_header_sky_offsets() {
        let text = "\nHEADER\n\n# version and global constant settings\n\nVersion          1\n\nWorld Gravity    4.00\n\nCeiling Sky Z    15.000000\n\nHorizon Distance 100.000000\n\nHorizon Pixels per Rev 768.000000\n\nHorizon Sky Offset   3.500000 -2.000000\n\nCeiling Sky Offset   1.000000 0.500000\n\nMipMap Distances\t1.000000\t8.000000\t16.000000\t32.000000\n";
        let level = parse(text);
        assert!((level.gravity - 4.0).abs() < 1e-6, "gravity not read");
        assert!((level.sky_z - 15.0).abs() < 1e-6, "the ceiling sky z not read");
        assert!((level.horizon_distance - 100.0).abs() < 1e-6, "the horizon distance not read");
        assert_eq!(level.horizon_sky_offset, [3.5, -2.0], "the horizon sky offset not read");
        assert_eq!(level.ceiling_sky_offset, [1.0, 0.5], "the ceiling sky offset not read");
        assert!((level.sky_pixels_per_rev - 768.0).abs() < 1e-6, "the pixels-per-rev not read");
    }

    #[test]
    fn both_frame_spellings_parse() {
        let path = Thing::parse_frame("frame=(1.2/9.65/6.35:0.0/90.0/0.02)").expect("path frame");
        assert_eq!(path, [1.2, 9.65, 6.35, 0.0, 90.0, 0.02]);
        let actor = Thing::parse_frame("frame=(-4.476/15.877/3.840)").expect("actor frame");
        assert_eq!(actor, [-4.476, 15.877, 3.84, 0.0, 0.0, 0.0]);
        assert_eq!(Thing::parse_frame("frame=(1/2)"), None);
    }

    #[test]
    fn placement_typeflags_override_is_optional_and_hexadecimal() {
        let row = "0: actor actor 1 2 3 0 0 0 1";
        assert_eq!(parse_thing(row).unwrap().type_flags, None);
        assert_eq!(parse_thing(&format!("{row} typeflags=0x0")).unwrap().type_flags, Some(0));
        assert_eq!(parse_thing(&format!("{row} typeflags=20")).unwrap().type_flags, Some(0x20));
        assert_eq!(parse_thing(&format!("{row} typeflags=0X80000000")).unwrap().type_flags, Some(0x80000000));
        assert_eq!(parse_thing(&format!("{row} typeflags=bad!")).unwrap().type_flags, None);
        assert_eq!(parse_thing(&format!("{row} actorflags=0x20")).unwrap().type_flags, None);
    }

    #[test]
    fn world_things_capacity_and_sparse_indices() {
        let level = parse("WORLD THINGS 5\n3: enemy name 1 2 3 0 0 0 1\n1: enemy name 4 5 6 0 0 0 1\nend\n");
        assert_eq!(level.thing_capacity, 5);
        assert_eq!(level.things.len(), 4);
        assert!(level.things[0].template.is_empty());
        assert_eq!(level.things[1].pos, [4.0, 5.0, 6.0]);
        assert_eq!(level.things[3].pos, [1.0, 2.0, 3.0]);
    }

    /// A placement can override its template's `aiclass=`; the engine loads the placement's. Level
    /// 1's door powerdroid is the shipped case (`gonkroam.ai` over the template's `gonk.ai`).
    #[test]
    fn a_placement_carries_its_own_aiclass() {
        let text = "\nWORLD THINGS 1\n\n0:\tpowerdroid\tpowerdroid\t1.0\t2.0\t3.0\t0.0\t-15.0\t0.0\t326\taiclass=gonkroam.ai\n";
        let level = parse(text);
        assert_eq!(level.things.len(), 1);
        assert_eq!(level.things[0].template, "powerdroid");
        assert_eq!(level.things[0].aiclass.as_deref(), Some("gonkroam.ai"));
    }

    /// A sector's `VERTICES <n>` list and its `i: <idx>` rows: the world vertices it owns.
    #[test]
    fn a_sector_lists_its_vertices() {
        let level = parse("SECTOR\nVERTICES 3\n0: 6\n1: 5\n2: 4\nSURFACES 0 30\nend\n");
        assert_eq!(level.sectors[0].vertices, [6, 5, 4]);
        assert_eq!(level.sectors[0].surfaces, (0, 30));
    }
}