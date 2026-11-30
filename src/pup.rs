//! `.pup` puppets — plain text, one per actor, tying a mesh to its animations.
//!
//! ```text
//! #puppet file for Boc (bo.3do) [Anthony 12/20/96]
//! Mode=0                # Idle
//! stand        bostand.key    0x00    0    0    # standing
//! walk        boleap.key    0x01    2    2    # "walk"
//! ...
//! mode=1, basedon=0    # weapon drawn
//! ...
//! joints
//! 0=5    # 0 = head
//! end
//! ```
//!
//! Each non-`mode=` line names a *state*: the animation name the AI asks for, the
//! `.key` file that plays it, a flags word, and the first/last frame of the loop.
//! `mode=` starts a new mode; its rows inherit the previous mode named by `basedon`.

/// The engine's animation names in index order (`sithPuppet`'s name table, `0x54b0f4` in the
/// shipped image): what `sithPuppet_UpdateThingMove`'s stride index and a `.pup` row's name both
/// name. Index 0 is the table's own placeholder.
pub const MODE_NAMES: [&str; 43] = [
    "--reserved--",
    "stand",
    "walk",
    "run",
    "walkback",
    "strafeleft",
    "straferight",
    "death",
    "fire",
    "fire3",
    "fire4",
    "death2",
    "hit",
    "hit2",
    "rising",
    "toss",
    "place",
    "drop",
    "fire2",
    "fall",
    "land",
    "crouchforward",
    "crouchback",
    "activate",
    "magic",
    "choke",
    "leap",
    "jump",
    "reserved",
    "block",
    "block2",
    "turnleft",
    "turnright",
    "fidget",
    "fidget2",
    "magic2",
    "magic3",
    "victory",
    "windup",
    "holster",
    "drawfists",
    "drawgun",
    "drawsaber",
];

#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// Animation name the AI and scripts ask for (`stand`, `walk`, `fire`).
    pub name: String,
    /// `.key` file that plays it, as the file spells it.
    pub key: String,
    pub flags: u32,
    /// Frame range the animation plays, inclusive.
    pub low: u8,
    pub high: u8,
    pub mode: usize,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Pup {
    pub states: Vec<State>,
    /// `(joint, node)` pairs from the `joints` block, in index order.
    pub joints: Vec<(u8, u8)>,
    /// Mode count, from the `mode=` lines.
    pub modes: usize,
    /// Each `mode=N, basedon=M` line, in file order.
    pub basedon: Vec<(usize, Option<usize>)>,
    /// Whether a `joints` block existed at all — `ra.pup` ships blank on purpose, so
    /// "no content" and "not a puppet" are different answers.
    pub has_joints_block: bool,
}

impl Pup {
    /// Whether the file described an actor at all. `tur1.pup` is joints only — a
    /// turret whose aim joints the AI drives, with no animation of its own.
    pub fn is_puppet(&self) -> bool {
        !self.states.is_empty() || !self.joints.is_empty() || self.has_joints_block
    }

    /// Every state needs a key file. Frame ranges are data, not a check: `ky.pup`
    /// ships `turnleft kyturnr.key 3..2`, a one-frame range authored backwards.
    pub fn complete(&self) -> bool {
        self.states.iter().all(|s| !s.key.is_empty())
    }

    /// Whether the puppet has a row named `name` for move mode `mode`: the row itself or, through
    /// the `basedon=` chain, the row of a mode it was copied from (`sithAnimClass_LoadPupEntry`
    /// `0x4e5180` copies the base mode's 43 slots before the new mode's own rows are read). This is
    /// `sithPuppet_PlayMode` (`0x4e47d0:17-20`): the slot `mode + move_mode * 0x2b + 2` is read
    /// and `-1` is answered when its key pointer is 0.
    pub fn has_state_in_mode(&self, name: &str, mode: u32) -> bool {
        let mut current = Some(mode as usize);
        // The shipped chains are two deep at most; the bound also stops a malformed file looping.
        for _ in 0..8 {
            let Some(m) = current else { break };
            if self.states.iter().any(|s| s.mode == m && s.name == name) {
                return true;
            }
            current = self.basedon.iter().find(|(n, _)| *n == m).and_then(|(_, base)| *base);
        }
        false
    }

    /// Every row move mode `mode` plays: the mode's own rows, then the rows of the mode its
    /// `basedon=` names that it does not define itself (`sithAnimClass_LoadPupEntry`, `0x4e5180`,
    /// copies the base mode's slots before the new mode's rows are read).
    pub fn rows_in_mode(&self, mode: usize) -> Vec<&State> {
        let mut rows: Vec<&State> = Vec::new();
        let mut current = Some(mode);
        // The shipped chains are two deep at most; the bound also stops a malformed file looping.
        for _ in 0..8 {
            let Some(m) = current else { break };
            for state in self.states.iter().filter(|s| s.mode == m) {
                if !rows.iter().any(|row| row.name == state.name) {
                    rows.push(state);
                }
            }
            current = self.basedon.iter().find(|(n, _)| *n == m).and_then(|(_, base)| *base);
        }
        rows
    }
}

/// Parse one `.pup`. Never fails: an unreadable file yields no states.
pub fn parse(text: &str) -> Pup {
    let mut pup = Pup::default();
    let mut mode = 0usize;
    let mut in_joints = false;

    for raw in text.lines() {
        // `#` starts a comment; the shipped files never quote one.
        let line = match raw.split_once('#') {
            Some((code, _)) => code.trim(),
            None => raw.trim(),
        };
        if line.is_empty() {
            continue;
        }
        if in_joints {
            if line.eq_ignore_ascii_case("end") {
                in_joints = false;
                continue;
            }
            if let Some((joint, node)) = line.split_once('=') {
                if let (Ok(j), Ok(n)) = (joint.trim().parse(), node.trim().parse()) {
                    pup.joints.push((j, n));
                }
            }
            continue;
        }
        if line.eq_ignore_ascii_case("joints") {
            in_joints = true;
            pup.has_joints_block = true;
            continue;
        }
        if line.to_ascii_lowercase().starts_with("mode=") {
            // `Mode=0` opens mode 0; `mode=1, basedon=0` opens mode 1.
            mode = line[5..]
                .split(',')
                .next()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(mode + 1);
            let base = line[5..]
                .split(',')
                .find_map(|v| v.trim().strip_prefix("basedon="))
                .and_then(|v| v.trim().parse().ok());
            pup.basedon.push((mode, base));
            pup.modes = pup.modes.max(mode + 1);
            continue;
        }
        let tokens: Vec<&str> = line.split_whitespace().collect();
        let (Some(name), Some(key)) = (tokens.first(), tokens.get(1)) else { continue };
        let flags = tokens
            .get(2)
            .and_then(|v| u32::from_str_radix(v.trim_start_matches("0x"), 16).ok())
            .unwrap_or(0);
        let low = tokens.get(3).and_then(|v| v.parse().ok()).unwrap_or(0);
        let high = tokens.get(4).and_then(|v| v.parse().ok()).unwrap_or(low);
        pup.states.push(State {
            name: name.to_ascii_lowercase(),
            key: key.to_string(),
            flags,
            low,
            high,
            mode,
        });
    }
    // A file with states but no `mode=` line still opens mode 0.
    if pup.modes == 0 && !pup.states.is_empty() {
        pup.modes = 1;
    }
    pup
}

#[cfg(test)]
mod tests {
    use super::parse;

    const SHIPPED: &str = "#puppet file for Boc (bo.3do) [Anthony 12/20/96]\n\
        Mode=0\t\t\t\t# Idle\n\
        stand\t\tbostand.key\t0x00\t0\t0\t# standing\n\
        walk\t\tboleap.key\t0x01\t2\t2\t# \"walk\"\n\
        death\t\tbodie.key\t0x14\t5\t5\t# die\n\
        mode=1, basedon=0\t# weapon drawn\n\
        stand\t\tbostand.key\t0x00\t0\t0\n\
        \n\
        joints\n\
        0=5\t# 0 = head\n\
        1=13\t# 1 = neck\n\
        end\n\
        ";

    #[test]
    fn reads_a_puppet() {
        let pup = parse(SHIPPED);
        assert!(pup.is_puppet());
        assert!(pup.complete());
        assert_eq!(pup.modes, 2);
        assert_eq!(pup.states.len(), 4);
        let walk = pup.states.iter().find(|s| s.name == "walk").unwrap();
        assert_eq!(walk.key, "boleap.key");
        assert_eq!((walk.flags, walk.low, walk.high, walk.mode), (1, 2, 2, 0));
        // The second `stand` belongs to the weapon-drawn mode.
        assert_eq!(pup.states[3].name, "stand");
        assert_eq!(pup.states[3].mode, 1);
        assert_eq!(pup.joints, vec![(0, 5), (1, 13)]);
    }

    /// `sithAnimClass_LoadPupEntry` (`0x4e5180`) copies a `basedon=` mode's 43 rows into the
    /// new mode before its own rows are read, so a row is found in the mode or in its base.
    #[test]
    fn finds_a_row_through_the_basedon_chain() {
        let pup = parse("stand\ta.key\t0x00\t0\t0\njump\tbojump.key\t0x00\t0\t0\nmode=1, basedon=0\nstand\tb.key\t0x00\t0\t0\nmode=2\nstand\tc.key\t0x00\t0\t0\n");
        assert!(pup.has_state_in_mode("jump", 0));
        assert!(pup.has_state_in_mode("jump", 1));
        assert!(!pup.has_state_in_mode("jump", 2));
        assert!(!pup.has_state_in_mode("leap", 0));
    }

    /// `sithAnimClass_LoadPupEntry` (`0x4e5180`) copies a `basedon=` mode's rows before the
    /// mode's own are read, so `ky.pup`'s gun-swim block (4, based on the swim block 3) plays the
    /// swim rows under its own `fire`, never the land block's.
    #[test]
    fn a_block_takes_the_rows_it_does_not_define_from_its_base() {
        let pup = parse(
            "stand\tland.key\t0x00\t0\t0\nwalk\tlandwalk.key\t0x01\t2\t2\n\
             mode=1, basedon=0\nstand\taim.key\t0x00\t0\t0\n\
             mode=3\nstand\ttread.key\t0x00\t2\t2\nwalk\tswim.key\t0x00\t2\t2\n\
             mode=4, basedon=3\nfire\tswimfire.key\t0x28\t1\t3\n",
        );
        let keys = |mode: usize| -> Vec<(&str, &str)> {
            pup.rows_in_mode(mode).iter().map(|row| (row.name.as_str(), row.key.as_str())).collect()
        };
        assert_eq!(keys(4), [("fire", "swimfire.key"), ("stand", "tread.key"), ("walk", "swim.key")]);
        assert_eq!(keys(1), [("stand", "aim.key"), ("walk", "landwalk.key")]);
        assert_eq!(keys(0), [("stand", "land.key"), ("walk", "landwalk.key")]);
    }
}