// The ribbon of glass, as `draw` in ribbon.rs, and the glow under it.
struct Uniforms {
    V: vec4f,
    K: vec4f,  // where the lamp is, dark, where the ring has come to
}
@group(0) @binding(0) var<uniform> u: Uniforms;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) N: vec3f,
    @location(1) q: vec4f,  // across, along, how much of it is there, below 0 for the glow
}
fn place(a: vec2f) -> vec4f {
    return vec4f((a.x - u.V.x) / u.V.z * 2.0 - 1.0, 1.0 - (a.y - u.V.y) / u.V.w * 2.0, 0.0, 1.0);
}
@vertex
fn corner_at(@location(0) a: vec2f, @location(1) n: vec3f, @location(2) q: vec4f) -> Seen { return Seen(place(a), n, q); }

// A dark room with three soft boxes; what is between them stays clear.
fn env(s: f32) -> f32 {
    let lamp = u.K.x;
    return pow(0.5 + 0.5 * sin(s * 3.1 + lamp), 5.0) * 0.74 + pow(0.5 + 0.5 * sin(s * 7.3 - lamp * 0.7 + 1.7), 18.0) * 0.12;
}
fn film(t: f32) -> vec3f { return 0.5 + 0.5 * cos(6.2832 * (t + vec3f(0.0, 0.33, 0.67))); }
fn face(t: f32) -> vec3f { return mix(vec3f(0.40, 0.80, 1.0), vec3f(0.74, 0.64, 1.0), 0.5 + 0.5 * cos(6.2832 * t)); }

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    let lamp = u.K.x;
    let dark = u.K.y;
    let v = in.q.x;
    let s = in.q.y;
    if (in.q.w < 0.0) {
        let f = face(s * 0.6 + lamp * 0.06);
        let z = exp(-v * v * 3.4) * (1.0 - smoothstep(0.75, 1.0, abs(v))) * in.q.z * mix(0.50, 0.36, dark);
        let c = mix(mix(vec3f(1.0), f, 0.42), mix(vec3f(0.10, 0.22, 0.95), f, 0.42), dark);
        return vec4f(c * z, z * mix(0.85, 0.45, dark));
    }
    let n = normalize(in.N);
    let nz = abs(n.z);
    let fr = pow(max(1.0 - nz, 0.0), 2.4);
    let w = n.x * 0.86 + n.y * 0.62 + s * 1.3;
    let d = 0.015 + 0.05 * fr;
    let e = vec3f(env(w - d), env(w), env(w + d));
    let f = face(w * 0.30 + s * 0.5 + lamp * 0.10);
    let fire = film(s * 1.6 + lamp * 0.10);
    let body = mix(mix(vec3f(0.24, 0.56, 1.0), f, 0.40), mix(vec3f(0.10, 0.26, 0.95), f, 0.45), dark);
    let edge = smoothstep(0.90, 0.985, abs(v)) * (1.0 - smoothstep(0.994, 1.0, abs(v)));
    let cov = (1.0 - smoothstep(0.985, 1.0, abs(v))) * smoothstep(0.0, 0.16, nz);
    let ba = mix(0.13, 0.14, dark) + mix(0.46, 0.55, dark) * fr;
    var c = body * ba * mix(1.0, 0.95, dark) + e * mix(0.78, 0.60, dark) * (0.45 + 0.55 * fr) + mix(vec3f(1.0), fire, 0.55) * edge * 0.70;
    let away = (s - u.K.z) * 7.0;
    c += exp(-away * away) * (vec3f(0.25) + f * 0.5) * (0.3 + fr);
    let a = saturate(ba + dot(e, vec3f(0.33)) * mix(0.34, 0.30, dark) + edge * 0.5);
    return vec4f(min(c, vec3f(a + 0.30)), a) * cov * in.q.z;
}
