//! `.3do` model parser.
//!
//! Like `.jkl`, models are plain ASCII with `SECTION:` blocks and `#` comments:
//!
//! ```text
//! SECTION: MODELRESOURCE
//! MATERIALS 3
//!     0:   00crtesd.mat
//!
//! SECTION: GEOMETRYDEF
//! GEOSETS 4 / MESHES 16
//! MESH 0
//! VERTICES 16
//!     0:   0.597179  -0.400029  -0.299695   0.000000
//! TEXTURE VERTICES 48
//!     0: 256.885193  -0.239229
//! FACES 10
//! #  num:  material: type: geo: light: tex: extralight: verts:
//!     0:   0  0x0000  4  3  1  0.0000  4   0,  0   1,  1   5,  5   4,  4
//! ```
//!
//! **A model has one vertex pool per mesh, not per model.** 104 of the 477 shipped
//! models contain more than one `VERTICES` block — the player model has 64 — and
//! each mesh's faces index only that mesh's pool. Concatenating the pools into one
//! silently corrupts every face index after the first mesh.
//!
//! Face vertex pairs are `<vertex>,<texture vertex>`, indexing the mesh's own pool.
//! `material` indexes the model's own `MATERIALS` list, not the level's.

use crate::rows::{fields, floats_in, ints, read_rows};

pub struct Face {
    pub material: i32,
    /// The face flag word. Bit 0 is the one the draw reads: `rdModel3_DrawMesh` still draws a face
    /// whose normal points away when `(face->flags & 1) != 0`, so it is the model's two-sided bit.
    pub flags: u32,
    pub verts: Vec<(u32, i32)>,
    /// Authored face normal, absent when the model provides no valid normal row.
    pub normal: Option<[f32; 3]>,
}

/// One mesh's private vertex pool and faces.
#[derive(Default)]
pub struct Mesh {
    /// `NAME <mesh name>` — how a `.key` names the mesh it poses.
    pub name: String,
    /// Which level of detail this mesh belongs to. A model's `GEOSETS` are the same
    /// puppet at several detail levels: `ky.3do` has 4 geosets of 16 meshes each, and
    /// all four describe the same body. Drawing them all stacks four copies on top of
    /// each other, so the renderer draws one.
    pub geoset: usize,
    /// Mesh number *within* its geoset, which is what a hierarchy node indexes.
    pub index: usize,
    pub vertices: Vec<[f32; 3]>,
    pub texverts: Vec<[f32; 2]>,
    pub faces: Vec<Face>,
}

/// One row of `SECTION: HIERARCHYDEF`: the rigid segments a puppet is built from.
///
/// `num: flags: type: mesh: parent: child: sibling: numChildren: x y z pitch yaw roll`
#[derive(Default, Clone)]
pub struct Node {
    /// Index into `Model::meshes`, or `-1` for a node with no geometry of its own.
    pub mesh: i32,
    /// Parent node, or `-1` at the root.
    pub parent: i32,
    /// Pivot, in model space.
    pub pos: [f32; 3],
    /// The node's rotation in its rest pose, in degrees. A `.key` frame at rest repeats
    /// these values exactly, so animation is the *difference* from them.
    pub rot: [f32; 3],
    /// The point the node rotates about, relative to `pos`. Vertices are stored relative
    /// to it, so a pose rotates them about the pivot and only then translates by `pos`.
    pub pivot: [f32; 3],
    /// `hnodename`: the skeleton name a `.key` track addresses (`K_Rshouldr`, `K_Rhand`, …).
    /// A viewmodel's key is a skeleton track, not a mesh-name track; without this the pose
    /// falls back to row order and scatters the model.
    pub name: String,
    /// The row's `type:` word (`hNode + 0x48`): with a key's `TYPE` it picks the priority a track
    /// poses this node at (`rdPuppet_BuildJointMatrices` `0x43eeb0:154-157`).
    pub kind: u32,
}

#[derive(Default)]
pub struct Model {
    pub materials: Vec<String>,
    pub meshes: Vec<Mesh>,
    /// `GEOSETS n` — how many levels of detail the mesh list holds.
    pub geosets: usize,
    /// Meshes per geoset, from the `MESHES m` line each geoset repeats.
    pub meshes_per_geoset: usize,
    /// The model's node hierarchy, in file order. `.key` frames index this.
    pub nodes: Vec<Node>,
    /// `RADIUS` from the header: the model's bounding radius **in the file's own units**, which the
    /// engine uses directly as a world quantity (`sithThing.c`: `pThing->moveSize = renderData.model3->radius`
    /// when the template names no `size`). Comparing it with the geometry says how big the model is meant to
    /// be, which no global scale can express.
    pub radius: f32,
    /// `INSERT OFFSET x y z`, in model space. The engine translates the whole
    /// model by this when placing it, and it is not small: even a crate carries
    /// ~0.3 model units (~3 world units), so ignoring it offsets every prop.
    pub insert_offset: [f32; 3],
}

impl Model {
    /// The hierarchy node's own skeleton name (`hnodename`). `None` for a `$$$DUMMY` root, which
    /// has none. It names the head nodes for `posed_mesh`'s pitch; a key's rows are read by
    /// index (`key_entry`), never by this name.
    pub fn node_name(&self, node: usize) -> Option<&str> {
        self.nodes
            .get(node)
            .map(|n| n.name.as_str())
            .filter(|name| !name.is_empty() && !name.eq_ignore_ascii_case("$$$DUMMY"))
    }

    pub fn is_drawable(&self) -> bool {
        self.meshes
            .iter()
            .any(|m| !m.vertices.is_empty() && m.faces.iter().any(|f| f.verts.len() >= 3))
    }

    /// Which detail level to draw: the one with the most vertices. `ky.3do` ships four
    /// geosets of the same body, the densest being 202 vertices against 120.
    pub fn pick_geoset(&self) -> usize {
        if self.geosets <= 1 || self.meshes_per_geoset == 0 {
            return 0;
        }
        (0..self.geosets)
            .map(|g| {
                let verts: usize = self
                    .meshes
                    .iter()
                    .filter(|m| m.geoset == g)
                    .map(|m| m.vertices.len())
                    .sum();
                (g, verts)
            })
            .max_by_key(|(_, v)| *v)
            .map(|(g, _)| g)
            .unwrap_or(0)
    }

    /// Which node owns each mesh, or `usize::MAX` when the mesh hangs off no node.
    ///
    /// A hierarchy node indexes a mesh **within its geoset** (`mesh: 12` is mesh 12 of
    /// every geoset), so the mapping uses `Mesh::index` rather than the flat position.
    pub fn mesh_nodes(&self) -> Vec<usize> {
        let mut out = vec![usize::MAX; self.meshes.len()];
        for (i, node) in self.nodes.iter().enumerate() {
            let Ok(want) = usize::try_from(node.mesh) else { continue };
            for (m, mesh) in self.meshes.iter().enumerate() {
                if mesh.index == want {
                    out[m] = i;
                }
            }
        }
        out
    }
}

/// A rigid transform: rotate, then translate. Kept as a 3x3 row-major matrix and a
/// vector so the parser stays independent of the renderer's math types.
#[derive(Clone, Copy)]
pub struct Xform {
    pub rot: [[f32; 3]; 3],
    pub pos: [f32; 3],
}

impl Default for Xform {
    fn default() -> Self {
        Self { rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], pos: [0.0; 3] }
    }
}

impl Xform {
    /// `self * other`: apply `other` first, as a child transform does.
    pub fn then(&self, child: &Xform) -> Xform {
        let mut rot = [[0.0f32; 3]; 3];
        for (r, row) in rot.iter_mut().enumerate() {
            for (c, slot) in row.iter_mut().enumerate() {
                *slot = (0..3).map(|k| self.rot[r][k] * child.rot[k][c]).sum();
            }
        }
        let p = child.pos;
        let pos = [
            self.rot[0][0] * p[0] + self.rot[0][1] * p[1] + self.rot[0][2] * p[2] + self.pos[0],
            self.rot[1][0] * p[0] + self.rot[1][1] * p[1] + self.rot[1][2] * p[2] + self.pos[1],
            self.rot[2][0] * p[0] + self.rot[2][1] * p[1] + self.rot[2][2] * p[2] + self.pos[2],
        ];
        Xform { rot, pos }
    }

    pub fn apply(&self, p: [f32; 3]) -> [f32; 3] {
        [
            self.rot[0][0] * p[0] + self.rot[0][1] * p[1] + self.rot[0][2] * p[2] + self.pos[0],
            self.rot[1][0] * p[0] + self.rot[1][1] * p[1] + self.rot[1][2] * p[2] + self.pos[1],
            self.rot[2][0] * p[0] + self.rot[2][1] * p[1] + self.rot[2][2] * p[2] + self.pos[2],
        ]
    }
}

/// The rotation part of a node's matrix, exactly as the engine builds it.
///
/// `rdMatrix_Build34` in Sith does not multiply three axis rotations: it evaluates nine
/// trig expressions into three orientation vectors, which are then the matrix *columns*
/// (`rdMatrix_TransformPoint34` multiplies each by x, y and z respectively). Pitch turns
/// about X, yaw about Z and roll about Y, and the cross terms make the order significant.
/// Transcribed from the reversed `rdMatrix_Build34` / `rdMatrix_TransformPoint34` pair.
fn rotate(pitch: f32, yaw: f32, roll: f32) -> [[f32; 3]; 3] {
    let (sx, cx) = pitch.to_radians().sin_cos();
    let (sy, cy) = yaw.to_radians().sin_cos();
    let (sz, cz) = roll.to_radians().sin_cos();
    // The engine's three orientation vectors, in its own row order.
    let rvec = [-(sz * sy) * sx + (cz * cy), (sz * cy) * sx + (cz * sy), -sz * cx];
    let lvec = [-sy * cx, cy * cx, sx];
    let uvec = [(cz * sy) * sx + (sz * cy), -sx * (cy * cz) + (sy * sz), cz * cx];
    // Those vectors are the columns.
    [
        [rvec[0], lvec[0], uvec[0]],
        [rvec[1], lvec[1], uvec[1]],
        [rvec[2], lvec[2], uvec[2]],
    ]
}

/// A node's own matrix: rotate by pitch/yaw/roll, then translate by `pos`.
pub(crate) fn local_matrix(pos: [f32; 3], rot: [f32; 3]) -> Xform {
    Xform { rot: rotate(rot[0], rot[1], rot[2]), pos }
}

/// Add a local pitch to an already-composed node (`sithActor_SetHeadPYR` writes joint angles, not
/// world rotations). Post-multiplying by `Rx(degrees)` turns the node and its own mesh about the
/// node's local X; child nodes keep their composed positions until the caller poses them.
pub fn add_local_pitch(xform: &mut Xform, degrees: f32) {
    pre_rotate(xform, [degrees, 0.0, 0.0]);
}

/// `rdMatrix_PreRotate34` (`0x4419d0`): the rotation built from `pyr` (degrees) applied in a
/// node's own frame before the node's own rotation. `rdMatrix_PreMultiply34` (`0x441020`) leaves
/// the translation alone and turns the 3x3 by the standard product `R x M` in the engine's
/// layout (`00441020:36-63`); this file keeps the engine's rows as columns, so the same step is
/// `M x R` here.
pub fn pre_rotate(xform: &mut Xform, pyr: [f32; 3]) {
    let r = rotate(pyr[0], pyr[1], pyr[2]);
    let mut m = [[0.0f32; 3]; 3];
    for row in 0..3 {
        for col in 0..3 {
            m[row][col] = (0..3).map(|k| xform.rot[row][k] * r[k][col]).sum();
        }
    }
    xform.rot = m;
}

/// The world transform of every node, from a keyframe (or from the model's rest pose when
/// `key` is `None`), at a (fractional) frame number.
///
/// A puppet's mesh vertices are **node-local**, so a mesh only lands in place after the
/// whole chain above it is composed. The chain is the engine's, from
/// `rdThing_AccumulateMatrices`:
///
/// ```text
/// joint[n] = joint[parent] * T(-parent.pivot) * [R(n.rot) | n.pos] * T(n.pivot)
/// joint[root] = [R | pos] * T(pivot)
/// ```
///
/// Two consequences the naive composition gets wrong: each node rotates its own mesh
/// about its own pivot but is placed relative to its *parent's* pivot, and a node's
/// parent is not necessarily an earlier row (`3do/actor/ky.3do` puts `k_lcalf` at row 3
/// with `k_lthigh` at row 8), so the chain has to be resolved by name, not by order.
///
/// A keyframe entry is the node's absolute local pose — pitch/yaw/roll in degrees plus
/// `x y z` — and replaces the rest values for that frame (`rdPuppet_BuildJointMatrices`
/// subtracts the rest pose, blends, and adds it back).
pub fn pose_nodes(model: &Model, key: Option<&crate::key::Key>, frame: f32) -> Vec<Xform> {
    pose_nodes_pre(model, key, frame, &[])
}

/// [`pose_nodes`] with each node's local pose pre-rotated by `pre[node]` — the per-node angles
/// `rdPuppet_BuildJointMatrices` keeps at `thing + 0xe8` and applies unless they are all zero
/// (`0043eeb0:295-298`): the aim joints' angles. An empty slice turns none.
pub fn pose_nodes_pre(
    model: &Model,
    key: Option<&crate::key::Key>,
    frame: f32,
    pre: &[[f32; 3]],
) -> Vec<Xform> {
    pose_nodes_with(model, key, frame, false, pre)
}

/// The keyframe's **rotations** with the model's own rest positions. The first-person mount's key
/// moves the hand (`pos`), but its held frame also carries the wrist orientation; the port draws
/// the rest pose because the full key frame lands off the fitted framing. This isolates which half
/// is the pose and which is the translation.
pub fn pose_nodes_rot_only(model: &Model, key: Option<&crate::key::Key>, frame: f32) -> Vec<Xform> {
    pose_nodes_with(model, key, frame, true, &[])
}

fn pose_nodes_with(
    model: &Model,
    key: Option<&crate::key::Key>,
    frame: f32,
    rot_only: bool,
    pre: &[[f32; 3]],
) -> Vec<Xform> {
    let tracks = key.map(|key| [Track { key, frame, level: 1.0, priority: [0, 0] }]);
    let locals: Vec<([f32; 3], [f32; 3])> = (0..model.nodes.len())
        .map(|i| {
            let tracks: &[Track] = tracks.as_ref().map(|tracks| &tracks[..]).unwrap_or(&[]);
            match tracks.is_empty() {
                true => (model.nodes[i].pos, model.nodes[i].rot),
                false => {
                    let (mut pos, rot) = blended_local(model, i, tracks);
                    if rot_only {
                        pos = model.nodes[i].pos;
                    }
                    (pos, rot)
                }
            }
        })
        .collect();
    compose_chain(model, &locals, pre)
}

/// A key's entry for one node at a frame: `rdPuppet_BuildJointMatrices` takes the key's node at
/// the model node's own index (`hNode + 0x44`, the number `rdModel3_LoadEntry` writes at
/// `00443e80:410`; read at `0x43eeb0:124,154`), when that is under the key's node count
/// (`:154`). The names either file prints are not compared: every shipped pair lists the same
/// nodes in the same order, a `$$$DUMMY` root included, and a root's row carries its own offset
/// and turn (`kystand0.key`'s first row sits 0.0148 below the rest pose).
fn key_entry<'k>(key: &'k crate::key::Key, row: usize, frame: f32) -> Option<&'k crate::key::Frame> {
    key.nodes.get(row)?.at(frame)
}

/// One track of a puppet as `rdPuppet_BuildJointMatrices` reads it: the key, the track's frame
/// clock (fractional) and its blend level.
#[derive(Clone, Copy)]
pub struct Track<'a> {
    pub key: &'a crate::key::Key,
    pub frame: f32,
    pub level: f32,
    /// The track's two hierarchy levels (`puppet + 8` and `+ 0xc`): the verb's third argument, and
    /// two above it for the nodes whose type meets the key's. The builder takes the highest level
    /// alone while its levels sum to 1, and blends the next one under it as that falls
    /// (`0x43eeb0:154-157, 233-290`).
    pub priority: [i32; 2],
}

/// One priority's share of a node's pose: its tracks' deltas, weighed by their levels, and the
/// levels' sum (`local_24..local_40`, `local_70` and `local_6c` of `rdPuppet_BuildJointMatrices`).
#[derive(Default)]
struct PrioritySum {
    priority: i32,
    level: f32,
    pos: [f32; 3],
    rot: [f32; 3],
}

impl PrioritySum {
    fn add(&mut self, other: &PrioritySum) {
        self.level += other.level;
        for axis in 0..3 {
            self.pos[axis] += other.pos[axis];
            self.rot[axis] += other.rot[axis];
        }
    }

    fn scale(&mut self, by: f32) {
        for axis in 0..3 {
            self.pos[axis] *= by;
            self.rot[axis] *= by;
        }
    }
}

/// `stdMath_NormalizeAngleAcute`: an angle in degrees wound into (-180, 180].
fn normalize_acute(degrees: f32) -> f32 {
    let mut d = degrees % 360.0;
    if d > 180.0 {
        d -= 360.0;
    } else if d <= -180.0 {
        d += 360.0;
    }
    d
}

/// `rdPuppet_BuildJointMatrices` (`0x43eeb0`) for the tracks a puppet plays. Per node, each
/// playing track poses it: the entry at or before the track's frame, its position moved by
/// `delta * (frame - entry)` under flag `0x1` and its rotation by `rot_delta` under `0x2`
/// (`:169-181`). The pose is taken relative to the node's rest, its angles wound acutely, and
/// weighed by the track's level when that is under 1 (`:188-195`). The deltas are summed by
/// priority, the highest and the next (`:233-278`); each sum is divided by its levels' sum when
/// that passes 1, the higher is taken alone while its levels reach 1 and blended over the lower,
/// `(1 - high) * low + high`, below that (`:283-290`). The rest pose goes back on and the chain
/// above the node is composed, as for one key.
pub fn build_joint_matrices(model: &Model, tracks: &[Track]) -> Vec<Xform> {
    build_joint_matrices_pre(model, tracks, &[])
}

/// [`build_joint_matrices`] with the per-node pre-rotations of [`pose_nodes_pre`].
pub fn build_joint_matrices_pre(model: &Model, tracks: &[Track], pre: &[[f32; 3]]) -> Vec<Xform> {
    let locals: Vec<([f32; 3], [f32; 3])> =
        (0..model.nodes.len()).map(|i| blended_local(model, i, tracks)).collect();
    compose_chain(model, &locals, pre)
}

/// One node's local pose under the tracks: [`build_joint_matrices`]'s sums for node `i`.
fn blended_local(model: &Model, i: usize, tracks: &[Track]) -> ([f32; 3], [f32; 3]) {
    let node = &model.nodes[i];
    let mut top = PrioritySum::default();
    let mut next = PrioritySum::default();
    for track in tracks.iter().filter(|track| track.level > 0.0) {
        let Some(f) = key_entry(track.key, i, track.frame) else { continue };
        let k = track.frame - f.frame as f32;
        let weight = if track.level < 1.0 { track.level } else { 1.0 };
        let priority =
            if node.kind & track.key.key_type == 0 { track.priority[0] } else { track.priority[1] };
        let mut this = PrioritySum { priority, level: track.level, ..Default::default() };
        for axis in 0..3 {
            let pos = f.pos[axis] + if f.flags & 1 != 0 { f.delta[axis] * k } else { 0.0 };
            let rot = f.rot[axis] + if f.flags & 2 != 0 { f.rot_delta[axis] * k } else { 0.0 };
            this.pos[axis] = weight * (pos - node.pos[axis]);
            this.rot[axis] = weight * normalize_acute(rot - node.rot[axis]);
        }
        // The engine's four branches, on a top group that starts empty at priority 0.
        if priority == top.priority {
            top.add(&this);
        } else if top.priority < priority {
            next = top;
            top = this;
        } else if next.priority < priority {
            next = this;
        } else {
            next.add(&this);
        }
    }
    if top.level > 1.0 {
        top.scale(1.0 / top.level);
    }
    if top.level < 1.0 && next.level > 0.0 {
        if next.level > 1.0 {
            next.scale(1.0 / next.level);
        }
        // `(1 - high) * low + high`.
        for axis in 0..3 {
            top.pos[axis] = (1.0 - top.level) * next.pos[axis] + top.pos[axis];
            top.rot[axis] = (1.0 - top.level) * next.rot[axis] + top.rot[axis];
        }
    }
    let mut pos = node.pos;
    let mut rot = node.rot;
    for axis in 0..3 {
        pos[axis] += top.pos[axis];
        rot[axis] += top.rot[axis];
    }
    (pos, rot)
}

/// `rdThing_AccumulateMatrices`: each node's local pose placed in its parent's frame, parents
/// resolved first even when they follow their children in the node table. A node's entry in `pre`
/// (`thing + 0xe8`) turns its own frame first, so its pivot's turn and every node under it follow.
fn compose_chain(model: &Model, locals: &[([f32; 3], [f32; 3])], pre: &[[f32; 3]]) -> Vec<Xform> {
    let mut out: Vec<Option<Xform>> = vec![None; model.nodes.len()];
    fn resolve(
        i: usize,
        model: &Model,
        locals: &[([f32; 3], [f32; 3])],
        pre: &[[f32; 3]],
        out: &mut Vec<Option<Xform>>,
    ) -> Xform {
        if let Some(done) = out[i] {
            return done;
        }
        let node = model.nodes[i].clone();
        let (pos, rot) = locals[i];
        let mut local = local_matrix(pos, rot);
        if let Some(pyr) = pre.get(i).filter(|pyr| **pyr != [0.0; 3]) {
            pre_rotate(&mut local, *pyr);
        }
        let pivot = node.pivot;
        let rotated_pivot = [
            local.rot[0][0] * pivot[0] + local.rot[0][1] * pivot[1] + local.rot[0][2] * pivot[2],
            local.rot[1][0] * pivot[0] + local.rot[1][1] * pivot[1] + local.rot[1][2] * pivot[2],
            local.rot[2][0] * pivot[0] + local.rot[2][1] * pivot[1] + local.rot[2][2] * pivot[2],
        ];
        let parent = usize::try_from(node.parent)
            .ok()
            .filter(|p| *p < model.nodes.len() && *p != i);
        let mut place = [
            pos[0] + rotated_pivot[0],
            pos[1] + rotated_pivot[1],
            pos[2] + rotated_pivot[2],
        ];
        let world = match parent {
            Some(p) => {
                let pp = model.nodes[p].pivot;
                place = [place[0] - pp[0], place[1] - pp[1], place[2] - pp[2]];
                resolve(p, model, locals, pre, out).then(&Xform { rot: local.rot, pos: place })
            }
            None => Xform { rot: local.rot, pos: place },
        };
        out[i] = Some(world);
        world
    }
    for i in 0..model.nodes.len() {
        resolve(i, model, locals, pre, &mut out);
    }
    out.into_iter().map(Option::unwrap_or_default).collect()
}

pub fn parse(text: &str) -> Model {
    let mut model = Model::default();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0usize;
    // `NAME` sits *above* `VERTICES` in this build's files, so it belongs to a mesh that
    // does not exist yet; holding it until the vertex pool is pushed is what keeps mesh
    // names aligned with mesh indices (they were off by one, which also mispaired every
    // keyframe node).
    let mut pending_name = String::new();
    let mut geoset = 0;
    let mut mesh_index = None;
    let mut in_mesh = false;
    let mut pending_mesh = false;
    let mut face_slots = Vec::new();

    while i < lines.len() {
        let line = lines[i].trim();
        let lower = line.to_ascii_lowercase();

        if lower.starts_with("radius ") && !in_mesh {
            if let Some(v) = floats_in(line, 1, 1).first() {
                model.radius = *v;
            }
            i += 1;
            continue;
        }
        if lower.starts_with("insert offset") {
            let f = floats_in(line, 2, 3);
            if f.len() == 3 {
                model.insert_offset = [f[0], f[1], f[2]];
            }
            i += 1;
            continue;
        }
        if lower.starts_with("materials ") {
            let n = count_after(line);
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                if let Some(name) = fields(row).get(1) {
                    model.materials.push(name.to_string());
                }
            }
            continue;
        }
        // A new VERTICES block starts a new mesh's pool.
        if lower.starts_with("vertices ") {
            let n = count_after(line);
            i += 1;
            let mut vertices = Vec::with_capacity(n);
            for row in read_rows(&lines, &mut i, n) {
                let f = floats_in(row, 1, 3);
                if f.len() == 3 {
                    vertices.push([f[0], f[1], f[2]]);
                }
            }
            // `MESH n` comes before its `VERTICES`; `NAME` may come either side, so the
            // name is filled in below when it appears.
            let index = mesh_index.unwrap_or(model.meshes.len());
            model.meshes.push(Mesh {
                name: std::mem::take(&mut pending_name),
                vertices,
                geoset,
                index,
                ..Default::default()
            });
            pending_mesh = false;
            continue;
        }
        if lower.starts_with("geosets ") {
            model.geosets = count_after(line);
            i += 1;
            continue;
        }
        if lower.starts_with("geoset ") {
            geoset = count_after(line);
            i += 1;
            continue;
        }
        if lower.starts_with("mesh ") {
            mesh_index = Some(count_after(line));
            in_mesh = true;
            pending_mesh = true;
            pending_name.clear();
            i += 1;
            continue;
        }
        // Each geoset repeats its own `MESHES m` line.
        if lower.starts_with("meshes ") && model.meshes.is_empty() {
            model.meshes_per_geoset = count_after(line);
            i += 1;
            continue;
        }
        if lower.starts_with("name ") {
            if let Some(name) = fields(line).get(1) {
                match model.meshes.last_mut().filter(|_| !pending_mesh) {
                    // `NAME` after a still-unnamed pool belongs to the mesh already pushed.
                    Some(mesh) if mesh.name.is_empty() && !mesh.vertices.is_empty() => {
                        mesh.name = name.to_string()
                    }
                    _ => pending_name = name.to_string(),
                }
            }
            i += 1;
            continue;
        }
        if lower.starts_with("hierarchy nodes") {
            let n = count_after(line);
            i += 1;
            for row in read_rows(&lines, &mut i, n) {
                let f = fields(row);
                // num: flags: type: mesh: parent: child: sibling: numChildren: x y z …
                if f.len() < 11 {
                    continue;
                }
                let mesh: i32 = f[3].parse().unwrap_or(-1);
                let parent: i32 = f[4].parse().unwrap_or(-1);
                let kind = u32::from_str_radix(f[2].trim_start_matches("0x"), 16).unwrap_or(0);
                let pos: Vec<f32> = (8..11).filter_map(|k| f.get(k)?.parse().ok()).collect();
                let rot: Vec<f32> = (11..14).filter_map(|k| f.get(k)?.parse().ok()).collect();
                let pivot: Vec<f32> = (14..17).filter_map(|k| f.get(k)?.parse().ok()).collect();
                if pos.len() == 3 {
                    model.nodes.push(Node {
                        mesh,
                        parent,
                        pos: [pos[0], pos[1], pos[2]],
                        rot: if rot.len() == 3 { [rot[0], rot[1], rot[2]] } else { [0.0; 3] },
                        pivot: if pivot.len() == 3 {
                            [pivot[0], pivot[1], pivot[2]]
                        } else {
                            [0.0; 3]
                        },
                        name: f.get(17).copied().unwrap_or("").to_string(),
                        kind,
                    });
                }
            }
            continue;
        }
        if lower.starts_with("texture vertices ") {
            let n = count_after(line);
            i += 1;
            let mut texverts = Vec::with_capacity(n);
            for row in read_rows(&lines, &mut i, n) {
                let f = floats_in(row, 1, 2);
                if f.len() == 2 {
                    texverts.push([f[0], f[1]]);
                }
            }
            if let Some(mesh) = model.meshes.last_mut() {
                mesh.texverts = texverts;
            }
            continue;
        }
        if lower.starts_with("faces ") {
            let n = count_after(line);
            i += 1;
            face_slots.clear();
            let mut faces = Vec::with_capacity(n);
            for row in read_rows(&lines, &mut i, n) {
                if let Some(face) = parse_face(row) {
                    face_slots.push(Some(faces.len()));
                    faces.push(face);
                } else {
                    face_slots.push(None);
                }
            }
            if let Some(mesh) = model.meshes.last_mut() {
                mesh.faces = faces;
            }
            continue;
        }
        if lower.starts_with("face normals") {
            i += 1;
            if !face_slots.is_empty() {
                for (slot, row) in face_slots.iter().zip(read_rows(&lines, &mut i, face_slots.len())) {
                    let f = floats_in(row, 1, 3);
                    if let (Some(index), Some(mesh)) = (slot, model.meshes.last_mut()) {
                        if f.len() == 3 {
                            mesh.faces[*index].normal = Some([f[0], f[1], f[2]]);
                        }
                    }
                }
            }
            continue;
        }

        i += 1;
    }

    model
}

/// The integer count at the end of a `KEYWORD <n>` header line.
fn count_after(line: &str) -> usize {
    fields(line).last().and_then(|s| s.parse().ok()).unwrap_or(0)
}

/// `num: material type geo light tex extralight nverts <v,tv>...`
fn parse_face(line: &str) -> Option<Face> {
    let f = fields(line);
    if f.len() < 9 {
        return None;
    }
    let material: i32 = f[1].parse().ok()?;
    // Shipped spellings are `0x0000`/`0x0001`; a bare decimal is accepted too.
    let flags = f[2]
        .trim_start_matches("0x")
        .trim_start_matches("0X")
        .parse::<u32>()
        .ok()
        .or_else(|| u32::from_str_radix(f[2].trim_start_matches("0x").trim_start_matches("0X"), 16).ok())
        .unwrap_or(0);
    let nverts: usize = f[7].parse().ok()?;
    let nums = ints(&f[8..]);
    if nums.len() < nverts * 2 {
        return None;
    }
    let verts = nums[..nverts * 2]
        .chunks_exact(2)
        .map(|p| (p[0].max(0) as u32, p[1]))
        .collect();
    Some(Face { material, flags, verts, normal: None })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_mesh_geometry_normals_and_distinct_geoset_sizes() {
        let model = parse(r#"
SECTION: GEOMETRYDEF
RADIUS 4.5
INSERT OFFSET 0 0 0
GEOSETS 2
GEOSET 0
MESHES 1
MESH 0
NAME first
RADIUS 1.25
VERTICES 3
0: 0 0 0 0
1: 1 0 0 0
2: 0 1 0 0
TEXTURE VERTICES 3
0: 0 0
1: 1 0
2: 0 1
VERTEX NORMALS
0: 0 0 1
1: 0 0 1
2: 0 0 1
FACES 2
0: 0 0x0 4 3 1 0 3 0, 0 1, 1 2, 2
1: 0 0x0 4 3 1 0 3 2, 2 1, 1 0, 0
FACE NORMALS
0: 0 0 -1
1: 0.5 0.25 0.75
GEOSET 1
MESHES 2
MESH 0
NAME second
RADIUS 2
VERTICES 1
0: 2 3 4 0
FACES 1
0: 0 0x0 4 3 1 0 1 0, 0
FACE NORMALS
0: 1 0 0
MESH 1
NAME third
RADIUS 3
VERTICES 1
0: 5 6 7 0
FACES 1
0: 0 0x0 4 3 1 0 1 0, 0
"#);
        assert_eq!(model.radius, 4.5);
        assert_eq!(model.geosets, 2);
        assert_eq!(model.meshes_per_geoset, 1);
        assert_eq!(model.meshes.iter().map(|m| (m.geoset, m.index, m.name.as_str())).collect::<Vec<_>>(),
            vec![(0, 0, "first"), (1, 0, "second"), (1, 1, "third")]);
        assert_eq!(model.meshes[0].vertices[1], [1.0, 0.0, 0.0]);
        assert_eq!(model.meshes[0].texverts[2], [0.0, 1.0]);
        assert_eq!(model.meshes[0].faces[0].verts, vec![(0, 0), (1, 1), (2, 2)]);
        assert_eq!(model.meshes[0].faces[0].normal, Some([0.0, 0.0, -1.0]));
        assert_eq!(model.meshes[0].faces[1].normal, Some([0.5, 0.25, 0.75]));
        assert_eq!(model.meshes[1].faces[0].normal, Some([1.0, 0.0, 0.0]));
        assert_eq!(model.meshes[2].faces[0].normal, None);
    }

    #[test]
    fn malformed_faces_do_not_shift_following_authored_normals() {
        let model = parse(r#"
MESH 7
VERTICES 1
0: 0 0 0 0
FACES 2
0: invalid
1: 0 0x0 4 3 1 0 1 0, 0
FACE NORMALS
0: 1 0 0
1: 0 1 0
"#);
        assert_eq!(model.meshes[0].index, 7);
        assert_eq!(model.meshes[0].faces.len(), 1);
        assert_eq!(model.meshes[0].faces[0].normal, Some([0.0, 1.0, 0.0]));
    }

    /// The head-joint pitch is a post-multiplied local rotation: a 90-degree pitch about the
    /// node's local X takes the node's +Y to +Z (the engine applies `SetHeadPYR` as a joint angle).
    #[test]
    fn a_head_pitch_turns_the_node_about_its_local_x() {
        let mut x = Xform { rot: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], pos: [0.0; 3] };
        add_local_pitch(&mut x, 90.0);
        let p = x.apply([0.0, 1.0, 0.0]);
        assert!(p[0].abs() < 1e-5, "{p:?}");
        assert!((p[2].abs() - 1.0).abs() < 1e-5 && p[1].abs() < 1e-5, "{p:?}");
    }

    /// `rdMatrix_PreRotate34` (`0x4419d0`) turns a node's own frame first: the pre-rotated
    /// matrix maps a point as the node's own rotation maps the point the PYR already turned.
    #[test]
    fn a_pre_rotation_turns_the_frame_before_the_nodes_own() {
        let r = Xform { rot: rotate(20.0, -35.0, 10.0), pos: [0.0; 3] };
        let mut node = Xform { rot: rotate(5.0, 50.0, -15.0), pos: [1.0, 2.0, 3.0] };
        let mut pre = node;
        pre_rotate(&mut pre, [20.0, -35.0, 10.0]);
        for v in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.3, -0.7, 0.2]] {
            let expected = node.apply(r.apply(v));
            let got = pre.apply(v);
            assert!((got[0] - expected[0]).abs() < 1e-5 && (got[1] - expected[1]).abs() < 1e-5 && (got[2] - expected[2]).abs() < 1e-5, "{v:?}: {got:?} vs {expected:?}");
        }
        // The translation is the node's own: `rdMatrix_PreMultiply34` adds `R`'s, which is zero.
        assert_eq!(pre.pos, [1.0, 2.0, 3.0]);
        let mut identity = Xform::default();
        pre_rotate(&mut identity, [0.0, 90.0, 0.0]);
        assert_eq!(identity.rot, rotate(0.0, 90.0, 0.0));
    }

    /// `sithActor_turretfireidk` (`0x4ed3a0`) puts the head PYR on a turret's aim joints — the
    /// pitch on joint 7's node, `tur1.3do`'s `barrel`, the yaw on joint 8's, its `head`, the
    /// barrel's parent — and `rdPuppet_BuildJointMatrices` pre-rotates each by it
    /// (`0043eeb0:295-298`). A head yawed 90 takes its own +Y to -X, as a thing's yaw of 90 does;
    /// the barrel under it, pitched 30, points `(-cos 30, 0, sin 30)`; and the barrel's place
    /// turns about the head's pivot with the yaw, through the pitch on its own pivot. A zero entry
    /// turns nothing, and an empty table is the plain pose.
    #[test]
    fn a_turrets_aim_joints_turn_its_head_and_barrel() {
        let node = |parent: i32, pos: [f32; 3], pivot: [f32; 3]| Node {
            mesh: -1,
            parent,
            pos,
            rot: [0.0; 3],
            pivot,
            name: String::new(),
            kind: 0,
        };
        let mut model = Model::default();
        model.nodes.push(node(-1, [0.0; 3], [0.0; 3]));
        model.nodes.push(node(0, [0.0, 0.0, 0.1], [0.0, 0.0, 0.05]));
        model.nodes.push(node(1, [0.0, 0.05, 0.12], [0.0, 0.02, 0.0]));
        let pre = [[0.0; 3], [0.0, 90.0, 0.0], [30.0, 0.0, 0.0]];
        let world = pose_nodes_pre(&model, None, 0.0, &pre);
        let near = |a: [f32; 3], b: [f32; 3]| {
            assert!((0..3).all(|i| (a[i] - b[i]).abs() < 1e-5), "{a:?} vs {b:?}")
        };
        let forward = |x: &Xform| {
            let p = x.apply([0.0, 1.0, 0.0]);
            [p[0] - x.pos[0], p[1] - x.pos[1], p[2] - x.pos[2]]
        };
        near(forward(&world[0]), [0.0, 1.0, 0.0]);
        near(forward(&world[1]), [-1.0, 0.0, 0.0]);
        // `pos + R x pivot - parent's pivot`, then the parent's frame.
        near(world[1].pos, [0.0, 0.0, 0.15]);
        let (s30, c30) = 30_f32.to_radians().sin_cos();
        near(forward(&world[2]), [-c30, 0.0, s30]);
        near(world[2].pos, [-(0.05 + 0.02 * c30), 0.0, 0.12 + 0.02 * s30 - 0.05 + 0.15]);
        // The plain pose: nothing turned, the barrel where its own place, its pivot and the
        // head's put it, `0.12 - 0.05 + 0.15` up.
        let plain = pose_nodes(&model, None, 0.0);
        near(plain[2].pos, [0.0, 0.07, 0.22]);
        near(forward(&plain[2]), [0.0, 1.0, 0.0]);
    }

    /// `rdPuppet_BuildJointMatrices` (`0x43eeb0:124,154`) takes the key's node at the model
    /// node's own index (`hNode + 0x44`), not by the name either file prints: a key whose rows
    /// are named in the other order poses row for row, a node the key has no row for keeps its
    /// rest pose, and `build_joint_matrices` reads a `$$$DUMMY` root's row like any other.
    #[test]
    fn a_key_row_poses_the_node_of_its_own_index() {
        let mut model = Model::default();
        model.nodes.push(Node {
            mesh: -1,
            parent: -1,
            pos: [0.0; 3],
            rot: [0.0; 3],
            pivot: [0.0; 3],
            name: "K_A".into(),
            kind: 0,
        });
        model.nodes.push(Node {
            mesh: -1,
            parent: -1,
            pos: [0.0; 3],
            rot: [0.0; 3],
            pivot: [0.0; 3],
            name: "K_B".into(),
            kind: 0,
        });
        let entry = |x: f32| crate::key::Frame {
            frame: 0,
            flags: 0,
            pos: [x, 0.0, 0.0],
            rot: [0.0; 3],
            delta: [0.0; 3],
            rot_delta: [0.0; 3],
        };
        let key = crate::key::Key {
            frames: 1,
            fps: 15.0,
            joints: 2,
            declared_nodes: 2,
            key_type: 0,
            markers: Vec::new(),
            nodes: vec![
                crate::key::Node {
                    mesh: "K_B".into(),
                    frames: vec![entry(2.0)],
                    declared_entries: 1,
                },
                crate::key::Node {
                    mesh: "K_A".into(),
                    frames: vec![entry(3.0)],
                    declared_entries: 1,
                },
            ],
        };
        let posed = pose_nodes(&model, Some(&key), 0.0);
        assert_eq!(posed[0].pos, [2.0, 0.0, 0.0], "node 0 did not take the key's row 0");
        assert_eq!(posed[1].pos, [3.0, 0.0, 0.0], "node 1 did not take the key's row 1");
        let mut short = key.clone();
        short.nodes.truncate(1);
        let posed = pose_nodes(&model, Some(&short), 0.0);
        assert_eq!(posed[1].pos, [0.0, 0.0, 0.0], "a node past the key's node count was posed");
        model.nodes[0].name = "$$$DUMMY".into();
        let built = build_joint_matrices(
            &model,
            &[Track { key: &key, frame: 0.0, level: 1.0, priority: [0, 2] }],
        );
        assert_eq!(built[0].pos, [2.0, 0.0, 0.0], "the dummy root's row did not reach node 0");
        assert_eq!(built[1].pos, [3.0, 0.0, 0.0], "the dummy root's row did not reach node 1");
    }

    /// `rdPuppet_BuildJointMatrices` (`0x43eeb0`): each track poses the node from its rest, its
    /// entry moved by its deltas over the fraction of a frame past it (`flags` `0x3`), weighed by
    /// its level under 1; the sum is divided by the levels' sum once that passes 1.
    #[test]
    fn tracks_blend_by_level_and_interpolate_their_entries() {
        let mut model = Model::default();
        model.nodes.push(Node {
            mesh: -1,
            parent: -1,
            pos: [1.0, 0.0, 0.0],
            rot: [10.0, 0.0, 0.0],
            pivot: [0.0; 3],
            name: "K_A".into(),
            kind: 0,
        });
        let entry = |frame: u32, flags: u32, x: f32, pitch: f32, delta: [f32; 3], rot_delta: [f32; 3]| {
            crate::key::Frame {
                frame,
                flags,
                pos: [x, 0.0, 0.0],
                rot: [pitch, 0.0, 0.0],
                delta,
                rot_delta,
            }
        };
        let key = |frame: u32, flags: u32, x: f32, pitch: f32, delta, rot_delta| crate::key::Key {
            nodes: vec![crate::key::Node {
                mesh: "K_A".into(),
                frames: vec![entry(frame, flags, x, pitch, delta, rot_delta)],
                declared_entries: 1,
            }],
            ..Default::default()
        };
        // Rest is x 1. The walk's entry (frame 0, `0x3`) is x 2, pitch 20, moving 1 in x and 10
        // in pitch a frame: at frame 0.5 that is x 2.5 and pitch 25, so 1.5 and 15 off the rest.
        let walk = key(0, 3, 2.0, 20.0, [1.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
        let hit = key(0, 0, -1.0, 190.0, [0.0; 3], [0.0; 3]);
        let near = |a: f32, b: f32| (a - b).abs() < 1e-4;
        // One track at level 1: the entry as it stands, 1.5 off the rest.
        let posed = build_joint_matrices(&model, &[Track { key: &walk, frame: 0.5, level: 1.0, priority: [0, 0] }]);
        assert!(near(posed[0].pos[0], 2.5), "a full track: {}", posed[0].pos[0]);
        // Fading in at 0.25, the quarter of that: 1 + 0.25 * 1.5.
        let posed = build_joint_matrices(&model, &[Track { key: &walk, frame: 0.5, level: 0.25, priority: [0, 0] }]);
        assert!(near(posed[0].pos[0], 1.375), "a quarter blend: {}", posed[0].pos[0]);
        // The hit (x -1, 2 off the rest) at level 1 under the walk at 0.5: the deltas weigh
        // 0.75 and -2, their levels 1.5, so (0.75 - 2) / 1.5 off the rest.
        let posed = build_joint_matrices(
            &model,
            &[
                Track { key: &walk, frame: 0.5, level: 0.5, priority: [0, 0] },
                Track { key: &hit, frame: 0.0, level: 1.0, priority: [0, 0] },
            ],
        );
        assert!(near(posed[0].pos[0], 1.0 + (0.75 - 2.0) / 1.5), "two tracks: {}", posed[0].pos[0]);
        // The hit at priority 1 over the walk at 0 (`0x43eeb0:233-278`): while its level is 1 it is
        // the whole pose, x -1. Each level under 1 has already weighed its own delta, and the sum
        // is `(1 - high level) * low + high` (`:283-290`): with both at 0.5 that is
        // `0.5 * (0.5 * 1.5) + 0.5 * (-2)`, so x is 1 - 0.625.
        let posed = build_joint_matrices(
            &model,
            &[
                Track { key: &walk, frame: 0.5, level: 0.5, priority: [0, 0] },
                Track { key: &hit, frame: 0.0, level: 1.0, priority: [1, 3] },
            ],
        );
        assert!(near(posed[0].pos[0], -1.0), "a full track over a lower priority: {}", posed[0].pos[0]);
        let posed = build_joint_matrices(
            &model,
            &[
                Track { key: &walk, frame: 0.5, level: 0.5, priority: [0, 0] },
                Track { key: &hit, frame: 0.0, level: 0.5, priority: [1, 3] },
            ],
        );
        assert!(near(posed[0].pos[0], 0.375), "a half track over a lower priority: {}", posed[0].pos[0]);
        // A track at level 0 poses nothing.
        let posed = build_joint_matrices(&model, &[Track { key: &walk, frame: 0.5, level: 0.0, priority: [0, 0] }]);
        assert!(near(posed[0].pos[0], 1.0), "a silent track: {}", posed[0].pos[0]);
        // The key's `TYPE` picks which of a track's two levels a node takes (`0x43eeb0:154-157`):
        // a node whose type meets it takes the high one, any other the low. The hit's type is
        // `0xf`: a `0x10` node does not meet it, so the hit plays at level 0 beside the walk and
        // the two average; a `0x1` node takes level 2 and the hit is the whole pose.
        let mut typed = hit.clone();
        typed.key_type = 0xf;
        model.nodes[0].kind = 0x10;
        let posed = build_joint_matrices(
            &model,
            &[
                Track { key: &walk, frame: 0.5, level: 1.0, priority: [0, 0] },
                Track { key: &typed, frame: 0.0, level: 1.0, priority: [0, 2] },
            ],
        );
        assert!(near(posed[0].pos[0], 1.0 + (1.5 - 2.0) / 2.0), "an unmet type takes the low level: {}", posed[0].pos[0]);
        model.nodes[0].kind = 0x1;
        let posed = build_joint_matrices(
            &model,
            &[
                Track { key: &walk, frame: 0.5, level: 1.0, priority: [0, 0] },
                Track { key: &typed, frame: 0.0, level: 1.0, priority: [0, 2] },
            ],
        );
        assert!(near(posed[0].pos[0], -1.0), "a met type takes the high level: {}", posed[0].pos[0]);
    }

    /// A two-node puppet whose parent is stored *after* its child, both with pivots —
    /// the case that has to resolve by index and compose the parent's pivot.
    fn puppet() -> Model {
        Model {
            materials: Vec::new(),
            meshes: Vec::new(),
            geosets: 1,
            meshes_per_geoset: 0,
            nodes: vec![
                Node { mesh: -1, parent: 1, pos: [0.0, 0.0, 0.0], rot: [0.0; 3], pivot: [0.0, 0.0, 0.5], ..Default::default() },
                Node { mesh: -1, parent: -1, pos: [1.0, 0.0, 0.0], rot: [0.0; 3], pivot: [0.0, 0.0, 2.0], ..Default::default() },
            ],
            radius: 0.0,
            insert_offset: [0.0; 3],
        }
    }

    /// `joint[n] = joint[parent] * T(-parent.pivot) * [R|pos] * T(n.pivot)`: a child sits
    /// at its parent's pivot, not at the parent's origin, and the parent may come later
    /// in the node table.
    #[test]
    fn composes_through_a_later_parent_and_its_pivot() {
        let model = puppet();
        let world = pose_nodes(&model, None, 0.0);
        // Root: pos + its own pivot.
        assert_eq!(world[1].pos, [1.0, 0.0, 2.0]);
        // Child: parent's translation, minus the parent's pivot, plus its own pivot.
        assert_eq!(world[0].pos, [1.0, 0.0, 0.5]);
        // A vertex of the child's mesh is that far from the origin.
        let v = world[0].apply([0.0, 0.0, 0.0]);
        assert_eq!(v, [1.0, 0.0, 0.5]);
    }

    /// Rotating the parent swings the child: pitch is about X, and the child swings about
    /// the *parent's* pivot, so a 90 degree pitch maps +Z onto -Y.
    #[test]
    fn parent_rotation_swings_the_child() {
        let mut model = puppet();
        model.nodes[1].rot = [90.0, 0.0, 0.0];
        model.nodes[0].pos = [0.0, 0.0, 0.0];
        model.nodes[1].pivot = [0.0; 3];
        let world = pose_nodes(&model, None, 0.0);
        let v = world[0].apply([0.0, 0.0, 1.0]);
        assert!(v[1] < -0.99, "pitch 90 should send +Z to -Y, got {v:?}");
        assert!(v[2].abs() < 1e-4, "and leave no Z, got {v:?}");
    }
}