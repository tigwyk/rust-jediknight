//! The camera's dynamic lights (`sithRender_BuildDynamicLights`, `0x4c79a0`): the table the frame's
//! world vertices are lit by, and the falloff the level shader applies per pixel.

use bevy::math::Vec4;
use bevy::render::render_resource::ShaderType;

/// `rdCamera_SetAttenuation` (`0x443c40`) as `sithCamera_Open` and `sithCamera_NewEntry` (`0x4c52b0`)
/// call it with 0.2 and 0.8: `rdCamera_AddLight` (`0x443c80`) keeps `intensity / 0.2` as the reach
/// that admits a sector (`light + 0x28`) and `intensity / 0.8` as the one that reaches a vertex
/// (`+0x2c`). A `SetThingLight(0.5)` lamp reaches 0.625 units.
pub(crate) const ATTEN_NEAR: f32 = 0.2;
pub(crate) const ATTEN_FAR: f32 = 0.8;

/// `rdCamera_AddLight`'s two reaches for one light: the sector radius and the vertex falloff's end.
pub(crate) fn reaches(intensity: f32) -> (f32, f32) {
    (intensity / ATTEN_NEAR, intensity / ATTEN_FAR)
}

/// `sithRender_BuildDynamicLights`'s term for one light at `distance`: nothing at or past the far
/// reach, `intensity - 0.8 * distance` inside it (`004c79a0:80-83`).
pub(crate) fn term(intensity: f32, distance: f32) -> f32 {
    if distance < reaches(intensity).1 {
        intensity - distance * ATTEN_FAR
    } else {
        0.0
    }
}

/// The frame's lights for the level shader, thirty-two at most (`DAT_00831978`'s cap,
/// `sithRender_BuildVisibleSectorList`, `004c6650:68-92`), each its position and intensity in the
/// order the runtime lists them. Scalars
/// and `Vec4`s, as `LevelParams`: encase wants a uniform's arrays on a 16-byte stride.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct LightList {
    pub lights: [Vec4; 32],
    pub count: f32,
    pub pad0: f32,
    pub pad1: f32,
    pub pad2: f32,
}

impl LightList {
    pub fn new(lights: impl IntoIterator<Item = ([f32; 3], f32)>) -> Self {
        let mut out = Self::default();
        for (slot, (position, intensity)) in lights.into_iter().take(32).enumerate() {
            out.lights[slot] = Vec4::new(position[0], position[1], position[2], intensity);
            out.count = (slot + 1) as f32;
        }
        out
    }

    pub fn iter(&self) -> impl Iterator<Item = ([f32; 3], f32)> + '_ {
        self.lights[..self.count as usize]
            .iter()
            .map(|light| ([light.x, light.y, light.z], light.w))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The engine's numbers: `rdCamera_SetAttenuation(camera, 0.2, 0.8)` and `rdCamera_AddLight`'s
    /// `intensity / 0.2` and `intensity / 0.8`, `BuildDynamicLights`'s `intensity - distance * 0.8`.
    #[test]
    fn a_light_reaches_a_tenth_of_its_intensity_in_units_and_fades_to_nothing_there() {
        assert_eq!(reaches(0.5), (2.5, 0.625));
        assert!((term(0.5, 0.25) - 0.3).abs() < 1e-6);
        assert_eq!(term(0.5, 0.625), 0.0);
        assert_eq!(term(0.5, 3.0), 0.0);
        assert_eq!(term(0.0, 0.0), 0.0);
        // `walkplayer`'s `light=0.2`: a 1-unit radius, a 0.25-unit falloff, 0.2 at the body.
        assert_eq!(reaches(0.2), (1.0, 0.25));
        assert!((term(0.2, 0.0) - 0.2).abs() < 1e-6);
    }

    #[test]
    fn the_table_holds_thirty_two_lights_and_counts_what_it_holds() {
        let full = LightList::new((0..40).map(|i| ([i as f32, 0.0, 0.0], 1.0)));
        assert_eq!(full.count, 32.0);
        assert_eq!(full.iter().last(), Some(([31.0, 0.0, 0.0], 1.0)));
        assert_eq!(LightList::new([]).count, 0.0);
    }
}
