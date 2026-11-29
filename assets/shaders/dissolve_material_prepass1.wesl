import bevy_pbr::{
    prepass::io::{VertexOutput, FragmentOutput},
    render::mesh_view_bindings::globals,
};

// Must be identical to the noise in dissolve_material.wgsl
fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}

fn value_noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(
        mix(hash31(i + vec3<f32>(0.0, 0.0, 0.0)), hash31(i + vec3<f32>(1.0, 0.0, 0.0)), u.x),
        mix(hash31(i + vec3<f32>(0.0, 1.0, 0.0)), hash31(i + vec3<f32>(1.0, 1.0, 0.0)), u.x),
        u.y,
    );
    let b = mix(
        mix(hash31(i + vec3<f32>(0.0, 0.0, 1.0)), hash31(i + vec3<f32>(1.0, 0.0, 1.0)), u.x),
        mix(hash31(i + vec3<f32>(0.0, 1.0, 1.0)), hash31(i + vec3<f32>(1.0, 1.0, 1.0)), u.x),
        u.y,
    );
    return mix(a, b, u.z);
}

// Same structure as Bevy's own prepass.wgsl: only define `fragment`
// when the prepass actually has fragment outputs.
@if(PREPASS_FRAGMENT)
@fragment
fn fragment(in: VertexOutput) -> FragmentOutput {
    let noise = value_noise(in.world_position.xyz * 4.0);
    let threshold = 0.5 + 0.5 * sin(globals.time);
    if noise > threshold {
        discard;
    }

    var out: FragmentOutput;
    @if(NORMAL_PREPASS) {
        out.normal = vec4<f32>(normalize(in.world_normal) * 0.5 + vec3<f32>(0.5), 1.0);
    }
    @if(DEPTH_CLAMP_ORTHO) {
        out.frag_depth = in.unclipped_depth;
    }
    return out;
}
