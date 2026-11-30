//! The finished picture through the engine's palette tint and add.
//!
//! Runs as a `FullscreenMaterial` on the world camera, after its main pass: the source is the
//! picture the camera just produced, and the output replaces it. `palette.rs` owns the numbers.

import bevy_core_pipeline::fullscreen_vertex_shader::FullscreenVertexOutput;

struct PaletteTint {
    multiplier: vec4<f32>,
    add: vec4<f32>,
}

@group(0) @binding(0) var screen_texture: texture_2d<f32>;
@group(0) @binding(1) var texture_sampler: sampler;
@group(0) @binding(2) var<uniform> palette: PaletteTint;

@fragment
fn fs_main(in: FullscreenVertexOutput) -> @location(0) vec4<f32> {
    let source = textureSample(screen_texture, texture_sampler, in.uv);
    // `stdPalEffects_UpdatePalette`: the palette byte is scaled by `1 + tint/2` and clamped at 255,
    // then the add bytes join it, clamped at 255 again. The add is in byte (sRGB) space.
    let tinted = min(source.rgb * palette.multiplier.rgb, vec3<f32>(1.0));
    let bytes = min(pow(tinted, vec3<f32>(1.0 / 2.2)) + palette.add.rgb, vec3<f32>(1.0));
    return vec4<f32>(pow(bytes, vec3<f32>(2.2)), source.a);
}