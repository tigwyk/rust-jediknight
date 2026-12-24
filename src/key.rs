//! `.key` keyframe animation — plain text, same authoring pipeline as `.3do`.
//!
//! The header carries the frame count and rate; the body is one block per animated
//! node, each naming the mesh it poses and listing its per-frame transform:
//!
//! ```text
//! SECTION: HEADER
//! FLAGS  0x0000
//! TYPE   0xFFFF
//! FRAMES 109
//! FPS    15.000
//! JOINTS 1
//!
//! SECTION: KEYFRAME NODES
//! NODES 1
//! NODE    0
//! MESH NAME tie~bmb
//! ENTRIES 109
//! # num:   frame:   flags:      x:      y:      z:      p:      y:      r:
//!    0:        0   0x0001  0.0005 -0.0008  0.0001  0.0 0.0 0.0
//!                          0.0 0.0 0.0224 0.0 0.0 0.0
//! ```
//!
//! The continuation line is the per-frame delta (dx dy dz dp dy dr); some files omit
//! it, so it is absorbed only when the following line has six bare numbers.

/// One animation entry: the node's transform at one frame, plus its delta.
#[derive(Debug, Clone, PartialEq)]
pub struct Frame {
    pub frame: u32,
    pub flags: u32,
    pub pos: [f32; 3],
    pub rot: [f32; 3],
    /// The continuation line's first three numbers, added per frame under flag `0x1`.
    pub delta: [f32; 3],
    /// Its last three, the rotation's own, added per frame under flag `0x2`
    /// (`rdPuppet_BuildJointMatrices`, `0x43eeb0:169-181`).
    pub rot_delta: [f32; 3],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Node {
    /// Mesh the node poses, as the file spells it (`tie~bmb`).
    pub mesh: String,
    pub frames: Vec<Frame>,
    /// What the file says this node carries, so a truncated parse is detectable.
    pub declared_entries: usize,
}

impl Node {
    /// The pose at a fractional frame: the last entry at or before it. The engine moves that
    /// entry by its deltas over the frames past it (`rdPuppet_BuildJointMatrices`,
    /// `0x43eeb0:169-181`), which `tdo::blended_local` does with what this answers.
    pub fn at(&self, frame: f32) -> Option<&Frame> {
        self.frames.iter().rev().find(|f| f.frame as f32 <= frame).or_else(|| self.frames.first())
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Key {
    pub frames: usize,
    pub fps: f32,
    pub joints: usize,
    /// What the header says the node count is.
    pub declared_nodes: usize,
    /// The header's `TYPE` (`key + 0x2c`): the hierarchy levels a track on this key poses at its
    /// high priority are the nodes whose own type meets it (`rdPuppet_BuildJointMatrices`
    /// `0x43eeb0:154-157`); the rest take the low one.
    pub key_type: u32,
    pub nodes: Vec<Node>,
    /// `SECTION: MARKERS`: the frame each marker sits on and the message it carries, which
    /// `rdPuppet_AdvanceTrack` (`0x43eaa0`) hands the track's callback as the track passes it.
    /// At most 8, as the loader allows.
    pub markers: Vec<(f32, u32)>,
}

impl Key {
    /// Whether this keyframe animates anything: a file with nodes and entries.
    pub fn is_drawable(&self) -> bool {
        self.frames > 0 && self.nodes.iter().any(|n| !n.frames.is_empty())
    }

    /// Total entries across all nodes, for the coverage report.
    pub fn entries(&self) -> usize {
        self.nodes.iter().map(|n| n.frames.len()).sum()
    }

    /// Whether every node's entry block came out as long as the file claims. A false
    /// here means the parser lost rows, not that the file is odd.
    pub fn complete(&self) -> bool {
        self.declared_nodes == self.nodes.len()
            && self.nodes.iter().all(|n| n.frames.len() == n.declared_entries)
    }
}

fn numbers(line: &str) -> Vec<&str> {
    line.split_whitespace().collect()
}

fn six(tokens: &[&str]) -> Option<[f32; 3]> {
    let mut out = [0.0f32; 3];
    for (i, slot) in out.iter_mut().enumerate() {
        *slot = tokens.get(i)?.parse().ok()?;
    }
    Some(out)
}

/// The float `sscanf("%f")` reads: the longest prefix that parses, so `2.5abc` is 2.5.
fn scan_float(text: &str) -> Option<f32> {
    (1..=text.len())
        .rev()
        .filter(|&end| text.is_char_boundary(end))
        .find_map(|end| text[..end].parse().ok())
}

/// The integer `sscanf("%d")` reads: an optional sign then the digit run, so `4.000000` is 4.
fn scan_int(text: &str) -> Option<i32> {
    let digits = text.trim_start_matches(['+', '-']).bytes().take_while(u8::is_ascii_digit).count();
    let end = usize::from(text.starts_with(['+', '-'])) + digits;
    (digits > 0).then(|| text[..end].parse().ok()).flatten()
}

/// Parse a `.key` file. Never fails: a malformed file simply yields no nodes, which
/// the coverage audit reports as undecoded rather than crashing a level sweep.
pub fn parse(text: &str) -> Key {
    let mut key = Key::default();
    let mut lines = text.lines().peekable();

    while let Some(raw) = lines.next() {
        let line = raw.trim();
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let tokens = numbers(line);

        // Header scalars. `FRAMES`/`FPS`/`JOINTS` only appear in the header, so they
        // need no section tracking.
        match tokens.first().copied() {
            Some("FRAMES") => {
                key.frames = tokens.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                continue;
            }
            Some("MARKERS") => {
                // `rdKeyframe_LoadEntry` (`0x44aca0:105-131`) reads the count, and a count over 8
                // fails the whole key, then one `<frame> <message>` pair per line.
                let count = tokens.get(1).and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
                if count > 8 {
                    key = Key::default();
                    return key;
                }
                while key.markers.len() < count {
                    let Some(row) = lines.next() else { break };
                    let row = row.trim();
                    if row.is_empty() || row.starts_with('#') {
                        continue;
                    }
                    let tokens = numbers(row);
                    let pair = (
                        tokens.first().and_then(|v| scan_float(v)),
                        tokens.get(1).and_then(|v| scan_int(v)).map(|message| message as u32),
                    );
                    let (Some(frame), Some(message)) = pair else {
                        // The loader's failed `%f %d` read aborts the whole key.
                        key = Key::default();
                        return key;
                    };
                    key.markers.push((frame, message));
                }
                continue;
            }
            Some("FPS") => {
                key.fps = tokens.get(1).and_then(|v| v.parse().ok()).unwrap_or(0.0);
                continue;
            }
            Some("JOINTS") => {
                key.joints = tokens.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                continue;
            }
            Some("TYPE") => {
                key.key_type = tokens
                    .get(1)
                    .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
                    .unwrap_or(0);
                continue;
            }
            Some("NODES") => {
                key.declared_nodes = tokens.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                continue;
            }
            Some("ENTRIES") => {
                if let Some(node) = key.nodes.last_mut() {
                    node.declared_entries =
                        tokens.get(1).and_then(|v| v.parse().ok()).unwrap_or(0);
                }
                continue;
            }
            Some("MESH") if tokens.get(1) == Some(&"NAME") => {
                key.nodes.push(Node {
                    mesh: tokens.get(2).copied().unwrap_or_default().to_string(),
                    frames: Vec::new(),
                    declared_entries: 0,
                });
                continue;
            }
            _ => {}
        }

        // An entry line starts with `<index>:`, then frame, flags and six floats.
        let Some(first) = tokens.first() else { continue };
        if !first.ends_with(':') {
            // A continuation line: six bare numbers are the previous entry's delta.
            if tokens.len() == 6 {
                if let (Some(delta), Some(node)) = (six(&tokens), key.nodes.last_mut()) {
                    if let Some(rot_delta) = six(&tokens[3..])
                        && let Some(frame) = node.frames.last_mut()
                    {
                        frame.delta = delta;
                        frame.rot_delta = rot_delta;
                    }
                }
            }
            continue;
        }
        let (Some(frame), Some(flags), Some(pos), Some(rot)) = (
            tokens.get(1).and_then(|v| v.parse::<u32>().ok()),
            tokens.get(2).and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok()),
            six(&tokens[3.min(tokens.len())..]),
            six(&tokens[6.min(tokens.len())..]),
        ) else {
            continue;
        };
        let node = match key.nodes.last_mut() {
            Some(n) => n,
            None => continue,
        };
        node.frames.push(Frame { frame, flags, pos, rot, delta: [0.0; 3], rot_delta: [0.0; 3] });
    }

    // Files that declare the frame count but no per-node block still describe a length.
    key
}

#[cfg(test)]
mod tests {
    use super::parse;

    const SHIPPED: &str = "# KEYFRAME '01VTieB.key' created from 'D:\\Jedi\\...'\n\
        \n\
        ###############\n\
        SECTION: HEADER\n\
        \n\
        FLAGS  0x0000\n\
        TYPE   0xFFFF\n\
        FRAMES 3\n\
        FPS    15.000\n\
        JOINTS 1\n\
        \n\
        SECTION: KEYFRAME NODES\n\
        \n\
        NODES 1\n\
        \n\
        NODE    0\n\
        MESH NAME tie~bmb\n\
        ENTRIES 3\n\
        \n\
        # num:   frame:   flags:           x:\n\
           0:        0   0x0001   0.0005  -0.0008   0.0001   0.0  0.0  0.0\n\
                                 0.0  0.0  0.0224  0.0  0.0  0.0\n\
           1:        1   0x0003   0.0005  -0.0008   0.0225   0.0  0.0  0.0\n\
                                 0.0  0.0  0.0181  -0.04  0.0  0.0\n\
           2:        2   0x0003   0.0005  -0.0008   0.0406  359.9 0.0  0.0\n\
        ";

    #[test]
    fn reads_a_keyframe_file() {
        let key = parse(SHIPPED);
        assert_eq!((key.frames, key.fps as u32, key.joints), (3, 15, 1));
        assert!(key.is_drawable());
        assert_eq!(key.nodes.len(), 1);
        let node = &key.nodes[0];
        assert_eq!(node.mesh, "tie~bmb");
        assert_eq!(node.frames.len(), 3);
        assert_eq!(node.frames[1].pos[2], 0.0225);
        // The continuation line is the delta, when the file carries one.
        assert_eq!(node.frames[0].delta[2], 0.0224);
        assert_eq!(node.frames[2].delta, [0.0; 3]);
        assert_eq!(key.entries(), 3);
        assert!(key.complete());
    }

    /// `SECTION: MARKERS` (`rdKeyframe_LoadEntry` `0x44aca0:105-131`): the count, then one
    /// `<frame> <message>` pair a line. `kysabrf1.key` turns a blade's collision on at frame 2.5
    /// and off at 6.0. A count over 8 fails the whole key, as the loader's does.
    #[test]
    fn reads_the_markers_section() {
        let text = "SECTION: HEADER\nFRAMES 9\nFPS 15.000\nJOINTS 18\n\nSECTION: MARKERS\n\nMARKERS 2\n\
                    2.500000 4\n6.000000 5\n\nSECTION: KEYFRAME NODES\n\nNODES 1\n\nNODE 0\n\
                    MESH NAME $$$DUMMY\nENTRIES 1\n0: 0 0x0001 0.0 0.0 0.0 0.0 0.0 0.0\n";
        let key = parse(text);
        assert_eq!(key.markers, [(2.5, 4), (6.0, 5)]);
        assert_eq!(key.nodes.len(), 1, "the nodes after the markers still load");
        let key = parse(&text.replacen("MARKERS 2", "MARKERS 9", 1));
        assert_eq!((key.frames, key.nodes.len(), key.markers.len()), (0, 0, 0), "nine markers did not fail the key");
        let key = parse(&text.replacen("6.000000 5", "x", 1));
        assert_eq!((key.frames, key.nodes.len(), key.markers.len()), (0, 0, 0), "an unreadable marker row did not fail the key");
        // `sscanf("%f %d")` reads `4.000000` as 4 and `-1` as -1; both load.
        let key = parse(&text.replacen("6.000000 5", "6.000000 4.000000", 1));
        assert_eq!(key.markers[1], (6.0, 4), "a float message field loads as its integer prefix");
        let key = parse(&text.replacen("6.000000 5", "6x -1", 1));
        assert_eq!(key.markers[1], (6.0, u32::MAX), "a trailing sign and text after the float load");
    }
}
