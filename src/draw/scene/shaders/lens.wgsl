// One capsule of solid glass that bends what is behind it, as `draw` in lens.rs.
struct Uniforms {
    V: vec4f,
    P: vec4f,  // from, to
    C: vec4f,  // radius, and the two levels that cut it
    T: vec4f,  // tint
    K: vec4f,  // dark, how much of it is there, how full, how much it flashes
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var S: texture_2d<f32>;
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

// As smoothstep, which must not run downwards in WGSL.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}
// How far to a capsule cut by two level lines; the same as `Piece::distance`.
fn sd(q: vec2f) -> f32 {
    let ab = u.P.zw - u.P.xy;
    let h = saturate(dot(q - u.P.xy, ab) / dot(ab, ab));
    let d = length(q - u.P.xy - ab * h) - u.C.x;
    let r = 12.0;
    let e = max(u.C.y - q.y, q.y - u.C.z);
    return length(max(vec2f(d + r, e + r), vec2f(0.0))) - r + min(max(d, e) + r, 0.0);
}
fn along(q: vec2f) -> f32 {
    let ab = u.P.zw - u.P.xy;
    let l = length(ab);
    return (dot(q - u.P.xy, ab) / l + u.C.x) / (l + 2.0 * u.C.x);
}
fn at(q: vec2f) -> vec3f {
    let v = textureSampleLevel(S, linear, clamp(q / u.V.zw, vec2f(0.002), vec2f(0.998)), 0.0);
    return v.rgb + (1.0 - v.a) * mix(vec3f(0.80, 0.87, 0.97), vec3f(0.10, 0.09, 0.18), u.K.x);
}

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    let p = in.p;
    let dark = u.K.x;
    let fill = u.K.z;
    let tint = u.T.rgb;
    let d = sd(p);
    if (d > 60.0) { return vec4f(0.0); }
    if (d > 0.0) {
        let a = (1.0 - smoothstep(-16.0, 24.0, sd(p - vec2f(5.0, 15.0)))) * mix(0.24, 0.42, dark);
        let own = select(0.0, 0.75 * smoothstep(0.0, 0.6, fill), fill > 0.01);
        let c = mix(mix(vec3f(0.12, 0.20, 0.44), tint * 0.62, own), vec3f(0.0, 0.01, 0.06), dark * 0.8);
        return vec4f(c, 1.0) * a * u.K.y * smoothstep(0.0, 1.2, d);
    }
    let e = vec2f(0.6, 0.0);
    let n = normalize(vec2f(sd(p + e.xy) - sd(p - e.xy), sd(p + e.yx) - sd(p - e.yx)) + 1e-5);
    let deep = -d;
    let wide = 23.0;
    let thick = 46.0;
    let x = saturate(deep / wide);
    let k = 1.0 - x;
    let k4 = k * k * k * k;
    let h = pow(max(1.0 - k4, 0.0), 0.25);
    let steep = select(min(k * k * k / pow(max(1.0 - k4, 1e-4), 0.75), 8.5), 0.0, x > 0.999) * thick / wide;
    let iv = 1.0 / sqrt(steep * steep + 1.0);
    let N = vec3f(n * steep * iv, iv);
    let z = h * thick + thick * 0.32;
    var col = vec3f(0.0);
    var sum = vec3f(0.0);
    // Seven colours of light, each bent by its own measure.
    for (var i = 0; i < 7; i++) {
        let t = f32(i) / 6.0;
        let eta = 1.0 / (1.50 + 0.20 * (t - 0.5));
        let cf = -eta * N.z + sqrt(max(1.0 - eta * eta * (1.0 - N.z * N.z), 0.0));
        let r = vec3f(-cf * N.xy, -eta - cf * N.z);
        let w = max(vec3f(0.0), 1.0 - abs(t - vec3f(0.12, 0.5, 0.88)) * 2.6);
        col += at(p + r.xy / max(-r.z, 0.15) * z) * w;
        sum += w;
    }
    col /= sum;
    let grazing = 1.0 - N.z;
    let fresnel = 0.04 + 0.96 * grazing * grazing * grazing * grazing * grazing;
    col = mix(col, at(p + n * 28.0), clamp(fresnel * 0.40, 0.0, 0.5));
    let grey = dot(col, vec3f(0.3, 0.59, 0.11));
    col = saturate(grey + (col - grey) * 1.35);
    // Colour runs through the glass; the front of it is a little brighter.
    let front = fill * 1.14 - along(p) - 0.05;
    let full = smoothstep(-0.06, 0.06, front) * step(0.001, fill);
    let glow = exp(-(front / 0.10) * (front / 0.10)) * step(0.001, fill) * step(fill, 0.985);
    let rich = mix(vec3f(grey), col, 1.3);
    let through = mix(vec3f(1.0), tint, mix(0.80, 0.78, dark));
    let day = clamp((mix(vec3f(grey), col, 0.9) - 0.74) * 1.25 + 0.84, vec3f(0.42), vec3f(1.12));
    let coloured = mix(day, rich * 1.35 + 0.10, dark) * through * mix(0.74, 1.0, dark) + tint * mix(0.30, 0.26, dark);
    let clear = mix(saturate((mix(vec3f(grey), col, 1.05) - 0.80) * 1.2 + 0.84) * vec3f(0.95, 0.97, 1.0), col * 1.15 + vec3f(0.05, 0.06, 0.11), dark);
    col = mix(clear, coloured, full) + glow * 0.25;
    let ring = 1.0 - saturate(abs((deep - wide * 0.22) / (wide * 0.28)));
    col *= 1.0 - ring * ring * 0.12;
    let lit = dot(n, vec2f(-0.7071));
    let above = pow(max(lit, 0.0), 1.25);
    let below = pow(max(-lit, 0.0), 1.85) * 0.58;
    let rim = saturate(1.0 - deep / 2.2) * (0.20 + 0.88 * above + 0.60 * below);
    let inner = saturate(1.0 - deep / (wide * 0.72));
    col += (vec3f(0.70) + col * 0.35) * (rim + inner * inner * (0.34 * above + 0.20 * below)) + u.K.w * 0.18 * (1.0 - x * 0.6);
    return vec4f(saturate(col), 1.0) * (clamp(deep, 0.0, 1.2) / 1.2 * u.K.y);
}
