//! `.snd` sound classes.
//!
//! Plain ASCII: a table of `<event> <wav> <playflags> <minRadius> <maxRadius>
//! <maxVolume>`, one row per sound the engine may play for an event.
//!
//! ```text
//! # class        filename        playflags    minRadius    maxRadius    maxVolume
//! create        ShotHit02.wav             0x0     0.1     1.5    0.8
//! ```
//!
//! Templates reference these by name (`soundclass=exp_laserhit.snd`), and the first
//! column is the engine event that triggers it (`create`, and further event names
//! in larger tables). Several rows may share an event: the engine picks one at
//! random, which is why a blaster hit has both `ShotHit02.wav` and friends.
//!
//! The columns after the wav are optional. `sithSoundClass_LoadEntry` (`004e67d0:62-65`)
//! gives every row flag `0x40`, radii 0.5 and 2.5 and volume 1.0 before it reads them.

use crate::rows::fields;

pub struct Entry {
    /// Engine event that triggers this sound (`create`, …).
    pub event: String,
    pub wav: String,
    /// Raw `playflags` word.
    pub playflags: u32,
    /// Distance over which the sound fades in/out, in world units.
    pub min_radius: f32,
    pub max_radius: f32,
    pub max_volume: f32,
}

/// The mixer's final scale. `sithSoundMixer_UpdateSoundPos` writes
/// `BufferSetVolume(clamp(v, 0, 1.5) * 0.75)`, so a sound at full volume plays at 0.75.
pub const FINAL_SCALE: f32 = 0.75;
/// How much a sound behind the listener is pulled down: `(1 - -dot * 0.3) * v`.
pub const REAR_PAN: f32 = 0.3;
/// A channel whose flags carry neither `0x40` (a fixed position) nor `0x80` (bound to a thing) is
/// never placed or attenuated after it plays: `sithSoundMixer_TickPlayingSound` returns before
/// `sithSoundMixer_UpdatePlayingSoundPosition` (`0x4dc790:91-99`).
pub const POSITIONAL: u32 = 0xc0;
/// `0x40`: the channel keeps the position it was played at; without it, a channel bound to a thing
/// follows the thing each frame (`sithSoundMixer_UpdatePlayingSoundPosition` `0x4dd190:22-56`).
pub const FIXED: u32 = 0x40;
/// `0x4`: the channel neither pans nor loses volume for being behind (`sithSoundMixer_UpdateSoundPos`
/// `0x4dcc00:33-49`).
pub const NO_PAN: u32 = 0x4;

/// How far into its fade a sound at `distance` is: 0 inside `min_radius`, 1 at
/// `max_radius`, linear between. This is the engine's own ramp
/// (`atan = 1 / (max - min)`, then `clamp((d - min) * atan, 0, 1)`).
pub fn fade(distance: f32, min_radius: f32, max_radius: f32) -> f32 {
    let span = max_radius - min_radius;
    // `minRadius == maxRadius` makes the engine's own ramp multiplier 0, so such a sound
    // never fades at all — it is audible at every distance (88 of the install's 1976 entries
    // say their radii so; the short rows take the loader's defaults, which fade).
    if span <= 0.0 {
        return 0.0;
    }
    ((distance - min_radius) / span).clamp(0.0, 1.0)
}

/// `sithSoundMixer_UpdatePlayingSoundPosition` (`0x4dd190:47-88`): the distance and the unit
/// direction a channel reads each frame from `delta`, its source less the listener. Inside the box
/// of half-size `max_radius` they are the length of `delta` and its direction; outside it the
/// distance is `max_radius + 1.0`, which the ramp takes to silence, and the direction is left
/// where it was. A `delta` with no length gives no direction either: the zero vector.
pub fn measure(delta: [f32; 3], max_radius: f32) -> (f32, [f32; 3]) {
    if delta.iter().any(|v| v.abs() > max_radius) {
        return (max_radius + 1.0, [0.0; 3]);
    }
    let d = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
    (d, (d > 1e-4).then(|| [delta[0] / d, delta[1] / d, delta[2] / d]).unwrap_or([0.0; 3]))
}

/// A sound's linear volume at `distance`, `forward` being the dot of the listener's look and the
/// direction to the sound: negative means behind. `sithSoundMixer_UpdateSoundPos` (`0x4dcc00:33-59`,
/// the mixer's 2D path): a sound behind loses `dot * 0.3` of its volume unless `flags` carry `0x4`,
/// the ramp takes its share, and what is left is clamped to 1.5 and scaled by 0.75.
pub fn volume(base: f32, distance: f32, min_radius: f32, max_radius: f32, forward: f32, flags: u32) -> f32 {
    let mut v = base;
    if flags & NO_PAN == 0 && forward < 0.0 {
        v *= 1.0 - -forward * REAR_PAN;
    }
    v *= 1.0 - fade(distance, min_radius, max_radius);
    v.clamp(0.0, 1.5) * FINAL_SCALE
}

impl Entry {
    /// This entry's volume at a distance, using its own shipped radii, `maxVolume` and flags.
    pub fn volume_at(&self, distance: f32, forward: f32) -> f32 {
        volume(self.max_volume, distance, self.min_radius, self.max_radius, forward, self.playflags)
    }
}

pub fn parse(text: &str) -> Vec<Entry> {
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        if line.is_empty() || line.eq_ignore_ascii_case("end") {
            continue;
        }
        let f = fields(line);
        if f.len() < 2 || !f[1].to_ascii_lowercase().ends_with(".wav") {
            continue;
        }
        // `sithSoundClass_LoadEntry` (`004e67d0:62-65`) gives every row flag `0x40`, radii 0.5 and
        // 2.5 and volume 1.0 before it reads the optional columns (`:66-78`: the flags from the
        // third token, then a radius and the volume each). A column that is missing or unreadable
        // keeps its default. 387 of the install's 1976 rows stop at two or three tokens.
        let num = |i: usize, d: f32| f.get(i).and_then(|v| v.parse().ok()).unwrap_or(d);
        out.push(Entry {
            event: f[0].to_ascii_lowercase(),
            wav: f[1].to_string(),
            playflags: u32::from_str_radix(f.get(2).unwrap_or(&"40").trim_start_matches("0x"), 16)
                .unwrap_or(0x40),
            min_radius: num(3, 0.5),
            max_radius: num(4, 2.5),
            max_volume: num(5, 1.0),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{NO_PAN, fade, measure, parse, volume, FINAL_SCALE};

    #[test]
    fn the_fade_ramp_is_the_engines() {
        // Inside minRadius nothing is lost; at maxRadius everything is.
        assert_eq!(fade(0.0, 0.1, 1.5), 0.0);
        assert_eq!(fade(1.5, 0.1, 1.5), 1.0);
        // Halfway through the span is halfway through the ramp.
        assert!((fade(0.8, 0.1, 1.5) - 0.5).abs() < 1e-6);
        // Past maxRadius it stays fully faded.
        assert_eq!(fade(99.0, 0.1, 1.5), 1.0);
        // A zero-width radius means no fade at all, which is what the engine's
        // `1 / (max - min)` guard produces.
        assert_eq!(fade(0.0, 1.0, 1.0), 0.0);
        assert_eq!(fade(2.0, 1.0, 1.0), 0.0);
        assert_eq!(fade(999.0, 1.0, 1.0), 0.0);
    }

    #[test]
    fn volume_falls_off_and_a_sound_behind_is_quieter() {
        // `ShotHit02.wav` ships as min 0.1 / max 1.5 / maxVolume 0.8.
        let near = volume(0.8, 0.1, 0.1, 1.5, 1.0, 0);
        let far = volume(0.8, 0.8, 0.1, 1.5, 1.0, 0);
        let gone = volume(0.8, 1.5, 0.1, 1.5, 1.0, 0);
        assert!((near - 0.8 * FINAL_SCALE).abs() < 1e-6, "{near}");
        assert!(far < near && far > gone, "{far} should sit between");
        assert_eq!(gone, 0.0);
        // Behind the listener: `1 - 1 * 0.3` of the same distance.
        let behind = volume(0.8, 0.1, 0.1, 1.5, -1.0, 0);
        assert!((behind - near * 0.7).abs() < 1e-6, "{behind}");
        // `0x4`: a sound behind loses nothing (`sithSoundMixer_UpdateSoundPos` `0x4dcc00:33-49`).
        assert!((volume(0.8, 0.1, 0.1, 1.5, -1.0, NO_PAN) - near).abs() < 1e-6);
        // The clamp is 1.5: a volume above one keeps the extra.
        assert!((volume(1.2, 0.1, 0.1, 1.5, 1.0, 0) - 1.2 * FINAL_SCALE).abs() < 1e-6);
    }

    /// `sithSoundMixer_UpdatePlayingSoundPosition` (`0x4dd190:47-88`): inside the box of half-size
    /// maxRadius the distance is the length of the offset and the direction its unit vector; on
    /// leaving the box the channel reads `maxRadius + 1.0` and keeps no direction.
    #[test]
    fn the_distance_is_measured_inside_a_box() {
        let (d, dir) = measure([3.0, 4.0, 0.0], 10.0);
        assert_eq!(d, 5.0);
        assert!((dir[0] - 0.6).abs() < 1e-6 && (dir[1] - 0.8).abs() < 1e-6, "{dir:?}");
        assert_eq!(measure([10.0, 0.0, 0.0], 10.0).0, 10.0, "the wall of the box is inside it");
        assert_eq!(measure([0.0, 0.0, -10.5], 10.0), (11.0, [0.0; 3]), "one axis past the box");
        assert_eq!(measure([0.0, 0.0, 0.0], 10.0), (0.0, [0.0; 3]), "no offset, no direction");
    }

    #[test]
    fn reads_a_shipped_sound_class() {
        let rows = parse(
            "# Foley description for bryar pistol\n#\n\
             # class\t\tfilename\t\tplayflags\tminRadius\tmaxRadius\tmaxVolume\n\
             create\t\tShotHit02.wav             0x0     0.1     1.5\t0.8\n",
        );
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].event, "create");
        assert_eq!(rows[0].wav, "ShotHit02.wav");
        assert_eq!(rows[0].playflags, 0);
        assert_eq!((rows[0].min_radius, rows[0].max_radius), (0.1, 1.5));
        assert!((rows[0].max_volume - 0.8).abs() < 1e-6);
    }

    #[test]
    fn a_short_row_takes_the_engines_defaults() {
        // `sithSoundClass_LoadEntry` (`004e67d0:62-65`): flag `0x40`, radii 0.5 and 2.5 and volume
        // 1.0 stand until a column replaces them. Two and three tokens are 387 shipped rows; an
        // unreadable flag is not replaced.
        let rows = parse(
            "startmove\t09PipesDetatch.wav\n\
             moving\t\t00ConveyorAmb02.wav\t0x0001\n\
             stopmove\t\tFunicularStop01.wav\tbogus\t\t1.0\n",
        );
        assert_eq!(rows.len(), 3);
        assert_eq!(
            (rows[0].playflags, rows[0].min_radius, rows[0].max_radius, rows[0].max_volume),
            (0x40, 0.5, 2.5, 1.0)
        );
        assert_eq!(
            (rows[1].playflags, rows[1].min_radius, rows[1].max_radius, rows[1].max_volume),
            (0x1, 0.5, 2.5, 1.0)
        );
        assert_eq!((rows[2].playflags, rows[2].min_radius, rows[2].max_radius), (0x40, 1.0, 2.5));
        // At the default radii a sound is whole inside 0.5, half gone at 1.5 and gone at 2.5.
        assert_eq!(volume(1.0, 0.5, 0.5, 2.5, 1.0, 0), FINAL_SCALE);
        assert!((volume(1.0, 1.5, 0.5, 2.5, 1.0, 0) - 0.5 * FINAL_SCALE).abs() < 1e-6);
        assert_eq!(volume(1.0, 2.5, 0.5, 2.5, 1.0, 0), 0.0);
    }
}