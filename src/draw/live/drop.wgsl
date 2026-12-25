// A drop of clear glass that lies over the window. S is a picture of the window without
// the drop. Lengths are physical pixels from the corner of this part, y goes down.
struct Uniforms {
    V: vec4f,  // corner of this part in the window, size of the window
    A: vec4f,  // middle and half size of the drop
    T: vec4f,  // the bead behind it, corner radius, lift
    D: vec4f,  // scale, dark, there is a drop
    W: vec4f,  // ring: middle, how far, strength
    B: vec4f,  // box of the ring: left, top, right, bottom
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var S: texture_2d<f32>;
@group(0) @binding(2) var near: sampler;

const LAMP = vec2f(-0.5523, -0.8336);

@vertex
fn corner_at(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

// As smoothstep, which must not run downwards in WGSL.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}
fn box(p: vec2f, h: vec2f, r: f32) -> f32 {
    let q = abs(p) - h + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, vec2f(0.0))) - r;
}
// Two shapes of water that touch flow into one.
fn melt(a: f32, b: f32, k: f32) -> f32 {
    let h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}
fn shape(p: vec2f) -> f32 {
    let d = box(p - u.A.xy, u.A.zw, u.T.z);
    let away = saturate(length(u.T.xy - u.A.xy) / u.A.w - 0.35);
    if (away <= 0.0) { return d; }
    return melt(d, length(p - u.T.xy) - u.A.w * 0.58 * away, 18.0 * u.D.x * away);
}
// The window here. Where it lets the desktop through, glass shows its own pale ground:
// the words below would shine through it a second time.
fn at(p: vec2f) -> vec3f {
    let c = textureSampleLevel(S, near, clamp(p + u.V.xy, vec2f(0.5), u.V.zw - 0.5) / u.V.zw, 0.0);
    return c.rgb + (1.0 - c.a) * mix(0.93, 0.12, u.D.y);
}

@fragment
fn paint(@builtin(position) place: vec4f) -> @location(0) vec4f {
    let p = place.xy;
    let px = u.D.x;
    let dark = u.D.y;
    var c = vec4f(0.0);
    // The ring pushes what is below outward on its front and back in behind it.
    if (u.W.w > 0.0) {
        let v = p - u.W.xy;
        let q = length(v);
        let x = (q - u.W.z) / (13.0 * px);
        if (abs(x) < 2.6 && q > 0.01 && all(p > u.B.xy) && all(p < u.B.zw)) {
            // Nothing from outside the box is drawn in.
            let m = min(p - u.B.xy, u.B.zw - p);
            let wave = x * exp(-x * x) * 2.33 * u.W.w * ramp(0.0, 12.0 * px, min(m.x, m.y));
            // Steeper than this and the picture would fold over itself.
            let bent = at(p - v / q * wave * 4.6 * px) + dot(v / q, vec2f(-0.55, -0.83)) * wave * mix(0.16, 0.10, dark);
            let cover = ramp(2.6, 2.0, abs(x));
            c = vec4f(saturate(bent) * cover, cover);
        }
    }
    if (u.D.z > 0.5) {
        let d = shape(p);
        let lift = u.T.w;
        let e = vec2f(0.75, 0.0);
        var n = vec2f(shape(p + e.xy) - shape(p - e.xy), shape(p + e.yx) - shape(p - e.yx));
        n /= max(length(n), 1e-4);
        // Its shadow lies on the window, below and a little to the right, with the light
        // that went through gathered at its edge.
        let s = max(shape(p + vec2f(-1.5, -5.0) * px * lift), 0.0) / (8.0 * px);
        let shade = 0.15 * lift * exp(-s * s * 1.4) * mix(1.0, 1.5, dark);
        let outside = vec4f(at(p) * vec3f(0.0, 0.08, 0.28) * shade + c.rgb * (1.0 - shade), shade + c.a * (1.0 - shade));

        // A round shoulder and a flat middle: the angle of the surface gives, by Snell, how
        // far a ray is bent, and blue is bent more than red.
        let wide = min(min(u.A.z, u.A.w) * 0.56, 24.0 * px);
        let deep = saturate(-d / wide);
        let k = 1.0 - deep;
        let up = sqrt(max(1.0 - k * k, 1e-4));
        let tilt = atan(k / up);
        let high = (up + 0.28) * wide * lift;
        let bend = tan(tilt - asin(sin(tilt) / vec3f(1.44, 1.52, 1.62))) * high;
        var glass = vec3f(at(p - n * bend.r).r, at(p - n * bend.g).g, at(p - n * bend.b).b);
        // The body takes a little light, more above.
        let above = clamp((u.A.y - p.y) / u.A.w, -1.0, 1.0);
        glass = mix(glass, vec3f(1.0), mix(0.05, 0.04, dark) + 0.03 * above);
        // The rim mirrors: Fresnel, bright towards the lamp above left and where the light
        // leaves again opposite, dark between them so it shows on white too.
        let lamp = dot(n, LAMP);
        let rim = k * k * k * k * k;
        glass *= 1.0 - mix(0.30, 0.18, dark) * rim * (1.0 - abs(lamp) * 0.75);
        let line = ramp(2.4 * px, 0.5 * px, abs(d + 1.3 * px));
        let shine = pow(max(lamp, 0.0), 2.2) + 0.62 * pow(max(-lamp, 0.0), 3.0);
        glass = mix(glass, vec3f(1.0), saturate(line * (0.16 + 0.95 * shine)));
        // Light gathered inside, opposite the lamp.
        glass += ramp(0.0, 0.35, deep) * ramp(0.95, 0.35, deep) * max(-lamp, 0.0) * mix(0.08, 0.07, dark);
        // A fine dark line holds the edge on a light window.
        glass *= 1.0 - mix(0.22, 0.0, dark) * ramp(1.1 * px, 0.0, abs(d + 0.2 * px)) * (1.0 - shine);
        let all_ = mix(outside, vec4f(saturate(glass), 1.0), saturate(0.5 - d));
        c = mix(c, all_, ramp(0.0, 0.55, lift));
    }
    // FemtoVG multiplies a texture it borrows by its cover itself.
    return vec4f(c.rgb / max(c.a, 0.001), c.a);
}
