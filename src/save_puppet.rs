//! Port equivalents of the active tracks and puppet modes saved by `sithDSS_PuppetStatus`.

use std::collections::BTreeMap;

use crate::runtime::Runtime;

type Key = (String, i32, i32);

#[derive(Default)]
struct State {
    keys: BTreeMap<usize, Key>,
    armed: BTreeMap<usize, u32>,
    movement: BTreeMap<usize, u32>,
    animation: BTreeMap<usize, (String, String, f32)>,
}

fn word(out: &mut Vec<u8>, value: u32) {
    out.extend_from_slice(&value.to_le_bytes());
}

// The engine saves four track records including each key's identity. The port has one
// script-selected key; its flags and frame represent the port's track state.
// PuppetStatus also saves the armed and movement words (SetArmedMode/SetMoveMode).
pub(crate) fn capture(rt: &Runtime) -> Vec<u8> {
    let mut out = Vec::new();
    word(&mut out, 0);
    let mut count = 0u32;
    for index in 0..rt.things.len() {
        let key = rt.play_key.get(&index);
        let armed = rt.armed_mode.get(&index);
        let movement = rt.movement_mode.get(&index);
        let animation = rt.render_animation.get(&index);
        let mask = u32::from(key.is_some()) | (u32::from(animation.is_some()) << 1)
            | (u32::from(armed.is_some()) << 2) | (u32::from(movement.is_some()) << 3);
        if mask == 0 { continue; }
        count += 1;
        word(&mut out, index as u32);
        word(&mut out, mask);
        if let Some((name, flags, frame)) = key {
            word(&mut out, name.len() as u32);
            out.extend_from_slice(name.as_bytes());
            word(&mut out, *flags as u32);
            word(&mut out, *frame as u32);
        }
        if let Some((state, key, phase)) = animation {
            word(&mut out, state.len() as u32);
            out.extend_from_slice(state.as_bytes());
            word(&mut out, key.len() as u32);
            out.extend_from_slice(key.as_bytes());
            word(&mut out, phase.to_bits());
        }
        if let Some(value) = armed { word(&mut out, *value); }
        if let Some(value) = movement { word(&mut out, *value); }
    }
    out[..4].copy_from_slice(&count.to_le_bytes());
    out
}

struct Reader<'a> { data: &'a [u8], at: usize }
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.at.checked_add(n)?;
        let bytes = self.data.get(self.at..end)?;
        self.at = end;
        Some(bytes)
    }
    fn word(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
}

fn parse(data: &[u8], thing_count: usize) -> Option<State> {
    let mut reader = Reader { data, at: 0 };
    let count = reader.word()? as usize;
    if count > thing_count || count > data.len() / 8 { return None; }
    let mut state = State::default();
    let mut previous = None;
    for _ in 0..count {
        let index = reader.word()? as usize;
        let mask = reader.word()?;
        if index >= thing_count || previous.is_some_and(|last| index <= last)
            || mask == 0 || mask & !15 != 0 {
            return None;
        }
        previous = Some(index);
        if mask & 1 != 0 {
            let len = reader.word()? as usize;
            let name = std::str::from_utf8(reader.take(len)?).ok()?.to_owned();
            let flags = reader.word()? as i32;
            let frame = reader.word()? as i32;
            state.keys.insert(index, (name, flags, frame));
        }
        if mask & 2 != 0 {
            let len = reader.word()? as usize;
            let animation_state = std::str::from_utf8(reader.take(len)?).ok()?.to_owned();
            let len = reader.word()? as usize;
            let key = std::str::from_utf8(reader.take(len)?).ok()?.to_owned();
            let phase = f32::from_bits(reader.word()?);
            if !phase.is_finite() { return None; }
            state.animation.insert(index, (animation_state, key, phase));
        }
        if mask & 4 != 0 { state.armed.insert(index, reader.word()?); }
        if mask & 8 != 0 { state.movement.insert(index, reader.word()?); }
    }
    (reader.at == data.len()).then_some(state)
}

pub(crate) fn validate(data: &[u8], thing_count: usize) -> bool {
    parse(data, thing_count).is_some()
}

pub(crate) fn restore(rt: &mut Runtime, data: &[u8]) {
    // Older snapshots have no puppet section and must not retain the current slot's state.
    let state = if data.is_empty() { State::default() } else {
        let Some(state) = parse(data, rt.things.len()) else { return };
        state
    };
    rt.play_key = state.keys;
    rt.key_base.clear();
    rt.armed_mode = state.armed;
    rt.movement_mode = state.movement;
    // The next stride of each thing writes its entry and stamps the fidget clock afresh.
    rt.puppet_idle.clear();
    rt.restored_animation = state.animation.clone();
    rt.render_animation = state.animation;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jkl::{Level, Template};

    fn runtime() -> Runtime {
        let mut level = Level { thing_capacity: 1, ..Default::default() };
        level.templates.push(Template {
            name: "actor".into(), base: None,
            params: vec![("type".into(), "actor".into())], model3d: None, sprite: None,
        });
        Runtime::new(&level)
    }

    #[test]
    fn restores_active_track_and_modes_after_slot_reuse() {
        let mut rt = runtime();
        assert_eq!(rt.spawn_at("actor".into(), [0.0; 3], 0, [0.0; 3]), Some(0));
        rt.play_key.insert(0, ("walk.key".into(), 0x24, 7));
        rt.armed_mode.insert(0, 2);
        rt.movement_mode.insert(0, 1);
        rt.render_animation.insert(0, ("walking".into(), "walk.key".into(), 0.375));
        let saved = capture(&rt);
        assert!(validate(&saved, rt.things.len()));
        rt.sith_thing_destroy_thing(0);
        assert_eq!(rt.spawn_at("actor".into(), [0.0; 3], 0, [0.0; 3]), Some(0));
        rt.play_key.insert(0, ("other.key".into(), 0, 0));
        rt.render_animation.insert(0, ("other".into(), "other.key".into(), 0.0));
        rt.restored_animation.insert(0, ("stale".into(), "stale.key".into(), 1.0));
        restore(&mut rt, &saved);
        assert_eq!(rt.play_key.get(&0), Some(&("walk.key".into(), 0x24, 7)));
        assert_eq!(rt.armed_mode.get(&0), Some(&2));
        assert_eq!(rt.movement_mode.get(&0), Some(&1));
        let animation = ("walking".into(), "walk.key".into(), 0.375);
        assert_eq!(rt.render_animation.get(&0), Some(&animation));
        assert_eq!(rt.restored_animation.get(&0), Some(&animation));
        restore(&mut rt, &[]);
        assert!(rt.play_key.is_empty() && rt.key_base.is_empty());
        assert!(rt.armed_mode.is_empty() && rt.movement_mode.is_empty());
        assert!(rt.render_animation.is_empty() && rt.restored_animation.is_empty());
    }

    #[test]
    fn rejects_malformed_records_without_changing_state() {
        let mut rt = runtime();
        rt.play_key.insert(0, ("a.key".into(), 4, 3));
        let bytes = capture(&rt);
        for end in 0..bytes.len() {
            assert!(!validate(&bytes[..end], 1));
            restore(&mut rt, &bytes[..end]);
            if end == 0 { rt.play_key.insert(0, ("a.key".into(), 4, 3)); }
            assert_eq!(rt.play_key.get(&0), Some(&("a.key".into(), 4, 3)));
        }
        let mut bad = bytes.clone();
        bad[4..8].copy_from_slice(&1u32.to_le_bytes());
        assert!(!validate(&bad, 1));
        let mut extra = bytes;
        extra.push(0);
        assert!(!validate(&extra, 1));
    }

    #[test]
    fn absent_animation_clears_both_maps() {
        let mut rt = runtime();
        let saved = capture(&rt);
        rt.render_animation.insert(0, ("old".into(), "old.key".into(), 0.5));
        rt.restored_animation.insert(0, ("pending".into(), "pending.key".into(), 0.25));
        restore(&mut rt, &saved);
        assert!(rt.render_animation.is_empty());
        assert!(rt.restored_animation.is_empty());
    }

    #[test]
    fn rejects_malformed_animation_without_changing_state() {
        let mut rt = runtime();
        let animation = ("s".into(), "k".into(), 0.5);
        rt.render_animation.insert(0, animation);
        let pending = ("pending".into(), "pending.key".into(), 0.25);
        rt.restored_animation.insert(0, pending.clone());
        let bytes = capture(&rt);
        assert!(validate(&bytes, 1));
        for end in 1..bytes.len() {
            assert!(!validate(&bytes[..end], 1));
            restore(&mut rt, &bytes[..end]);
            assert_eq!(rt.render_animation.get(&0), Some(&("s".into(), "k".into(), 0.5)));
            assert_eq!(rt.restored_animation.get(&0), Some(&pending));
        }
        for offset in [16, 21] {
            let mut bad = bytes.clone();
            bad[offset] = 0xff;
            assert!(!validate(&bad, 1));
        }
        for phase in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
            let mut bad = bytes.clone();
            let start = bad.len() - 4;
            bad[start..].copy_from_slice(&phase.to_bits().to_le_bytes());
            assert!(!validate(&bad, 1));
            restore(&mut rt, &bad);
            assert_eq!(rt.restored_animation.get(&0), Some(&pending));
        }
        let mut bad = bytes;
        bad[8..12].copy_from_slice(&16u32.to_le_bytes());
        assert!(!validate(&bad, 1));
    }
}
