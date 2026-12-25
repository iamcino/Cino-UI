// A finished picture: one from the CPU, a scene, a chart, what the app drew itself.
struct Uniforms {
    P: vec4f,  // its place in the window: corner and size, in physical pixels
    W: vec4f,  // size of the window, how strong, its colours are multiplied by their cover
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var T: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) uv: vec2f,
}
@vertex
fn corner_at(@builtin(vertex_index) v: u32) -> Seen {
    let c = vec2f(f32(v == 1u || v == 2u || v == 4u), f32(v == 2u || v == 4u || v == 5u));
    let p = (u.P.xy + u.P.zw * c) / u.W.xy;
    return Seen(vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0), c);
}

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    let c = textureSampleLevel(T, linear, in.uv, 0.0);
    return vec4f(c.rgb * select(c.a, 1.0, u.W.w > 0.5), c.a) * u.W.z;
}
