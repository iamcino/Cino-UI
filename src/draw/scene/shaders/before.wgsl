// What was there before a change of theme, outside a circle that grows.
struct Uniforms {
    V: vec4f,
    C: vec4f,  // middle, radius, how soft
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var T: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) p: vec2f,
}
@vertex
fn corner_at(@builtin(vertex_index) i: u32) -> Seen {
    let a = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Seen(vec4f(a, 0.0, 1.0), (a * vec2f(0.5, -0.5) + 0.5) * u.V.zw);
}

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    let keep = smoothstep(-u.C.w, 0.0, length(in.p - u.C.xy) - u.C.z);
    return textureSampleLevel(T, linear, in.p / u.V.zw, 0.0) * keep;
}
