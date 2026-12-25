// One face of the folded sheet, as `draw` in fold.rs.
struct Uniforms {
    V: vec4f,
    K: vec4f,  // dark, how much of it is there
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var T: texture_2d<f32>;
@group(0) @binding(2) var tiled: sampler;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) H: vec3f,
    @location(1) E: vec3f,
    @location(2) q: vec2f,
    @location(3) c: vec4f,
    @location(4) p: vec2f,
}
fn place(a: vec2f) -> vec4f {
    return vec4f((a.x - u.V.x) / u.V.z * 2.0 - 1.0, 1.0 - (a.y - u.V.y) / u.V.w * 2.0, 0.0, 1.0);
}
@vertex
fn corner_at(@location(0) a: vec2f, @location(1) h: vec3f, @location(2) q: vec2f, @location(3) c: vec4f, @location(4) e: vec3f) -> Seen {
    return Seen(place(a), h, e, q, c, a);
}

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    let dark = u.K.x;
    let grain = textureSampleLevel(T, tiled, in.q / 256.0, 0.0).r - 0.5;
    let folded = in.c.a;
    var c = in.c.rgb * (1.0 + grain * 0.13);
    let near = min(in.H.x, min(in.H.y, in.H.z));
    var kind = in.E.z;
    if (in.H.x <= near + 0.001) {
        kind = in.E.x;
    } else if (in.H.y <= near + 0.001) {
        kind = in.E.y;
    }
    let quiet = smoothstep(275.0, 370.0, in.p.y + max(0.0, in.p.x - 350.0) * 1.5);
    let dash = select(1.0, step(0.42, fract((in.q.x + in.q.y) / 11.0)), kind > 1.5);
    let ink = (1.0 - smoothstep(0.25, 1.15, near)) * step(0.5, kind);
    c = mix(c, mix(vec3f(0.62, 0.33, 0.20), vec3f(1.0, 0.62, 0.34), dark), ink * (1.0 - folded) * dash * 0.42 * quiet);
    let ridge = mix(vec3f(1.0, 0.95, 0.86), vec3f(1.0, 0.78, 0.50), dark);
    c = select(mix(c, ridge, ink * folded * 0.55), mix(c, c * 0.72, ink * folded * 0.5), kind > 1.5);
    return vec4f(min(c, vec3f(1.0)), 1.0) * u.K.y;
}
