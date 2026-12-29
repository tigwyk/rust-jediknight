//! A level-surface material with the `.cmp` light ramp in the shader.
//!
//! `StandardMaterial` cannot express what the retail renderer does here: it walks a *light level*
//! down with distance through the colormap's brightness tables (§6), and force seeing swaps in an
//! infrared pass. Both are per-fragment terms, so they need a fragment shader.
//!
//! The shader is registered from a string (`load_internal_asset!`), so a drop-in install needs no
//! asset folder next to the executable.
//!
//! `ponytail:` the light level is still the baked vertex colour the mesh carries; the shader adds
//! the **distance** term (a fade toward the colormap's darkest table) and the infrared pass. The
//! engine's own distance-to-level curve is not recovered — this reproduces its shape, with the fade
//! stops calibrated against the retail screenshots rather than read out of the binary.
//!
//! A face flagged translucent (`0x2`) draws at one alpha, in the blended pass. `StandardMaterial`
//! cannot do that here: a vertex colour replaces its base colour, alpha included, and the alpha
//! channel of a level mesh carries the surface's cel.

use bevy::asset::uuid::Uuid;
use bevy::prelude::*;
use bevy::render::render_resource::{AsBindGroup, ShaderType};
use bevy::shader::ShaderRef;

/// The shader's per-draw parameters. `ShaderType` is what `AsBindGroup` needs for a uniform struct.
// Scalars, not `[f32; 4]`: encase requires a uniform array's stride to be a multiple of 16, and a
// `[f32; 4]` field has stride 4, which panics the uniform writer ("array stride must be a multiple
// of 16"). Four floats say the same thing and cost nothing.
#[derive(Clone, Copy, Debug, ShaderType)]
pub struct LevelParams {
    /// The colour to fade toward, from the colormap's darkest table.
    pub far_r: f32,
    pub far_g: f32,
    pub far_b: f32,
    /// The distance the fade starts at.
    pub fade_start: f32,
    /// The distance the fade reaches full strength at.
    pub fade_end: f32,
    /// `EnableIRMode`: force seeing's infrared pass.
    pub infra: f32,
    /// How many cels this material's bitmap holds, from its `.mat` header. A surface's cel arrives in
    /// the vertex colour's alpha (see `Batch::push_polygon`), and `level.wesl` maps it into the packed
    /// column; 1 means "no animation" and the term is skipped.
    pub cels: f32,
    /// A face with the `0x2` flag: 1.0 draws it translucent, at the one alpha the engine draws such
    /// a face, `0x5a` where an opaque face is `0xff` (`rdCache_SendFaceListToHardware`,
    /// `0043b1c0:134-141`). `level.wesl` writes the number.
    pub translucent: f32,
    /// The texture's size in texels: a sky face's texel (`sithRenderSky`, `sky.rs`) is divided by it
    /// on the way to a sample.
    pub tex_w: f32,
    pub tex_h: f32,
}

/// The level's own parameters, short of a material's cel count. The fade colours come from the
/// level's colormap, so the shader's distance term walks the same darkest table the CPU-side ramp
/// does (§6). A fade test closes the stops, so a screenshot shows the gradient across one room.
pub fn params(fade_test: bool) -> LevelParams {
    let [r, g, b] = crate::tex::Palette::installed_far_colour();
    let (fade_start, fade_end) = if fade_test { (0.0, 40.0) } else { (30.0, 320.0) };
    LevelParams {
        far_r: r as f32 / 255.0,
        far_g: g as f32 / 255.0,
        far_b: b as f32 / 255.0,
        fade_start,
        fade_end,
        ..Default::default()
    }
}

/// The parameters of a face that blends while the level shader is off. It has to be the level's own
/// material to blend at one alpha, but the opaque faces around it are `StandardMaterial`s with
/// neither the distance fade nor the infrared pass, so it takes neither: the fade starts past any
/// distance (`level.wesl` clamps its term to 0 there), and `infrared_follows_force` leaves it alone.
pub fn unshaded() -> LevelParams {
    LevelParams { fade_start: f32::MAX, fade_end: f32::MAX, ..Default::default() }
}

impl Default for LevelParams {
    fn default() -> Self {
        Self {
            // The colormap's darkest table is `[20, 13, 5]` on level 1 (§6); `--cmp` prints it.
            far_r: 20.0 / 255.0,
            far_g: 13.0 / 255.0,
            far_b: 5.0 / 255.0,
            fade_start: 30.0,
            fade_end: 320.0,
            infra: 0.0,
            cels: 1.0,
            translucent: 0.0,
            tex_w: 1.0,
            tex_h: 1.0,
        }
    }
}

impl LevelParams {
    /// The same parameters for the texture `image`, whose size in texels a sky face's mapping divides
    /// by (`sithRenderSky_HorizonFaceToPlane` samples the `.mat` as the rasterizer wraps it).
    pub fn textured(self, image: Option<&Image>) -> Self {
        match image {
            Some(image) => {
                let size = image.texture_descriptor.size;
                LevelParams { tex_w: size.width as f32, tex_h: size.height as f32, ..self }
            }
            None => self,
        }
    }
}

#[derive(Asset, TypePath, AsBindGroup, Clone)]
pub struct LevelMaterial {
    #[texture(0)]
    #[sampler(1)]
    pub base_color_texture: Option<Handle<Image>>,
    #[uniform(2)]
    pub params: LevelParams,
    /// The current camera's half of the sky mappings, written every frame the camera turns
    /// (`sky::SkyParams::frame`). Every material carries it; only a sky face's vertices read it.
    #[uniform(3)]
    pub sky: crate::sky::SkyParams,
    /// The camera's dynamic lights, written every frame (`materials_follow_view`): the nearest
    /// thirty-two things' lights, which the shader sums onto a fragment by distance.
    #[uniform(4)]
    pub lights: crate::lights::LightList,
}

/// The level materials, noted as they are made (the level's and a changed face's), so the frame's
/// uniforms reach every one (`materials_follow_view`).
#[derive(Resource, Default)]
pub(crate) struct LevelMaterials(pub Vec<Handle<LevelMaterial>>);

impl LevelMaterials {
    /// A level material, once.
    pub(crate) fn note(&mut self, material: &Handle<LevelMaterial>) {
        if !self.0.iter().any(|held| held == material) {
            self.0.push(material.clone());
        }
    }
}

impl Material for LevelMaterial {
    fn fragment_shader() -> ShaderRef {
        LEVEL_HANDLE.into()
    }

    // A translucent face blends after the opaque level, as `StandardMaterial::alpha_mode` does.
    fn alpha_mode(&self) -> AlphaMode {
        if self.params.translucent > 0.5 { AlphaMode::Blend } else { AlphaMode::Opaque }
    }

}

/// The shader text and the handle it is registered under.

pub const LEVEL_HANDLE: Handle<Shader> =
    Handle::Uuid(Uuid::from_u128(0x4a4b_4c45_5645_4c00_0001_0000_0000_0001), core::marker::PhantomData);

/// Registers the shader and the material plugin.
pub struct LevelMaterialPlugin;

impl Plugin for LevelMaterialPlugin {
    fn build(&self, app: &mut App) {
        bevy::asset::load_internal_asset!(app, LEVEL_HANDLE, "level.wesl", Shader::from_wesl);
        app.add_plugins(MaterialPlugin::<LevelMaterial>::default());
    }
}
