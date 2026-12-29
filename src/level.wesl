// The level-surface shader: a *fragment-only* material, which is how Bevy 0.20 custom materials work
// — the framework's mesh pipeline supplies the vertex stage and the inter-stage `VertexOutput`, so a
// material never declares its own vertex entry point or its own output struct.
//
// Bindings live at `MATERIAL_BIND_GROUP` (3): group 0 is the view, group 2 the mesh, and a material's
// own `AsBindGroup` bindings are group 3. Declaring them at 2 fails pipeline validation with
// "group 2 binding 0 is not available in the pipeline layout".
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::forward_io::VertexOutput;

struct LevelParams {
    far_r: f32,
    far_g: f32,
    far_b: f32,
    fade_start: f32,
    fade_end: f32,
    infra: f32,
    cels: f32,
    translucent: f32,
    tex_w: f32,
    tex_h: f32,
};

// The current camera's half of the sky mappings (`sky::SkyParams`).
struct SkyParams {
    horizon_u: f32,
    horizon_v: f32,
    sin_roll: f32,
    cos_roll: f32,
    texels_per_pixel: f32,
    centre_x: f32,
    centre_y: f32,
    ceiling_z: f32,
};

// The camera's dynamic lights (`lights::LightList`): position and intensity, and how many.
struct LightList {
    lights: array<vec4<f32>, 32>,
    count: f32,
    pad0: f32,
    pad1: f32,
    pad2: f32,
};

@group(3) @binding(0) var base_color_texture: texture_2d<f32>;
@group(3) @binding(1) var base_color_sampler: sampler;
@group(3) @binding(2) var<uniform> params: LevelParams;
@group(3) @binding(3) var<uniform> sky: SkyParams;
@group(3) @binding(4) var<uniform> lights: LightList;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var uv = in.uv;
    // A sky face (`sithRenderSky`, `sky.rs`): the mesh's UVs carry only the offsets, in UV units, and
    // the texel itself is a rule of the screen. `uv_b.x` is the face's kind: 1 the horizon sky, 2 the
    // ceiling sky (`sky::HORIZON`, `sky::CEILING`). A model's mesh carries no `uv_b`.
    @if(VERTEX_UVS_B)
    {
        if (in.uv_b.x > 0.5) {
            let size = vec2<f32>(params.tex_w, params.tex_h);
            var texel = vec2<f32>(0.0);
            if (in.uv_b.x < 1.5) {
                // `sithRenderSky_HorizonFaceToPlane` (`0x4f2e30`): the pixel's offset from the canvas
                // centre, turned by the camera's roll, in texels, plus the view angles' scroll.
                let p = (in.position.xy - vec2<f32>(sky.centre_x, sky.centre_y)) * sky.texels_per_pixel;
                texel = vec2<f32>(
                    p.x * sky.cos_roll - p.y * sky.sin_roll + sky.horizon_u,
                    p.x * sky.sin_roll + p.y * sky.cos_roll + sky.horizon_v);
            } else {
                // `sithRenderSky_CeilingFaceToPlane` (`0x4f2f60`): the line of sight followed to the
                // plane `z = Ceiling Sky Z`, 1000 units when the plane is not ahead, and the texel is
                // that point's world x and y times 16.
                let eye = view.world_position.xyz;
                let dir = normalize(in.world_position.xyz - eye);
                var t = 1000.0;
                let d = sky.ceiling_z - eye.z;
                if (d > 0.00001 && dir.z > 0.00001 && dir.z * 1000.0 >= d && d <= 1000.0) {
                    t = d / dir.z;
                }
                texel = (eye.xy + t * dir.xy) * 16.0;
            }
            uv = fract(uv + texel / size);
        }
    }
    // A world texture with more than one frame is packed into one column, cel 0 at the top, exactly
    // like a sprite's `.mat` — so the surface's cel (carried in the vertex colour's alpha) picks the
    // band and the sampling wraps inside it. Single-cel materials, which is almost all of them, skip
    // this and sample as they always have.
    if (params.cels > 1.5) {
        let cel = clamp(floor(in.color.a + 0.5), 0.0, params.cels - 1.0);
        // The mesh's UVs are texel space divided by the whole strip, so `v * cels` is back in cel
        // units: wrap inside one cel, then move to the chosen band.
        uv.y = (fract(uv.y * params.cels) + cel) / params.cels;
    }
    let tex = textureSample(base_color_texture, base_color_sampler, uv);
    // Alpha is the cel channel here, not coverage, so the light term multiplies the colour only.
    // A face with the `0x2` flag draws at the engine's one alpha, `0x5a` of 255
    // (`rdCache_SendFaceListToHardware`, `0043b1c0:139`); every other face is opaque.
    var cover = select(1.0, 0x5a / 255.0, params.translucent > 0.5);
    // The camera's dynamic lights (`sithRender_BuildDynamicLights`, `0x4c79a0`): a light adds its
    // intensity less 0.8 a unit to a fragment within `intensity / 0.8` (`rdCamera_SetAttenuation`),
    // and the walk stops once the sum reaches 1 (`:84`). The sum rides the baked light's ramp scale,
    // `uv_b.y`, as the engine adds it to a vertex's light before the colormap. The level meshes
    // carry `uv_b`; a model's does not, and takes none.
    var lit = 0.0;
    @if(VERTEX_UVS_B)
    {
        let n = u32(lights.count);
        for (var i: u32 = 0u; i < n; i++) {
            let light = lights.lights[i];
            let r = distance(in.world_position.xyz, light.xyz);
            if (r < light.w / 0.8) {
                lit += light.w - r * 0.8;
            }
            if (lit >= 1.0) {
                break;
            }
        }
        lit *= in.uv_b.y;
    }
    var base = vec4<f32>(tex.rgb * (in.color.rgb + lit), cover);
    // The light ramp's distance term: near geometry is untouched, far geometry walks toward the
    // colormap's darkest table, which is what the retail renderer does with its brightness tables.
    let d = distance(in.world_position.xyz, view.world_position.xyz);
    let t = clamp((d - params.fade_start) / max(params.fade_end - params.fade_start, 0.001), 0.0, 1.0);
    let far = vec3<f32>(params.far_r, params.far_g, params.far_b);
    base = vec4<f32>(mix(base.rgb, far, t), cover);

    // Force seeing: lift the reds and drop the blues, the way the infrared pass reads.
    if (params.infra > 0.5) {
        let grey = dot(base.rgb, vec3<f32>(0.3, 0.6, 0.1));
        base = vec4<f32>(vec3<f32>(grey * 1.4, grey * 0.6, grey * 0.4), cover);
    }
    return base;
}
