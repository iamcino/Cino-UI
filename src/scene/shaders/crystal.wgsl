// One facet of cut crystal, as `draw` in crystal.rs.
struct Uniforms {
    V: vec4f,
    K: vec4f,  // where the lamp is, dark
}
@group(0) @binding(0) var<uniform> u: Uniforms;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) H: vec3f,
    @location(1) E: vec3f,
    @location(2) N: vec3f,
    @location(3) q: vec3f,  // behind the ribbon, how much of it is there, how much it flashes
    @location(4) o: vec2f,
}
fn place(a: vec2f) -> vec4f {
    return vec4f((a.x - u.V.x) / u.V.z * 2.0 - 1.0, 1.0 - (a.y - u.V.y) / u.V.w * 2.0, 0.0, 1.0);
}
@vertex
fn corner_at(@location(0) a: vec2f, @location(1) h: vec3f, @location(2) e: vec3f, @location(3) n: vec3f, @location(4) q: vec3f, @location(5) o: vec2f) -> Seen {
    return Seen(place(a), h, e, n, q, o);
}

fn env(d: vec3f, k: f32) -> f32 {
    let lamp = u.K.x;
    let s = d.x * 0.82 + d.y * 0.58 + k;
    let v = pow(0.5 + 0.5 * sin(s * 7.0 + lamp * 1.7), 7.0) * 0.95
        + pow(0.5 + 0.5 * sin((d.y * 0.8 - d.x * 0.5 + k) * 11.0 - lamp * 1.1 + 2.0), 14.0) * 0.7;
    return v + 0.16 * (1.0 - d.y);
}

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    let dark = u.K.y;
    let behind = in.q.x > 0.5;
    let cov = smoothstep(0.0, 1.1, min(in.E.x, min(in.E.y, in.E.z)));
    let line = min(in.H.x, min(in.H.y, in.H.z));
    let n = normalize(in.N + vec3f(in.o * 0.42, 0.0));
    let v = vec3f(0.0, 0.0, -1.0);
    var r = refract(v, n, 0.64);
    r = mix(r, vec3f(n.xy * 1.2, r.z), 0.45);
    let split = 0.075 + 0.05 * length(in.o);
    var c = vec3f(env(r, -split), env(r, 0.0), env(r, split));
    let f = reflect(v, n);
    let edge = 1.0 - abs(n.z);
    c += vec3f(env(f, -0.03), env(f, 0.0), env(f, 0.03)) * (0.10 + 0.75 * edge * edge * edge);
    let hue = 0.5 + 0.5 * cos(vec3f(0.0, 2.1, 4.2) + (in.o.x - in.o.y) * 2.6 + in.N.x * 5.0 + u.K.x);
    c += exp(-line * line) * (vec3f(0.75) + hue * 0.55);
    c *= (1.0 + in.q.z * 1.6) * select(0.98, 0.50, behind);
    let body = mix(vec3f(0.17, 0.42, 0.90), vec3f(0.30, 0.50, 1.0), dark);
    let ba = (select(0.13, 0.10, behind) + 0.16 * edge * edge) * mix(1.25, 0.75, dark);
    let w = dot(c, vec3f(0.33));
    c = mix(c, vec3f(w), 0.26);
    let a = saturate(ba + w * 0.62);
    let rgb = min(min(body * ba + c * 0.74, vec3f(1.05)), vec3f(a + 0.35));
    return vec4f(rgb, a) * cov * in.q.y;
}
