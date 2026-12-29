//! `sithRenderSky` (`0x4f2d30`-`0x4f2f60`): the two texture mappings the engine draws a sky-flagged
//! face with, and the per-frame half of them that `level.wesl` reads.
//!
//! `sithRender_RenderSectors` (`0x4c6c40:245-253`) hands every visible face with `surfflags & 0x600`
//! to one of the two, and neither reads the face's own texture vertices:
//!
//! * **The horizon sky** (`0x200`, `sithRenderSky_HorizonFaceToPlane` `0x4f2e30`) is a screen
//!   texture. Each vertex's depth becomes the far plane (`0x4c6e30:8`, 64) and its texel is the vertex's
//!   pixel offset from the canvas centre, turned by the camera's roll, times `Horizon Distance` over
//!   the projection distance in pixels, plus `-yaw` and `-pitch` in texels per degree (`Horizon
//!   Pixels per Rev / 360`, `0x523160`), plus the world's horizon offset and the face's own.
//! * **The ceiling sky** (`0x400`, `sithRenderSky_CeilingFaceToPlane` `0x4f2f60`) is projected: each
//!   vertex's line of sight is followed to the plane `z = Ceiling Sky Z` (`sithIntersect_CheckSphereHit`
//!   `0x508be0` against the normal `0x54c6e8` and the point `0x8553d0`), 1000 units when the plane
//!   is not ahead, and the texel is that point's world `x` and `y` times 16 (`0x52316c`), plus the
//!   world's ceiling offset and the face's own.
//!
//! The port keeps the faces where the level put them and writes both mappings in the fragment
//! shader: a screen mapping and a projection along the line of sight are per-pixel rules, so the
//! mesh carries only the flag ([`KIND`]) and the offsets. [`horizon_texel`] and [`ceiling_texel`]
//! are the shader's arithmetic in Rust, held to the engine's numbers.

use bevy::prelude::{Handle, Resource};
use bevy::render::render_resource::ShaderType;

use crate::level_mat::LevelMaterial;

/// The current camera's angles in degrees, (pitch, yaw, roll), as `sithCamera_Update` leaves them at
/// `+0x70`..`+0x78` (`rdMatrix_ExtractAngles34`, `0x4c5c93`) for the frame's sky mapping. `None`
/// until a camera is placed.
#[derive(Resource, Default, Clone, Copy)]
pub(crate) struct SkyAngles(pub Option<[f32; 3]>);

/// The level materials a sky face draws with. Materials are shared per texture, so this is a handful
/// per level, and `sky_follows_view` writes the frame's [`SkyParams`] into each.
#[derive(Resource, Default)]
pub(crate) struct SkyMaterials(pub Vec<Handle<LevelMaterial>>);

impl SkyMaterials {
    /// A material a sky face draws with, once.
    pub(crate) fn note(&mut self, material: &Handle<LevelMaterial>) {
        if !self.0.iter().any(|held| held == material) {
            self.0.push(material.clone());
        }
    }
}

/// The sky kind a sky face's vertices carry in `Mesh::ATTRIBUTE_UV_1`, as the shader reads it: 0 is
/// an ordinary face, 1 the horizon sky and 2 the ceiling sky. The engine's test takes the horizon
/// arm whenever `0x200` is set, whatever `0x400` says (`004c6c40:245-253`).
pub(crate) const HORIZON: f32 = 1.0;
pub(crate) const CEILING: f32 = 2.0;

/// `sithRenderSky_Open`'s `0x523160`: the texels of one degree of turn.
fn texels_per_degree(pixels_per_rev: f32) -> f32 {
    pixels_per_rev / 360.0
}

/// `rdCamera_BuildFOV` (`0x443750`): the projection distance in pixels, `(clip right - clip left) / 2
/// over tan(fov / 2)`, cut to a whole pixel by the `(int)` at `:55` (`param_1[0xf]`).
pub(crate) fn projection_distance(width: f32, fov_degrees: f32) -> f32 {
    ((width * 0.5) / (fov_degrees * 0.5).to_radians().tan()).trunc()
}

/// The per-frame half of both mappings, as the level shader reads it. Scalars, as `LevelParams`:
/// encase wants a uniform's arrays on a 16-byte stride, and a `[f32; 2]` field has stride 4.
#[derive(Clone, Copy, Debug, Default, PartialEq, ShaderType)]
pub struct SkyParams {
    /// `sithRenderSky_Update` (`0x4f2dd0`): `0x8553b8 = -yaw * texels_per_degree` and
    /// `0x8553c4 = -pitch * texels_per_degree`, the angles in degrees as
    /// `rdMatrix_ExtractAngles34` reads them off the current camera.
    pub horizon_u: f32,
    pub horizon_v: f32,
    /// `stdMath_SinCos(roll)` of the same: `0x8553f4` and `0x8553c8`.
    pub sin_roll: f32,
    pub cos_roll: f32,
    /// `0x8553c0`: `Horizon Distance` over the projection distance, the texels a screen pixel spans.
    pub texels_per_pixel: f32,
    /// The canvas's clip centre (`rdCanvas_NewEntry`'s `+8`, `+0xc`), in pixels.
    pub centre_x: f32,
    pub centre_y: f32,
    /// `Ceiling Sky Z` (`world + 0xdc`): the plane the ceiling faces are projected onto.
    pub ceiling_z: f32,
}

impl SkyParams {
    /// `sithRenderSky_Open` and `sithRenderSky_Update` for one frame: `angles` is the current
    /// camera's (pitch, yaw, roll) in degrees, `viewport` the canvas in pixels.
    pub fn frame(angles: [f32; 3], pixels_per_rev: f32, horizon_distance: f32, ceiling_z: f32, viewport: (f32, f32)) -> Self {
        let [pitch, yaw, roll] = angles;
        let texels = texels_per_degree(pixels_per_rev);
        let (sin_roll, cos_roll) = roll.to_radians().sin_cos();
        SkyParams {
            horizon_u: -yaw * texels,
            horizon_v: -pitch * texels,
            sin_roll,
            cos_roll,
            texels_per_pixel: horizon_distance / projection_distance(viewport.0, crate::ENGINE_H_FOV_DEG),
            centre_x: viewport.0 * 0.5,
            centre_y: viewport.1 * 0.5,
            ceiling_z,
        }
    }
}

/// `sithRenderSky_HorizonFaceToPlane` (`0x4f2e30:34-52`): the texel a screen pixel of the horizon
/// sky shows, before the world's and the face's own offsets (`:45-48`), which the mesh carries.
pub(crate) fn horizon_texel(screen: [f32; 2], sky: &SkyParams) -> [f32; 2] {
    let x = (screen[0] - sky.centre_x) * sky.texels_per_pixel;
    let y = (screen[1] - sky.centre_y) * sky.texels_per_pixel;
    [
        x * sky.cos_roll - y * sky.sin_roll + sky.horizon_u,
        x * sky.sin_roll + y * sky.cos_roll + sky.horizon_v,
    ]
}

/// `sithIntersect_CheckSphereHit` (`0x508be0`) with `sithRenderSky_CeilingFaceToPlane`'s arguments
/// (`:50-57`): the distance along `dir` from `eye` to the plane `z = ceiling_z`, or 1000 when the
/// plane is not ahead of the eye within that reach.
pub(crate) fn plane_distance(eye: [f32; 3], dir: [f32; 3], ceiling_z: f32) -> f32 {
    const EPSILON: f32 = 1e-5;
    const REACH: f32 = 1000.0;
    // `d = (eye - point) . normal`, the normal `(0, 0, -1)` at `0x54c6e8`: the plane's height over the eye.
    let d = ceiling_z - eye[2];
    if d < 0.0 || d.abs() <= EPSILON || REACH < d {
        return REACH;
    }
    // `cos = -(dir . normal)` = `dir.z`: the ray must point up.
    let cos = dir[2];
    if cos <= EPSILON || cos * REACH < d {
        return REACH;
    }
    d / cos
}

/// `sithRenderSky_CeilingFaceToPlane` (`0x4f2f60:35-46`): the texel a point of the ceiling sky
/// shows is the world `x` and `y` of where its line of sight meets the plane, times 16.
pub(crate) fn ceiling_texel(eye: [f32; 3], dir: [f32; 3], sky: &SkyParams) -> [f32; 2] {
    let t = plane_distance(eye, dir, sky.ceiling_z);
    [16.0 * (eye[0] + t * dir[0]), 16.0 * (eye[1] + t * dir[1])]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Level 1's header through the harness's 640x480: 90 degrees over 320 pixels, so the projection
    /// distance is 320 and a pixel of the horizon sky spans `200 / 320` texels. A quarter turn to the
    /// right moves the texture `90 * 768 / 360` texels back, and looking 10 degrees down slides it
    /// `10 * 768 / 360` down the same way.
    #[test]
    fn the_horizon_sky_is_a_screen_texture_scrolled_by_the_view_angles() {
        let sky = SkyParams::frame([0.0, 90.0, 0.0], 768.0, 200.0, 20.0, (640.0, 480.0));
        assert_eq!(sky.texels_per_pixel, 0.625);
        assert_eq!((sky.centre_x, sky.centre_y), (320.0, 240.0));
        let per_degree = 768.0 / 360.0;
        assert!((sky.horizon_u + 90.0 * per_degree).abs() < 1e-4);
        assert!((horizon_texel([320.0, 240.0], &sky)[0] + 192.0).abs() < 1e-4, "the centre pixel");
        assert!((horizon_texel([640.0, 240.0], &sky)[0] - 8.0).abs() < 1e-4, "the right edge: 320 * 0.625 - 192");
        assert_eq!(horizon_texel([320.0, 240.0], &sky)[1], 0.0);
        let down = SkyParams::frame([-10.0, 0.0, 0.0], 768.0, 200.0, 20.0, (640.0, 480.0));
        assert!((horizon_texel([320.0, 240.0], &down)[1] - 10.0 * per_degree).abs() < 1e-4);
    }

    /// A roll turns the screen texture with it (`fVar5 * cos - fVar4 * sin`, `fVar5 * sin + fVar4 *
    /// cos`): at 90 degrees a pixel below the centre reads as one to the left.
    #[test]
    fn a_rolled_camera_turns_the_horizon_texture() {
        let sky = SkyParams::frame([0.0, 0.0, 90.0], 768.0, 200.0, 20.0, (640.0, 480.0));
        let below = horizon_texel([320.0, 480.0], &sky);
        assert!((below[0] + 240.0 * 0.625).abs() < 1e-4 && below[1].abs() < 1e-4, "{below:?}");
        let right = horizon_texel([640.0, 240.0], &sky);
        assert!((right[1] - 320.0 * 0.625).abs() < 1e-4 && right[0].abs() < 1e-4, "{right:?}");
    }

    /// `18ascend` ships `Horizon Distance 0`: every pixel of its horizon sky reads the one texel the
    /// view angles name.
    #[test]
    fn a_zero_horizon_distance_holds_one_texel_across_the_screen() {
        let sky = SkyParams::frame([0.0, 45.0, 0.0], 768.0, 0.0, 30.0, (640.0, 480.0));
        assert_eq!(sky.texels_per_pixel, 0.0);
        assert_eq!(horizon_texel([0.0, 0.0], &sky), horizon_texel([640.0, 480.0], &sky));
        assert!((horizon_texel([0.0, 0.0], &sky)[0] + 96.0).abs() < 1e-4);
    }

    /// The `(int)` at `rdCamera_BuildFOV:55`: an odd canvas width projects through the whole pixel.
    #[test]
    fn the_projection_distance_is_whole_pixels() {
        assert_eq!(projection_distance(640.0, 90.0), 320.0);
        assert_eq!(projection_distance(641.0, 90.0), 320.0);
        assert_eq!(projection_distance(1280.0, 90.0), 640.0);
    }

    /// `02narshadda`'s stars: a look 36.9 degrees up the +y axis from the origin meets `Ceiling Sky
    /// Z 15` at (0, 20, 15), the texel (0, 320) — the same texel a window across the room shows for
    /// the same direction, which is the point of the projection.
    #[test]
    fn the_ceiling_sky_is_projected_onto_the_ceiling_sky_z_plane() {
        let sky = SkyParams::frame([0.0; 3], 768.0, 100.0, 15.0, (640.0, 480.0));
        let dir = [0.0, 0.8, 0.6];
        let texel = ceiling_texel([0.0; 3], dir, &sky);
        assert!((texel[0]).abs() < 1e-4 && (texel[1] - 320.0).abs() < 1e-3, "{texel:?}");
        assert!((plane_distance([3.0, -4.0, 2.0], dir, 15.0) - 13.0 / 0.6).abs() < 1e-4);
    }

    /// The plane is not ahead: the eye above it, the ray level or down, the plane more than 1000
    /// above the eye, or a ray too shallow to reach it in 1000. Each reads the texel 1000 units
    /// along the ray (`param_1 = 1000.0`, `0x4f2f60:62-63`).
    #[test]
    fn a_ceiling_sky_face_beyond_its_plane_reads_a_thousand_units_out() {
        let sky = SkyParams::frame([0.0; 3], 768.0, 100.0, 15.0, (640.0, 480.0));
        assert_eq!(plane_distance([0.0, 0.0, 16.0], [0.0, 0.0, 1.0], 15.0), 1000.0);
        assert_eq!(plane_distance([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], 15.0), 1000.0);
        assert_eq!(plane_distance([0.0, 0.0, -986.0], [0.0, 0.0, 1.0], 15.0), 1000.0);
        assert_eq!(plane_distance([0.0, 0.0, 0.0], [0.0, 0.99, 0.01], 15.0), 1000.0);
        let far = ceiling_texel([1.0, 2.0, 0.0], [0.0, 1.0, 0.0], &sky);
        assert!((far[0] - 16.0).abs() < 1e-4 && (far[1] - 16.0 * 1002.0).abs() < 1e-2, "{far:?}");
    }
}
