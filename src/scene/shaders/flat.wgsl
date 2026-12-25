struct Uniforms {
    V: vec4f,
}
@group(0) @binding(0) var<uniform> u: Uniforms;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) k: vec4f,
}
fn place(a: vec2f) -> vec4f {
    return vec4f((a.x - u.V.x) / u.V.z * 2.0 - 1.0, 1.0 - (a.y - u.V.y) / u.V.w * 2.0, 0.0, 1.0);
}
@vertex
fn corner_at(@location(0) a: vec2f, @location(1) k: vec4f) -> Seen { return Seen(place(a), k); }

@fragment
fn paint(in: Seen) -> @location(0) vec4f { return in.k; }
