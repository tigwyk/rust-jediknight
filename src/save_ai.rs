//! Saved AI state. The class is stored as parsed data because the runtime discards its name.

use std::collections::{BTreeMap, BTreeSet};
use crate::runtime::Runtime;

fn u32_out(out: &mut Vec<u8>, value: u32) { out.extend_from_slice(&value.to_le_bytes()); }
fn float_out(out: &mut Vec<u8>, value: f32) { u32_out(out, value.to_bits()); }
fn string_out(out: &mut Vec<u8>, value: &str) {
    u32_out(out, value.len() as u32);
    out.extend_from_slice(value.as_bytes());
}

struct Reader<'a> { data: &'a [u8], pos: usize }
impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let end = self.pos.checked_add(n)?;
        let bytes = self.data.get(self.pos..end)?;
        self.pos = end;
        Some(bytes)
    }
    fn u32(&mut self) -> Option<u32> { Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?)) }
    fn float(&mut self) -> Option<f32> { Some(f32::from_bits(self.u32()?)) }
    fn string(&mut self) -> Option<String> {
        let n = self.u32()? as usize;
        Some(std::str::from_utf8(self.take(n)?).ok()?.to_owned())
    }
    fn count(&mut self, min_size: usize) -> Option<usize> {
        let n = self.u32()? as usize;
        (n <= (self.data.len() - self.pos) / min_size).then_some(n)
    }
}

fn class_out(out: &mut Vec<u8>, class: &crate::ai::Ai) {
    for value in [class.alignment, class.rank, class.fov, class.maxstep, class.sightdist, class.heardist, class.accuracy] { float_out(out, value); }
    u32_out(out, class.instincts.len() as u32);
    for instinct in &class.instincts {
        string_out(out, &instinct.name);
        float_out(out, instinct.weight);
        u32_out(out, instinct.args.len() as u32);
        for &value in &instinct.args { float_out(out, value); }
    }
    u32_out(out, class.params.len() as u32);
    for (name, &value) in &class.params { string_out(out, name); float_out(out, value); }
}
fn class_in(r: &mut Reader<'_>) -> Option<crate::ai::Ai> {
    let alignment = r.float()?;
    let rank = r.float()?;
    let fov = r.float()?;
    let maxstep = r.float()?;
    let sightdist = r.float()?;
    let heardist = r.float()?;
    let accuracy = r.float()?;
    let mut instincts = Vec::new();
    for _ in 0..r.count(12)? {
        let name = r.string()?;
        let weight = r.float()?;
        let mut args = Vec::new();
        for _ in 0..r.count(4)? { args.push(r.float()?); }
        instincts.push(crate::ai::Instinct { name, weight, args });
    }
    let mut params = BTreeMap::new();
    for _ in 0..r.count(8)? {
        let name = r.string()?;
        if params.insert(name, r.float()?).is_some() { return None; }
    }
    Some(crate::ai::Ai { alignment, rank, fov, maxstep, sightdist, heardist, accuracy, instincts, params })
}

fn map_out<T>(out: &mut Vec<u8>, map: &BTreeMap<usize, T>, count: usize, mut write: impl FnMut(&mut Vec<u8>, &T)) {
    let entries = map.range(..count);
    u32_out(out, entries.clone().count() as u32);
    for (&index, value) in entries { u32_out(out, index as u32); write(out, value); }
}
fn map_in<T>(r: &mut Reader<'_>, thing_count: usize, min_size: usize, mut read: impl FnMut(&mut Reader<'_>) -> Option<T>) -> Option<BTreeMap<usize, T>> {
    let mut map = BTreeMap::new();
    for _ in 0..r.count(4 + min_size)? {
        let index = r.u32()? as usize;
        if index >= thing_count || map.contains_key(&index) { return None; }
        map.insert(index, read(r)?);
    }
    Some(map)
}
fn set_in(r: &mut Reader<'_>, thing_count: usize) -> Option<BTreeSet<usize>> {
    let mut set = BTreeSet::new();
    for _ in 0..r.count(4)? {
        let index = r.u32()? as usize;
        if index >= thing_count || !set.insert(index) { return None; }
    }
    Some(set)
}
fn vec_out<const N: usize>(out: &mut Vec<u8>, value: &[f32; N]) {
    for &v in value { float_out(out, v); }
}
fn vec_in<const N: usize>(r: &mut Reader<'_>) -> Option<[f32; N]> {
    let mut value = [0.0; N];
    for v in &mut value { *v = r.float()?; }
    Some(value)
}

struct Saved {
    classes: BTreeMap<usize, crate::ai::Ai>,
    flags: BTreeMap<usize, u32>,
    inst: BTreeMap<usize, Vec<f32>>,
    words: BTreeMap<(usize, usize), f32>,
    next: BTreeMap<usize, f32>,
    movement: BTreeMap<usize, [f32; 3]>,
    look: BTreeMap<usize, [f32; 2]>,
    last_seen: BTreeMap<usize, [f32; 3]>,
    last_seen_at: BTreeMap<usize, f32>,
    watched_seen: BTreeMap<usize, [f32; 3]>,
    watched_seen_at: BTreeMap<usize, f32>,
    speed: BTreeMap<usize, f32>,
    lock: BTreeMap<usize, f32>,
    home: BTreeMap<usize, [f32; 3]>,
    home_look: BTreeMap<usize, [f32; 3]>,
    move_thing: BTreeMap<usize, usize>,
    fire_target: BTreeMap<usize, usize>,
    withdraw: BTreeMap<usize, (usize, Option<f32>)>,
    firing: Option<BTreeMap<usize, [f32; 2]>>,
    scripted: Option<BTreeMap<usize, [f32; 3]>>,
    fire_target_view: Option<(BTreeMap<usize, [f32; 3]>, BTreeMap<usize, crate::runtime::AiView>)>,
    flee: Option<(BTreeMap<usize, usize>, BTreeMap<usize, f32>)>,
}

pub(crate) fn capture(rt: &Runtime) -> Vec<u8> {
    let mut out = b"AI07".to_vec();
    let count = rt.things.len();
    map_out(&mut out, &rt.ai, count, class_out);
    map_out(&mut out, &rt.ai_flags, count, |o, v| u32_out(o, *v));
    map_out(&mut out, &rt.ai_inst, count, |o, v| {
        u32_out(o, v.len() as u32);
        for &x in v { float_out(o, x); }
    });
    let words = rt.ai_inst_word.iter().filter(|((actor, slot), _)| *actor < count && *slot <= u32::MAX as usize);
    u32_out(&mut out, words.clone().count() as u32);
    for (&(actor, slot), &value) in words { u32_out(&mut out, actor as u32); u32_out(&mut out, slot as u32); float_out(&mut out, value); }
    map_out(&mut out, &rt.ai_next_due, count, |o, v| float_out(o, *v));
    map_out(&mut out, &rt.ai_move, count, vec_out);
    map_out(&mut out, &rt.ai_look_dir, count, vec_out);
    map_out(&mut out, &rt.ai_move_speed, count, |o, v| float_out(o, *v));
    map_out(&mut out, &rt.ai_last_seen, count, vec_out);
    map_out(&mut out, &rt.ai_last_seen_at, count, |o, v| float_out(o, *v));
    map_out(&mut out, &rt.ai_watched_seen, count, vec_out);
    map_out(&mut out, &rt.ai_watched_seen_at, count, |o, v| float_out(o, *v));
    map_out(&mut out, &rt.ai_move_lock, count, |o, v| float_out(o, *v));
    map_out(&mut out, &rt.ai_home, count, vec_out);
    map_out(&mut out, &rt.ai_home_look, count, vec_out);
    for map in [&rt.ai_move_thing, &rt.ai_fire_target] {
        let refs = map.iter().filter(|(actor, target)| **actor < count && **target < count);
        u32_out(&mut out, refs.clone().count() as u32);
        for (&actor, &target) in refs { u32_out(&mut out, actor as u32); u32_out(&mut out, target as u32); }
    }
    let withdrawals = rt.ai_withdraw.iter().filter(|(actor, (target, _))| **actor < count && *target < count);
    u32_out(&mut out, withdrawals.clone().count() as u32);
    for (&actor, &(target, until)) in withdrawals {
        u32_out(&mut out, actor as u32);
        u32_out(&mut out, target as u32);
        u32_out(&mut out, u32::from(until.is_some()));
        if let Some(until) = until { float_out(&mut out, until); }
    }
    let firing = rt.things.iter().enumerate().filter(|(_, thing)| thing.ai_wait != 0.0 || thing.ai_burst != 0.0);
    u32_out(&mut out, firing.clone().count() as u32);
    for (index, thing) in firing {
        u32_out(&mut out, index as u32);
        float_out(&mut out, thing.ai_wait);
        float_out(&mut out, thing.ai_burst);
    }
    map_out(&mut out, &rt.ai_look, count, vec_out);
    // `sithAI_sub_4EAD60`'s record: the aim point (`ai + 0x1d4`) and the view (`ai + 0x1e4..0x1f4`).
    map_out(&mut out, &rt.ai_aim_point, count, vec_out);
    map_out(&mut out, &rt.ai_fire_view, count, |o, view| {
        vec_out(o, &view.dir);
        float_out(o, view.dist);
        u32_out(o, view.sight);
        float_out(o, view.at);
    });
    let fleeing = rt.ai_flee.iter().filter(|(actor, target)| **actor < count && **target < count);
    u32_out(&mut out, fleeing.clone().count() as u32);
    for (&actor, &target) in fleeing { u32_out(&mut out, actor as u32); u32_out(&mut out, target as u32); }
    map_out(&mut out, &rt.ai_flee_until, count, |o, v| float_out(o, *v));
    out
}

fn parse(data: &[u8], thing_count: usize) -> Option<Saved> {
    let mut r = Reader { data, pos: 0 };
    let version = r.take(4)?;
    let known = version == b"AI01" || version == b"AI02" || version == b"AI03" || version == b"AI04"
        || version == b"AI05" || version == b"AI06" || version == b"AI07";
    if !known { return None; }
    let classes = map_in(&mut r, thing_count, 36, class_in)?;
    let flags = map_in(&mut r, thing_count, 4, |r| r.u32())?;
    let inst = map_in(&mut r, thing_count, 4, |r| {
        let mut values = Vec::new();
        for _ in 0..r.count(4)? { values.push(r.float()?); }
        Some(values)
    })?;
    let mut words = BTreeMap::new();
    for _ in 0..r.count(12)? {
        let actor = r.u32()? as usize;
        let slot = r.u32()? as usize;
        let value = r.float()?;
        if actor >= thing_count || words.insert((actor, slot), value).is_some() { return None; }
    }
    let next = map_in(&mut r, thing_count, 4, |r| r.float())?;
    let movement = map_in(&mut r, thing_count, 12, vec_in)?;
    let look = map_in(&mut r, thing_count, 8, vec_in)?;
    let speed = map_in(&mut r, thing_count, 4, |r| r.float())?;
    let last_seen = map_in(&mut r, thing_count, 12, vec_in)?;
    let last_seen_at = map_in(&mut r, thing_count, 4, |r| r.float())?;
    let watched_seen = map_in(&mut r, thing_count, 12, vec_in)?;
    let watched_seen_at = map_in(&mut r, thing_count, 4, |r| r.float())?;
    let lock = map_in(&mut r, thing_count, 4, |r| r.float())?;
    let home = map_in(&mut r, thing_count, 12, vec_in)?;
    let home_look = map_in(&mut r, thing_count, 12, vec_in)?;
    let move_thing = map_in(&mut r, thing_count, 4, |r| {
        let target = r.u32()? as usize;
        (target < thing_count).then_some(target)
    })?;
    let fire_target = map_in(&mut r, thing_count, 4, |r| {
        let target = r.u32()? as usize;
        (target < thing_count).then_some(target)
    })?;
    let withdraw = if version != b"AI01" {
        map_in(&mut r, thing_count, 8, |r| {
            let target = r.u32()? as usize;
            if target >= thing_count { return None; }
            let until = match r.u32()? {
                0 => None,
                1 => Some(r.float()?),
                _ => return None,
            };
            Some((target, until))
        })?
    } else {
        BTreeMap::new()
    };
    let firing = if version == b"AI03" || version == b"AI04" || version == b"AI05" || version == b"AI06" || version == b"AI07" {
        Some(map_in(&mut r, thing_count, 8, vec_in)?)
    } else {
        None
    };
    let scripted = if version == b"AI04" || version == b"AI05" || version == b"AI06" || version == b"AI07" {
        let look = map_in(&mut r, thing_count, 12, vec_in)?;
        // AI04 to AI06 carried the port's detect latch behind it, a set the engine has none of
        // (`sithAI_sub_4EAD60`'s record is the latch), and AI04 and AI05 a second one, the retired
        // `AIClearMode` shortcut's.
        if version != b"AI07" {
            set_in(&mut r, thing_count)?;
            if version != b"AI06" { set_in(&mut r, thing_count)?; }
        }
        Some(look)
    } else {
        None
    };
    let fire_target_view = if version == b"AI07" {
        let aim_point = map_in(&mut r, thing_count, 12, vec_in)?;
        let views = map_in(&mut r, thing_count, 24, |r| {
            let dir = vec_in::<3>(r)?;
            let dist = r.float()?;
            let sight = r.u32()?;
            let at = r.float()?;
            Some(crate::runtime::AiView { dir, dist, sight, at })
        })?;
        Some((aim_point, views))
    } else {
        None
    };
    let flee = if version == b"AI05" || version == b"AI06" || version == b"AI07" {
        let targets = map_in(&mut r, thing_count, 4, |r| {
            let target = r.u32()? as usize;
            (target < thing_count).then_some(target)
        })?;
        Some((targets, map_in(&mut r, thing_count, 4, |r| r.float())?))
    } else {
        None
    };
    if r.pos != data.len() { return None; }
    Some(Saved { classes, flags, inst, words, next, movement, look, speed, last_seen, last_seen_at, watched_seen, watched_seen_at, lock, home, home_look, move_thing, fire_target, withdraw, firing, scripted, fire_target_view, flee })
}

pub(crate) fn validate(data: &[u8], thing_count: usize) -> bool { parse(data, thing_count).is_some() }

pub(crate) fn restore(rt: &mut Runtime, data: &[u8]) {
    let Some(saved) = parse(data, rt.things.len()) else { return; };
    rt.ai = saved.classes;
    rt.ai_flags = saved.flags;
    rt.ai_inst = saved.inst;
    rt.ai_inst_word = saved.words;
    rt.ai_next_due = saved.next;
    rt.ai_move = saved.movement;
    rt.ai_look_dir = saved.look;
    rt.ai_move_speed = saved.speed;
    rt.ai_last_seen = saved.last_seen;
    rt.ai_last_seen_at = saved.last_seen_at;
    rt.ai_watched_seen = saved.watched_seen;
    rt.ai_watched_seen_at = saved.watched_seen_at;
    rt.ai_move_lock = saved.lock;
    rt.ai_home = saved.home;
    rt.ai_home_look = saved.home_look;
    rt.ai_move_thing = saved.move_thing;
    rt.ai_fire_target = saved.fire_target;
    rt.ai_withdraw = saved.withdraw;
    if let Some(firing) = saved.firing {
        for (index, thing) in rt.things.iter_mut().enumerate() {
            [thing.ai_wait, thing.ai_burst] = firing.get(&index).copied().unwrap_or([0.0; 2]);
        }
    }
    if let Some(look) = saved.scripted {
        rt.ai_look = look;
    }
    if let Some((aim_point, views)) = saved.fire_target_view {
        rt.ai_aim_point = aim_point;
        rt.ai_fire_view = views;
    }
    if let Some((flee, until)) = saved.flee {
        rt.ai_flee = flee;
        rt.ai_flee_until = until;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime::ThingState;

    #[test]
    fn restores_changed_actor_and_replaced_class() {
        let mut rt = Runtime::new(&crate::jkl::Level::default());
        rt.things.resize_with(2, ThingState::default);
        let class = crate::ai::parse("sightdist=5, fov=180\nLookForTarget 500, 40000\n");
        rt.ai.insert(0, class.clone());
        rt.ai_flags.insert(0, 0x809);
        rt.ai_inst.insert(0, vec![3.5, 7.0]);
        rt.ai_inst_word.insert((0, 1), -1.0);
        rt.ai_next_due.insert(0, 3.5);
        rt.ai_move.insert(0, [1.0, 2.0, 3.0]);
        rt.ai_look_dir.insert(0, [0.5, 0.25]);
        rt.ai_move_speed.insert(0, 2.5);
        rt.ai_last_seen.insert(0, [8.0, 9.0, 10.0]);
        rt.ai_last_seen_at.insert(0, 4.5);
        rt.ai_watched_seen.insert(0, [11.0, 12.0, 13.0]);
        rt.ai_watched_seen_at.insert(0, 5.5);
        rt.ai_move_lock.insert(0, 9.0);
        rt.ai_home.insert(0, [4.0, 5.0, 6.0]);
        rt.ai_home_look.insert(0, [0.0, 1.0, 0.0]);
        rt.ai_move_thing.insert(0, 1);
        rt.ai_fire_target.insert(0, 1);
        rt.ai_withdraw.insert(0, (1, Some(12.5)));
        rt.ai_withdraw.insert(1, (0, None));
        rt.things[0].ai_wait = 1.25;
        rt.things[0].ai_burst = 2.0;
        rt.ai_look.insert(0, [7.0, 8.0, 9.0]);
        rt.ai_aim_point.insert(0, [2.0, 3.0, 4.0]);
        rt.ai_fire_view.insert(0, crate::runtime::AiView { dir: [0.0, 1.0, 0.0], dist: 6.5, sight: 3, at: 7.5 });
        rt.ai_flee.insert(0, 1);
        rt.ai_flee_until.insert(0, 13.5);
        let bytes = capture(&rt);
        rt.ai.clear();
        rt.ai_flags.insert(0, 0);
        rt.ai_inst.clear();
        rt.ai_inst_word.clear();
        rt.ai_next_due.clear();
        rt.ai_move.clear();
        rt.ai_look_dir.clear();
        rt.ai_move_speed.clear();
        rt.ai_last_seen.clear();
        rt.ai_last_seen_at.clear();
        rt.ai_watched_seen.clear();
        rt.ai_watched_seen_at.clear();
        rt.ai_move_lock.clear();
        rt.ai_home.clear();
        rt.ai_home_look.clear();
        rt.ai_move_thing.clear();
        rt.ai_fire_target.clear();
        rt.ai_withdraw.clear();
        rt.things[0].ai_wait = 0.0;
        rt.things[0].ai_burst = 0.0;
        rt.things[1].ai_wait = 9.0;
        rt.ai_look.clear();
        rt.ai_aim_point.clear();
        rt.ai_fire_view.clear();
        rt.ai_flee.insert(1, 0);
        rt.ai_flee_until.insert(1, 99.0);
        rt.ai_flags.insert(1, 99);
        assert!(validate(&bytes, 2));
        restore(&mut rt, &bytes);
        assert_eq!(rt.ai.get(&0), Some(&class));
        assert_eq!(rt.ai_flags.get(&0), Some(&0x809));
        assert!(!rt.ai_flags.contains_key(&1));
        assert_eq!(rt.ai_inst.get(&0), Some(&vec![3.5, 7.0]));
        assert_eq!(rt.ai_inst_word.get(&(0, 1)), Some(&-1.0));
        assert_eq!(rt.ai_next_due.get(&0), Some(&3.5));
        assert_eq!(rt.ai_move.get(&0), Some(&[1.0, 2.0, 3.0]));
        assert_eq!(rt.ai_look_dir.get(&0), Some(&[0.5, 0.25]));
        assert_eq!(rt.ai_move_speed.get(&0), Some(&2.5));
        assert_eq!(rt.ai_last_seen.get(&0), Some(&[8.0, 9.0, 10.0]));
        assert_eq!(rt.ai_last_seen_at.get(&0), Some(&4.5));
        assert_eq!(rt.ai_watched_seen.get(&0), Some(&[11.0, 12.0, 13.0]));
        assert_eq!(rt.ai_watched_seen_at.get(&0), Some(&5.5));
        assert_eq!(rt.ai_move_lock.get(&0), Some(&9.0));
        assert_eq!(rt.ai_home.get(&0), Some(&[4.0, 5.0, 6.0]));
        assert_eq!(rt.ai_home_look.get(&0), Some(&[0.0, 1.0, 0.0]));
        assert_eq!(rt.ai_move_thing.get(&0), Some(&1));
        assert_eq!(rt.ai_fire_target.get(&0), Some(&1));
        assert_eq!(rt.ai_withdraw.get(&0), Some(&(1, Some(12.5))));
        assert_eq!(rt.ai_withdraw.get(&1), Some(&(0, None)));
        assert_eq!((rt.things[0].ai_wait, rt.things[0].ai_burst), (1.25, 2.0));
        assert_eq!(rt.things[1].ai_wait, 0.0);
        assert_eq!(rt.ai_look.get(&0), Some(&[7.0, 8.0, 9.0]));
        assert_eq!(rt.ai_aim_point.get(&0), Some(&[2.0, 3.0, 4.0]));
        assert_eq!(
            rt.ai_fire_view.get(&0).map(|view| (view.dir, view.dist, view.sight, view.at)),
            Some(([0.0, 1.0, 0.0], 6.5, 3, 7.5))
        );
        assert_eq!(rt.ai_flee.get(&0), Some(&1));
        assert_eq!(rt.ai_flee_until.get(&0), Some(&13.5));
        assert!(!rt.ai_flee.contains_key(&1));
        assert!(!rt.ai_flee_until.contains_key(&1));
    }

    #[test]
    fn previous_version_clears_withdrawal_state() {
        let mut rt = Runtime::new(&crate::jkl::Level::default());
        rt.things.resize_with(2, ThingState::default);
        let mut bytes = capture(&rt);
        bytes.truncate(bytes.len() - 28);
        bytes[..4].copy_from_slice(b"AI01");
        rt.ai_withdraw.insert(0, (1, None));
        assert!(validate(&bytes, 2));
        restore(&mut rt, &bytes);
        assert!(rt.ai_withdraw.is_empty());
    }

    #[test]
    fn previous_withdrawal_version_keeps_existing_firing_state() {
        let mut rt = Runtime::new(&crate::jkl::Level::default());
        rt.things.resize_with(2, ThingState::default);
        rt.ai_withdraw.insert(0, (1, None));
        let mut bytes = capture(&rt);
        bytes.truncate(bytes.len() - 24);
        bytes[..4].copy_from_slice(b"AI02");
        rt.ai_withdraw.clear();
        rt.things[0].ai_wait = 1.5;
        assert!(validate(&bytes, 2));
        restore(&mut rt, &bytes);
        assert_eq!(rt.ai_withdraw.get(&0), Some(&(1, None)));
        assert_eq!(rt.things[0].ai_wait, 1.5);
    }

    #[test]
    fn previous_firing_version_keeps_existing_scripted_state() {
        let mut rt = Runtime::new(&crate::jkl::Level::default());
        rt.things.push(ThingState::default());
        rt.things[0].ai_wait = 1.25;
        let mut bytes = capture(&rt);
        bytes.truncate(bytes.len() - 20);
        bytes[..4].copy_from_slice(b"AI03");
        rt.things[0].ai_wait = 0.0;
        rt.ai_look.insert(0, [1.0, 2.0, 3.0]);
        assert!(validate(&bytes, 1));
        restore(&mut rt, &bytes);
        assert_eq!(rt.things[0].ai_wait, 1.25);
        assert_eq!(rt.ai_look.get(&0), Some(&[1.0, 2.0, 3.0]));
    }

    #[test]
    fn previous_scripted_version_keeps_existing_flee_state() {
        let mut rt = Runtime::new(&crate::jkl::Level::default());
        rt.things.resize_with(2, ThingState::default);
        let mut bytes = capture(&rt);
        bytes.truncate(bytes.len() - 16);
        // AI04 still carried the detect latch behind the scripted look, and a second set after it.
        bytes.extend_from_slice(&[0; 8]);
        bytes[..4].copy_from_slice(b"AI04");
        rt.ai_flee.insert(0, 1);
        rt.ai_flee_until.insert(0, 4.0);
        assert!(validate(&bytes, 2));
        restore(&mut rt, &bytes);
        assert_eq!(rt.ai_flee.get(&0), Some(&1));
        assert_eq!(rt.ai_flee_until.get(&0), Some(&4.0));
    }

    #[test]
    fn rejects_truncated_and_invalid_data_without_mutating_runtime() {
        let mut rt = Runtime::new(&crate::jkl::Level::default());
        rt.things.push(ThingState::default());
        rt.ai_flags.insert(0, 42);
        let bytes = capture(&rt);
        for end in 0..bytes.len() {
            assert!(!validate(&bytes[..end], 1), "valid at {end} of {}", bytes.len());
            restore(&mut rt, &bytes[..end]);
            assert_eq!(rt.ai_flags.get(&0), Some(&42));
        }
        assert!(!validate(&bytes, 0));
        let mut trailing = bytes;
        trailing.push(0);
        assert!(!validate(&trailing, 1));
    }
}
