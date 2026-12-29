//! `sithOverlayMap` (`0x4d9180` to `0x4d9c40`): the map the MAP key draws over the view.
//!
//! The spec is the decompiled engine: the toggle and the two zooms, the flood through the rooms
//! the renderer has drawn, the edge test and the draw, each cited at its place. The player's
//! control callback reads the three keys (`0x4d89ab`-`0x4d89f3`, unnamed in `decomp/`): the MAP
//! control `0x21` on the press toggles the map, INCREASE `0x22` and DECREASE `0x23` zoom while
//! held; `sithControl_RegisterKeyboardBindings` (`0x4d7d40`) binds them to DIK `0xf` (Tab),
//! `0xd` (`=`) and `0xc` (`-`).
//!
//! What the map shows: the edges of every **walkable** surface (`surfflags & 1`, the bit the
//! floor gate reads) in every room the renderer has drawn (`SITH_SECTOR_SEEN`, `0x4000`), flooded
//! from the player's room through openings; an edge is drawn where it meets a wall of its own
//! room (kind 1), hidden where the floor runs on into the next room (0), and drawn three bands
//! brighter when it meets nothing at all, a ledge (2). The colour is the band of the far
//! vertex's height above or below the player: five bounds at `0x525970`, 0.2, 0.4, 0.8, 1.0 and
//! 2.0 units, in palette indices 1 to 5 (`DAT_00525988`); past 2.0 a walled edge draws dotted
//! (the stipple `0xcccccccc`) and a ledge's not at all. The player is a circle of palette 6,
//! `size` across, with a line of 7 for the facing. `jkHud_Open` (`0x407560:117-128`) fills the
//! block `sithOverlayMap_Startup` (`0x4d9180`) copies: those bounds and colours, `6` and `7` for
//! the player, and `rotateoverlaymap` (`DAT_00860764`, 1 by default), under which the map turns
//! with the camera's yaw so the facing is up. The map is drawn from the canvas's centre at
//! `100.0` units to a world unit (`DAT_0054a5e0`), zoomed in steps of
//! `(scale - 10) * 0.003448 * 20`, never less than 1, between 10 and 300 (`0x4d91f0`, `0x4d9260`).
//!
//! Left out, as dev flags the port does not carry: `DAT_008ee674` bit 2 draws every room, and its
//! `0x4c` bits the things on the map (`0x4d9b9f-0x4d9c2e`); the player-colour table is the
//! multiplayer team game's.

use crate::collide::Portal;
use crate::jkl;
use crate::ui::Canvas;

/// `DAT_00525970`: the bands' upper bounds, in units above or below the player.
const BANDS: [f32; 5] = [0.2, 0.4, 0.8, 1.0, 2.0];
/// `DAT_00525988`: the palette index of each band.
const BAND_COLOURS: [u8; 5] = [1, 2, 3, 4, 5];
/// `jkHud_Open`'s `_DAT_00552c84`/`_DAT_00552c88`: the player's circle and facing line.
const PLAYER_CIRCLE: u8 = 6;
const PLAYER_LINE: u8 = 7;
/// The far band's stipple (`0xcccccccc`, the draw's seventh argument): two on, two off.
const FAR_STIPPLE: u32 = 0xcccc_cccc;
/// `sithOverlayMap_ZoomOut`'s floor and `ZoomIn`'s ceiling: `0x522f38` and `0x522f48`.
const SCALE_MIN: f32 = 10.0;
const SCALE_MAX: f32 = 300.0;
/// `0x522f3c`, `0x522f40` and `0x522f44`: a step is the distance from the floor times these two,
/// and at least this.
const ZOOM_RATE: f32 = 0.003_448_276;
const ZOOM_SPAN: f32 = 20.0;
const ZOOM_MIN_STEP: f32 = 1.0;
/// `rdPrimit2_DrawClippedCircle`'s fifth argument (`0x41a00000`): the arc a segment spans.
const CIRCLE_STEP_DEG: f32 = 20.0;
/// `SITH_SECTOR_SEEN` (`0x4000`): the renderer latched the room.
const SEEN: u32 = 0x4000;
/// A sector flag `0x10` draws no surface and lets the flood through (`0x4d951f-0x4d9527`).
const SECTOR_NO_EDGES: u32 = 0x10;

/// What one draw of the map did, for a check to read.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MapStats {
    /// Rooms the flood reached.
    pub sectors: usize,
    /// Edges drawn.
    pub edges: usize,
}

/// The overlay map's state: `DAT_008358c4` (on), `DAT_0054a5e0` (the scale), `DAT_00860764`
/// (`rotateoverlaymap`) and the flood's visited stamps (`sector + 0x8c` against the render tick
/// `DAT_008ee678`, which `sithAdvanceRenderTick` moves on each draw).
#[derive(Debug, Clone)]
pub struct OverlayMap {
    pub on: bool,
    rotate: bool,
    scale: f32,
    tick: u32,
    visited: Vec<u32>,
}

impl Default for OverlayMap {
    fn default() -> Self {
        Self { on: false, rotate: true, scale: 100.0, tick: 0, visited: Vec::new() }
    }
}

impl OverlayMap {
    /// `sithOverlayMap_ToggleMap` (`0x4d91d0`).
    pub fn toggle(&mut self) {
        self.on = !self.on;
    }

    /// `sithOverlayMap_ZoomIn` (`0x4d91f0`): one step nearer while the map is on, held at 300.
    pub fn zoom_in(&mut self) {
        if !self.on {
            return;
        }
        let step = zoom_step(self.scale);
        self.scale = if SCALE_MAX <= self.scale + step { SCALE_MAX } else { self.scale + step };
    }

    /// `sithOverlayMap_ZoomOut` (`0x4d9260`): one step farther while the map is on, held at 10.
    pub fn zoom_out(&mut self) {
        if !self.on {
            return;
        }
        let step = zoom_step(self.scale);
        self.scale = if self.scale - step <= SCALE_MIN { SCALE_MIN } else { self.scale - step };
    }

    /// The current scale, for a check.
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// `sithOverlayMap_Draw` (`0x4d92c0`): the map over the canvas's centre from the player's
    /// room, as the engine draws it while its flag is set. `portals` is `collide::LevelGeometry`'s
    /// per-sector opening list (the engine's `sector + 0x2c`), `sector_flags` the runtime's sector
    /// words, `yaw` the current camera's as `rdMatrix_ExtractAngles34` reads it (`:41`).
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &mut self,
        canvas: &mut Canvas,
        palette: &[[u8; 3]; 256],
        level: &jkl::Level,
        portals: &[Vec<Portal>],
        sector_flags: &[u32],
        player: [f32; 3],
        size: f32,
        sector: usize,
        yaw: f32,
    ) -> MapStats {
        let mut stats = MapStats::default();
        if !self.on {
            return stats;
        }
        self.tick = self.tick.wrapping_add(1);
        self.visited.clear();
        self.visited.resize(level.sectors.len(), 0);
        // `rdCanvas_NewEntry` (`0x443ac70`): the canvas's `+8`/`+0xc` are its clip rect's centre.
        let centre = [(canvas.width / 2) as i32, (canvas.height / 2) as i32];
        let clip = [0, 0, canvas.width as i32 - 1, canvas.height as i32 - 1];
        // `rdMatrix_BuildRotate34(0, -camYaw, 0)` (`:32-35`), applied to the edges and the facing
        // only under `rotateoverlaymap` (`DAT_008358a8`).
        let frame = yaw_frame(-yaw);
        let view = View { player, scale: self.scale, centre, frame: self.rotate.then_some(frame) };
        let mut flood = Flood { canvas, palette, level, portals, sector_flags, view, stats: MapStats::default() };
        flood.sector(sector, &mut self.visited, self.tick);
        stats = flood.stats;

        // The player (`:70-76`): a circle of `size * scale`, then the facing (`:77-96`).
        let radius = size * self.scale;
        circle(canvas, palette, centre, radius, clip, PLAYER_CIRCLE);
        let facing = match self.rotate {
            true => [centre[0], centre[1] - (radius + radius).trunc() as i32],
            false => {
                let d = transform([0.0, -(radius + radius), 0.0], frame);
                // `fsub -0.5` then `__ftol`: half rounded up.
                [centre[0] + (d[0] + 0.5).trunc() as i32, centre[1] + (d[1] + 0.5).trunc() as i32]
            }
        };
        canvas.line(centre, facing, palette, PLAYER_LINE);
        stats
    }
}

/// The zoom's step (`0x4d91f5`, `0x4d9265`).
fn zoom_step(scale: f32) -> f32 {
    ((scale - SCALE_MIN) * ZOOM_RATE * ZOOM_SPAN).max(ZOOM_MIN_STEP)
}

/// `rdMatrix_BuildRotate34(0, yaw, 0)`: the engine's rows (`0x441930`), pitch and roll zero.
fn yaw_frame(yaw: f32) -> [[f32; 3]; 3] {
    let (s, c) = yaw.to_radians().sin_cos();
    [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]
}

/// `rdMatrix_TransformVector34Acc` (`0x441f10`): `v` through the frame, each output the dot of
/// `v` with a column.
fn transform(v: [f32; 3], m: [[f32; 3]; 3]) -> [f32; 3] {
    [0, 1, 2].map(|k| v[0] * m[0][k] + v[1] * m[1][k] + v[2] * m[2][k])
}

/// One draw's fixed inputs.
struct View {
    player: [f32; 3],
    scale: f32,
    /// The canvas centre the map is drawn from, `(cx, cy)`.
    centre: [i32; 2],
    /// The yaw frame under `rotateoverlaymap`, else `None`.
    frame: Option<[[f32; 3]; 3]>,
}

impl View {
    /// A world vertex to the canvas (`0x4d9666-0x4d976e`): the offset from the player, turned
    /// under the flag, times the scale, rounded **down** (`fldcw [0x860802]` before each
    /// `fistp`), the canvas's y counting down.
    fn project(&self, v: [f32; 3]) -> [i32; 2] {
        let d = [v[0] - self.player[0], v[1] - self.player[1], v[2] - self.player[2]];
        let d = match self.frame {
            Some(frame) => transform(d, frame),
            None => d,
        };
        [self.centre[0] + (d[0] * self.scale).floor() as i32, self.centre[1] - (d[1] * self.scale).floor() as i32]
    }
}

/// `sithOverlayMap_DrawSector` and `DrawSectors` over one canvas.
struct Flood<'a> {
    canvas: &'a mut Canvas,
    palette: &'a [[u8; 3]; 256],
    level: &'a jkl::Level,
    portals: &'a [Vec<Portal>],
    sector_flags: &'a [u32],
    view: View,
    stats: MapStats,
}

impl Flood<'_> {
    /// `sithOverlayMap_DrawSectors` (`0x4d9500`): a room once a draw (`+0x8c` against the tick),
    /// and only one the renderer has drawn (`0x4000`); any room under the dev flag, which the port
    /// does not carry. The flood runs on through the openings when the room drew or has no edge.
    fn sector(&mut self, sector: usize, visited: &mut [u32], tick: u32) {
        let Some(&flags) = self.sector_flags.get(sector) else { return };
        if visited.get(sector).is_some_and(|&stamp| stamp == tick) || flags & SEEN == 0 {
            return;
        }
        if let Some(stamp) = visited.get_mut(sector) {
            *stamp = tick;
        }
        self.stats.sectors += 1;
        let drew = if flags & SECTOR_NO_EDGES == 0 { self.edges(sector) } else { true };
        if !drew {
            return;
        }
        let adjoins: Vec<usize> = self.portals.get(sector).into_iter().flatten().map(|portal| portal.adjoin).collect();
        for far in adjoins {
            self.sector(far, visited, tick);
        }
    }

    /// `sithOverlayMap_DrawSector` (`0x4d9560`): the walkable surfaces' edges (`:38-106`), and
    /// whether the flood goes on (`:108-330`): when a line landed on the canvas; or when none did
    /// but the room's centre, by its radius and unturned, still touches the clip rect; or when the
    /// room has no walkable surface at all.
    fn edges(&mut self, sector: usize) -> bool {
        let mut drew = false;
        let mut any_edge = false;
        let (level, portals) = (self.level, self.portals);
        let (first, count) = level.sectors[sector].surfaces;
        let surfaces = level.surfaces.get(first..first + count).unwrap_or_default();
        for (offset, surface) in surfaces.iter().enumerate() {
            if surface.surfflags & 1 == 0 || surface.verts.is_empty() {
                continue;
            }
            let n = surface.verts.len();
            for i in 0..n {
                let (a, b) = (surface.verts[i].0, surface.verts[(i + 1) % n].0);
                let kind = can_draw_edge(level, portals, sector, first + offset, a, b);
                if kind == 0 {
                    continue;
                }
                any_edge = true;
                let (Some(va), Some(vb)) = (level.vertices.get(a as usize), level.vertices.get(b as usize)) else {
                    continue;
                };
                let Some((colour, stipple)) = band((vb[2] - self.view.player[2]).abs(), kind) else {
                    continue;
                };
                let (pa, pb) = (self.view.project(*va), self.view.project(*vb));
                drew |= self.canvas.line_masked(pa, pb, self.palette, colour, stipple);
                self.stats.edges += 1;
            }
        }
        if !drew {
            // `:109-124`: the centre by the radius, in the canvas's clip rect.
            let room = &level.sectors[sector];
            let radius = (room.radius * self.view.scale).floor() as i32;
            let [cx, cy] = self.view.centre;
            let sx = cx + (room.center[0] * self.view.scale).floor() as i32;
            let sy = cy - (room.center[1] * self.view.scale).floor() as i32;
            let (width, height) = (self.canvas.width as i32, self.canvas.height as i32);
            let within = |v: i32, lo: i32, hi: i32| !(v < lo - radius || hi + radius < v);
            drew = within(sx, 0, width - 1) || within(sy, 0, height - 1);
        }
        drew || !any_edge
    }
}

/// The colour and stipple of an edge whose far vertex is `dz` above or below the player
/// (`0x4d9666-0x4d976e`): the first band that holds it, a ledge's three bands on (`+3`, held at
/// the last colour), solid; past them a walled edge is the last colour dotted, and a ledge's is
/// not drawn.
fn band(dz: f32, kind: u8) -> Option<(u8, u32)> {
    match BANDS.iter().position(|bound| dz < *bound) {
        Some(band) => Some((BAND_COLOURS[(band + usize::from(kind == 2) * 3).min(BANDS.len() - 1)], u32::MAX)),
        None if kind == 2 => None,
        None => Some((BAND_COLOURS[BANDS.len() - 1], FAR_STIPPLE)),
    }
}

/// `sithOverlayMap_CanDrawSurfaceEdge` (`0x4d9c40`) for the edge `a -> b` of the surface
/// `own` in `sector`: 1 when another surface of the room with no opening has the edge the other
/// way round and is not itself walkable (`:18-33`), 0 when a walkable surface of an adjoining
/// room has it (`:34-72`), else 2.
fn can_draw_edge(level: &jkl::Level, portals: &[Vec<Portal>], sector: usize, own: usize, a: u32, b: u32) -> u8 {
    let (first, count) = level.sectors[sector].surfaces;
    for (offset, other) in level.surfaces.get(first..first + count).unwrap_or_default().iter().enumerate() {
        if first + offset != own && other.adjoin < 0 && has_edge(other, b, a) {
            return u8::from(other.surfflags & 1 == 0);
        }
    }
    for portal in portals.get(sector).into_iter().flatten() {
        let (first, count) = level.sectors[portal.adjoin].surfaces;
        if level.surfaces.get(first..first + count).unwrap_or_default().iter().any(|other| other.surfflags & 1 != 0 && has_edge(other, b, a)) {
            return 0;
        }
    }
    2
}

/// Whether a surface has the edge `b -> a` (`*piVar7 == param_3` and the next vertex
/// `param_2`, `:19-24`).
fn has_edge(surface: &jkl::Surface, b: u32, a: u32) -> bool {
    let n = surface.verts.len();
    n != 0 && surface.verts.iter().enumerate().any(|(i, v)| v.0 == b && surface.verts[(i + 1) % n].0 == a)
}

/// `rdPrimit2_DrawClippedCircle` (`0x446d10`): refused whole when its box misses the clip rect
/// (`:20-25`); else a polygon of `CIRCLE_STEP_DEG` arcs from angle 0, each side a clipped line,
/// the vertices `__ftol` of the sine and cosine times the radius about the centre.
fn circle(canvas: &mut Canvas, palette: &[[u8; 3]; 256], at: [i32; 2], radius: f32, clip: [i32; 4], index: u8) {
    let radius = radius.trunc() as i32;
    let (x, y) = (at[0], at[1]);
    if !(clip[0] <= x + radius && x - radius <= clip[2] && clip[1] <= y + radius && y - radius <= clip[3]) {
        return;
    }
    let point = |deg: f32| {
        let (s, c) = deg.to_radians().sin_cos();
        [x + (c * radius as f32).trunc() as i32, y + (s * radius as f32).trunc() as i32]
    };
    let mut from = point(0.0);
    let mut deg = CIRCLE_STEP_DEG;
    while deg <= 360.0 {
        let to = point(deg);
        canvas.line(from, to, palette, index);
        from = to;
        deg += CIRCLE_STEP_DEG;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn palette() -> [[u8; 3]; 256] {
        let mut palette = [[0u8; 3]; 256];
        for (i, entry) in palette.iter_mut().enumerate() {
            *entry = [i as u8, i as u8, i as u8];
        }
        palette
    }

    fn surface(surfflags: u32, adjoin: i32, verts: &[u32]) -> jkl::Surface {
        jkl::Surface {
            material: 0,
            surfflags,
            faceflags: 0,
            geo: 0,
            adjoin,
            verts: verts.iter().map(|v| (*v, -1)).collect(),
            intensities: Vec::new(),
            normal: [0.0; 3],
        }
    }

    /// Two square rooms side by side, 2 by 2, one floor height, opened to each other by a 0.5-wide
    /// doorway in their shared wall at x = 2; each wall's floor edge runs the other way round from
    /// its floor's, as a level's do, and a triangular ledge juts into room 1 with no wall about it.
    fn two_rooms() -> (jkl::Level, Vec<Vec<Portal>>) {
        let mut level = jkl::Level::default();
        let v = |x: f32, y: f32, z: f32| [x, y, z];
        level.vertices = vec![
            v(0.0, 0.0, 0.0), v(2.0, 0.0, 0.0), v(2.0, 2.0, 0.0), v(0.0, 2.0, 0.0), // 0..3 room 1 floor
            v(0.0, 0.0, 1.0), v(2.0, 0.0, 1.0), v(2.0, 2.0, 1.0), v(0.0, 2.0, 1.0), // 4..7 room 1 ceiling
            v(2.0, 0.75, 0.0), v(2.0, 1.25, 0.0), v(2.0, 0.75, 1.0), v(2.0, 1.25, 1.0), // 8..11 doorway
            v(4.0, 0.0, 0.0), v(4.0, 2.0, 0.0), // 12, 13 room 2 floor
            v(0.5, 0.5, 0.0), v(1.5, 0.5, 0.0), v(1.0, 1.5, 0.0), // 14..16 the ledge
            v(2.0, 0.0, 1.0), v(4.0, 0.0, 1.0), // 17, 18 room 2's south wall top
        ];
        level.surfaces = vec![
            surface(1, -1, &[0, 1, 2, 3]),   // 0 room 1 floor
            surface(0, -1, &[1, 0, 4, 5]),   // 1 south wall: its floor edge is 1 -> 0
            surface(0, -1, &[3, 2, 6, 7]),   // 2 north wall: 3 -> 2
            surface(0, -1, &[0, 3, 7, 4]),   // 3 west wall: 0 -> 3
            surface(0, -1, &[8, 1, 5, 10]),  // 4 east wall, south of the doorway: 8 -> 1
            surface(0, -1, &[2, 9, 11, 6]),  // 5 east wall, north of the doorway: 2 -> 9
            surface(0, 0, &[8, 9, 11, 10]),  // 6 the doorway (link 0)
            surface(1, -1, &[14, 15, 16]),   // 7 the ledge
            surface(1, -1, &[1, 12, 13, 2]), // 8 room 2 floor: 2 -> 1 along the doorway line
            surface(0, -1, &[12, 1, 17, 18]), // 9 room 2 south wall: 12 -> 1
        ];
        level.sectors = vec![jkl::Sector::default(), jkl::Sector::default()];
        level.sectors[0].surfaces = (0, 8);
        level.sectors[0].center = [1.0, 1.0, 0.0];
        level.sectors[0].radius = 1.5;
        level.sectors[1].surfaces = (8, 2);
        level.sectors[1].center = [3.0, 1.0, 0.0];
        level.sectors[1].radius = 1.5;
        let portal = |adjoin: usize| Portal { adjoin, link: 0, verts: Vec::new(), normal: [0.0; 3], point: [0.0; 3] };
        (level, vec![vec![portal(1)], vec![portal(0)]])
    }

    #[test]
    fn the_zoom_steps_between_ten_and_three_hundred_only_while_the_map_is_on() {
        let mut map = OverlayMap::default();
        map.zoom_in();
        assert_eq!(map.scale(), 100.0, "a zoom with the map off moves nothing");
        map.toggle();
        assert!(map.on);
        map.zoom_in();
        let up = 100.0 + zoom_step(100.0);
        assert_eq!(map.scale(), up, "(100 - 10) * 0.003448 * 20");
        map.zoom_out();
        assert_eq!(map.scale(), up - zoom_step(up), "the step is taken from the scale as it stands");
        map.zoom_out();
        let back = up - zoom_step(up);
        assert_eq!(map.scale(), back - zoom_step(back));
        for _ in 0..40 {
            map.zoom_in();
        }
        assert_eq!(map.scale(), SCALE_MAX, "held at 300");
        for _ in 0..60 {
            map.zoom_out();
        }
        assert_eq!(map.scale(), SCALE_MIN, "the step never drops under 1, and the floor holds");
        map.toggle();
        assert!(!map.on, "the second press closes it");
    }

    /// Room 1's floor: the three edges along its walls are 1, the one along the doorway is
    /// hidden by room 2's floor (0) although the doorway surface of its own room has it the other
    /// way round too — a surface with an opening is not a wall — and the ledge's free edges are 2.
    #[test]
    fn an_edge_draws_where_the_floor_meets_a_wall_and_hides_where_it_runs_on() {
        let (level, portals) = two_rooms();
        let edge = |own: usize, a: u32, b: u32| can_draw_edge(&level, &portals, 0, own, a, b);
        assert_eq!(edge(0, 0, 1), 1, "the south wall has 1 -> 0");
        assert_eq!(edge(0, 2, 3), 1, "the north wall has 3 -> 2");
        assert_eq!(edge(0, 3, 0), 1, "the west wall has 0 -> 3");
        assert_eq!(edge(0, 1, 2), 0, "room 2's floor has 2 -> 1 through the doorway");
        assert_eq!(edge(7, 14, 15), 2, "the ledge meets nothing");
        assert_eq!(can_draw_edge(&level, &portals, 1, 8, 1, 12), 1, "room 2's south wall has 12 -> 1");
        assert_eq!(can_draw_edge(&level, &portals, 1, 8, 2, 1), 0, "and room 1's floor 1 -> 2 back");
    }

    /// From room 1 the map draws room 1 alone while room 2 was never drawn by the renderer, and
    /// both once it was; the ledge's edges come out in its band, the player's circle lands at the
    /// centre.
    #[test]
    fn the_map_floods_the_seen_rooms_from_the_player_s_room() {
        let (level, portals) = two_rooms();
        let mut map = OverlayMap::default();
        map.toggle();
        let mut canvas = Canvas::new(200, 200);
        let stats = map.draw(&mut canvas, &palette(), &level, &portals, &[SEEN, 0], [1.0, 1.0, 0.0], 0.065, 0, 0.0);
        assert_eq!(stats.sectors, 1, "room 2 was never drawn by the renderer");
        // Room 1's floor: three walled edges; the ledge: three free edges at the player's height.
        assert_eq!(stats.edges, 6, "{stats:?}");
        let ink = |canvas: &Canvas| canvas.rgba.iter().filter(|&&b| b != 0).count();
        let one = ink(&canvas);
        // The centre pixel: the facing line's root, palette 7.
        let at = ((100 * 200 + 100) * 4) as usize;
        assert_eq!(canvas.rgba[at], PLAYER_LINE, "the facing line starts at the centre");
        // Zoomed to the floor, room 2 is on the canvas too: seen, it adds its ink.
        let mut far = OverlayMap::default();
        far.toggle();
        for _ in 0..60 {
            far.zoom_out();
        }
        assert_eq!(far.scale(), SCALE_MIN);
        let mut unseen = Canvas::new(200, 200);
        far.draw(&mut unseen, &palette(), &level, &portals, &[SEEN, 0], [1.0, 1.0, 0.0], 0.065, 0, 0.0);
        let one_far = ink(&unseen);
        let mut both = Canvas::new(200, 200);
        let stats2 = far.draw(&mut both, &palette(), &level, &portals, &[SEEN; 2], [1.0, 1.0, 0.0], 0.065, 0, 0.0);
        assert_eq!(stats2.sectors, 2);
        assert!(ink(&both) > one_far, "{} vs {one_far}", ink(&both));
    }

    /// The band is the far vertex's height: under 0.2 the first colour, under 0.8 the third; a
    /// ledge's colour is three bands on, held at the last; past 2.0 a walled edge is the last
    /// colour dotted and a ledge's is not drawn.
    #[test]
    fn a_height_chooses_the_band_and_a_ledge_steps_three_bands_on() {
        assert_eq!(band(0.1, 1), Some((1, u32::MAX)));
        assert_eq!(band(0.5, 1), Some((3, u32::MAX)));
        assert_eq!(band(0.1, 2), Some((4, u32::MAX)));
        assert_eq!(band(0.5, 2), Some((5, u32::MAX)), "held at the last colour");
        assert_eq!(band(2.5, 1), Some((5, FAR_STIPPLE)));
        assert_eq!(band(2.5, 2), None);
    }

    #[test]
    fn the_facing_line_points_up_under_the_rotation_whatever_the_camera_s_yaw() {
        let (level, portals) = two_rooms();
        let mut map = OverlayMap::default();
        map.toggle();
        for yaw in [0.0, 90.0, 180.0, 270.0] {
            let mut canvas = Canvas::new(200, 200);
            map.draw(&mut canvas, &palette(), &level, &portals, &[SEEN], [1.0, 1.0, 0.0], 0.065, 0, yaw);
            // 100 - ftol(2 * 6.5) = 87: the line's end, palette 7, on the centre column.
            let end = ((87 * 200 + 100) * 4) as usize;
            assert_eq!(canvas.rgba[end], PLAYER_LINE, "yaw {yaw}");
        }
    }
}
