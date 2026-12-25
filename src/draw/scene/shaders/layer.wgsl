// One picture, moved, folded, bent by the ring and revealed along its map.
// The same steps as `layer` in cpu.rs.
struct Uniforms {
    V: vec4f,
    B: vec4f,  // the picture's place
    X: vec4f,  // moved by, pivot
    W: vec4f,  // turn, size, alpha, how much is reached
    H: vec4f,  // fold, sky, how it is revealed, how wide the edge is
    R: vec4f,  // ring: from, how far, how strong
    L: vec4f,  // light that passes over: where, how strong; bobbing: how much, time
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var T: texture_2d<f32>;
@group(0) @binding(2) var linear: sampler;
@group(0) @binding(3) var M: texture_2d<f32>;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) p: vec2f,
}
@vertex
fn corner_at(@builtin(vertex_index) i: u32) -> Seen {
    let a = vec2f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0);
    return Seen(vec4f(a, 0.0, 1.0), (a * vec2f(0.5, -0.5) + 0.5) * u.V.zw);
}

fn hill(x: f32) -> f32 { return exp(-x * x); }

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    let p = in.p;
    var q = p;
    if (u.R.z > 0.0 && u.R.w > 0.0) {
        let e = q - u.R.xy;
        let r = length(e) + 0.001;
        let k = (r - u.R.z * 620.0) / 70.0;
        q -= e / r * sin(k * 3.1) * exp(-k * k) * u.R.w * exp(-u.R.z * 1.6);
    }
    q -= u.X.xy + u.X.zw;
    let s = sin(u.W.x);
    let o = cos(u.W.x);
    q = u.X.zw + vec2f(o * q.x + s * q.y, -s * q.x + o * q.y) / u.W.y;
    var light = 1.0;
    if (abs(u.H.x) > 0.001) {
        let foot = u.B.y + u.B.w + 10.0;
        let a = u.H.x * 1.5707963;
        let up = (foot - q.y) / max(cos(a), 0.01);
        let z = 1.0 + up * sin(a) * 0.0011;
        q = vec2f(380.0 + (q.x - 380.0) * z, foot - up * z);
        light = 1.0 - u.H.x * 0.62;
    }
    q += u.L.z * vec2f(0.55 * sin(q.y * 0.016 + u.L.w * 1.1), sin(q.x * 0.011 - u.L.w * 1.6) + 0.35 * sin(q.x * 0.0253 - u.L.w * 2.72));
    var at = (q - u.B.xy) / u.B.zw;
    if (at.x < 0.0 || at.x > 1.0 || at.y > 1.0 || (at.y < 0.0 && u.H.y < 0.5)) { return vec4f(0.0); }
    at.y = max(at.y, 0.0);
    let picture = textureSampleLevel(T, linear, at, 0.0);
    var v = picture.rgb * light;
    var alpha = picture.a;
    var cover = 1.0;
    if (u.H.z > 0.5) {
        let m = textureSampleLevel(M, linear, at, 0.0).r;
        let z = (u.W.w * (1.0 + u.H.w) - m) / u.H.w;
        cover = smoothstep(0.0, 1.0, z);
        if (u.H.z > 3.5) {
            // Brown you can almost see through, a red film, then the picture.
            var c = vec3f(0.1485, 0.055, 0.02475) + v * 0.22;
            c = mix(c, v * vec3f(0.80, 0.40, 0.26) + vec3f(0.06, 0.012, 0.004), smoothstep(0.34, 0.48, z));
            let gold = hill((z - 0.16) / 0.05) + 0.8 * hill((z - 0.46) / 0.05);
            v = mix(c, v, smoothstep(0.66, 0.90, z)) + gold * vec3f(0.23, 0.13, 0.044);
            cover = smoothstep(0.0, 0.12, z);
        } else if (u.H.z < 1.5) {
            v += hill((z - 1.4) / 0.9) * step(0.5, m) * 0.35 * alpha;
        } else if (u.H.z < 2.5) {
            let wet = hill((z - 1.2) / 1.5);
            let n = min(alpha * cover * (1.0 + 1.15 * wet) + wet * cover * alpha * 0.10, 1.0);
            v *= select(0.0, n / max(alpha, 1e-6), alpha > 0.0);
            alpha = n;
            cover = 1.0;
        }
    }
    v += hill((p.x * 0.86 + p.y * 0.5 - u.L.x) / 70.0) * u.L.y * alpha;
    return vec4f(v, alpha) * (u.W.z * cover);
}
