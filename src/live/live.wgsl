// The charts of `ui/chart.slint` as things made of a material: each one answers light
// and touch in its own way. gpu.rs puts two numbers in front: M, the material, and P,
// what is drawn (0 bands, 1 tiles, 2 a week). A small program for each pair is ready
// soon where one for everything would stall.
struct Uniforms {
    R: vec4f,            // the picture without its margin, in logical pixels
    D: vec4f,            // pixel ratio, seconds, 1 for dark, margin
    N: vec4f,            // how many boxes and bands
    U: vec4f,            // pointer: x, y, how much it is there, how much it pushes
    X: array<vec4f, 5>,  // touches: x, y, seconds ago, strength
    G: vec4f,            // where the week is
    C: array<vec4f, 3>,  // strong, middle and pale tone
}
@group(0) @binding(0) var<uniform> u: Uniforms;
@group(0) @binding(1) var S: texture_2d<f32>;  // rows: 0-2 boxes, 3-4 hours, 5 and on bands

const LIGHT = vec2f(-0.6, -0.8);
// Taken off a box of wool, so that one whole stitch of ground stays beside it.
const STITCH = vec4f(2.6, 1.7, -5.2, -3.4);

@vertex
fn corner_at(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.0, 1.0);
}

// As smoothstep, which must not run downwards in WGSL.
fn ramp(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}
fn h2(at: vec2f) -> f32 {
    var p = fract(at * vec2f(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x * 7.31 + p.y * 3.17);
}
fn vn(p: vec2f) -> f32 {
    let i = floor(p);
    var f = p - i;
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(h2(i), h2(i + vec2f(1.0, 0.0)), f.x), mix(h2(i + vec2f(0.0, 1.0)), h2(i + 1.0), f.x), f.y);
}
fn fbm(at: vec2f) -> f32 {
    var p = at;
    var a = 0.5;
    var s = 0.0;
    for (var i = 0; i < 4; i++) {
        s += a * vn(p);
        p = p * 2.03 + 17.1;
        a *= 0.5;
    }
    return s / 0.9375;
}
fn bell(x: f32) -> f32 { return exp(-x * x); }
fn dot2(v: vec2f) -> f32 { return dot(v, v); }
fn cell(i: i32, row: i32) -> vec4f { return textureLoad(S, vec2i(i, row), 0); }
fn tone(t: f32) -> vec3f {
    if (t < 0.5) { return mix(u.C[0].rgb, u.C[1].rgb, t * 2.0); }
    return mix(u.C[1].rgb, u.C[2].rgb, min(t, 1.0) * 2.0 - 1.0);
}
// Colours are kept multiplied by their cover, so the window shows through.
fn over(c: ptr<function, vec4f>, v: vec3f, a: f32) { *c = mix(*c, vec4f(v, 1.0), saturate(a)); }

// One piece of the material under this pixel.
struct Piece {
    d: f32,     // how far inside its edge
    n: vec2f,   // the way out
    tone: f32,  // 0 strong to 1 pale, 2 bare
    on: f32,    // 0 its own tone to 1 the strong one
    lift: f32,  // up from the ground
    seed: f32,
    q: vec2f,   // place along its grain
    deep: f32,  // half of how thick it is
}

// What glass bends: the ground of a glass window.
fn behind(p: vec2f) -> vec3f {
    let dark = u.D.z;
    let y = p.y / u.R.y;
    let a = u.R.x / u.R.y;
    let q = p / u.R.y - vec2f(a * 0.78, 0.30);
    let r = p / u.R.y - vec2f(a * 0.22, 0.86);
    var c = mix(mix(vec3f(0.93, 0.955, 1.0), vec3f(0.94, 0.905, 0.985), y), mix(vec3f(0.02, 0.03, 0.095), vec3f(0.06, 0.04, 0.19), y), dark);
    c = mix(c, mix(vec3f(0.70, 0.88, 1.0), vec3f(0.05, 0.20, 0.62), dark), exp(-dot2(q) * 3.2) * 0.75);
    return mix(c, mix(vec3f(0.86, 0.78, 1.0), vec3f(0.24, 0.10, 0.52), dark), exp(-dot2(r) * 3.0) * 0.75);
}
fn fibre(p: vec2f) -> f32 {
    let a = vn(vec2f(p.x * 0.018 + p.y * 0.05, p.y * 0.62 - p.x * 0.11));
    let b = vn(vec2f(p.x * 0.55 + p.y * 0.16, p.y * 0.02 + 7.0));
    return ramp(0.74, 0.95, a) + 0.7 * ramp(0.80, 0.97, b);
}
// Crushed eggshell with lacquer in the cracks.
fn shell(p: vec2f, size: f32, egg: vec3f, crack: vec3f, k: f32) -> vec3f {
    let q = p / size;
    let i = floor(q);
    let f = q - i;
    var id = i;
    var a = 9.0;
    var b = 9.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let g = vec2f(f32(x), f32(y));
            let d = dot2(g + vec2f(h2(i + g), h2(i + g + 57.3)) * 0.86 + 0.07 - f);
            if (d < a) {
                b = a;
                a = d;
                id = i + g;
            } else if (d < b) {
                b = d;
            }
        }
    }
    return mix(egg * (0.985 + 0.03 * h2(id + 9.0)), crack, (1.0 - ramp(0.03, 0.11, sqrt(b) - sqrt(a))) * k);
}
// Gold leaf in squares that overlap, worn through in places. Metal answers the eye.
fn leaf(p: vec2f, seed: f32, under: vec3f) -> vec3f {
    let q = p / 34.0 + seed;
    let f = fract(q);
    let e = p - u.U.xy;
    var c = vec3f(0.885, 0.655, 0.270) * (0.93 + 0.13 * h2(floor(q)));
    c *= 1.0 + (vn(p * vec2f(0.05, 0.5) + seed) - 0.5) * 0.10;
    c = mix(c, vec3f(1.0, 0.83, 0.46), ramp(0.055, 0.0, min(f.x, f.y)) * 0.55);
    c = mix(c, under, ramp(0.70, 0.78, fbm(p * 0.055 + seed * 3.0) + 0.10 * vn(p * 0.9)) * 0.55);
    c *= 1.0 + u.U.z * 0.26 * exp(-dot2(e) / 22000.0);
    return c + u.U.z * 0.10 * exp(-dot2(e) / 2600.0);
}
// The light of coal by its heat, in the steps of its own flame. By day it is a tint.
fn fire(heat: f32) -> vec3f {
    let t = saturate(heat);
    if (t < 0.34) { return u.C[2].rgb * t / 0.34; }
    if (t < 0.56) { return mix(u.C[2].rgb, u.C[1].rgb, (t - 0.34) / 0.22); }
    if (t < 0.8) { return mix(u.C[1].rgb, u.C[0].rgb, (t - 0.56) / 0.24); }
    return mix(u.C[0].rgb, vec3f(1.0), (t - 0.8) * 2.0);
}

// How far a colour has run from where it was touched.
fn run(p: vec2f, start: vec2f, k: f32, size: f32) -> f32 {
    if (k <= 0.0) { return 0.0; }
    if (k >= 1.0) { return 1.0; }
    if (M == 2) { return ramp(0.25, 0.6, k); }  // a stamp comes down all at once
    let r = k * (size + 40.0) - 20.0;
    var soft = 7.0;
    var ragged = 0.0;
    if (M == 0) {
        soft = 16.0;
    } else if (M == 1) {
        soft = 46.0;
    } else if (M == 3) {
        ragged = (fbm(p * 0.045) - 0.5) * 70.0 + (vn(p * 0.35) - 0.5) * 8.0;
    } else if (M == 5) {
        soft = 26.0;
        ragged = (fbm(p * 0.03) - 0.5) * 90.0;
    } else if (M == 6) {
        soft = 60.0;  // heat has no front
    }
    return ramp(soft, -soft, length(p - start) - r + ragged);
}

// What every material asks about a piece first.
struct Asked {
    px: f32,
    dark: f32,
    bare: f32,
    t: f32,
    pigment: f32,
    lit: f32,
    eye: vec2f,
}

fn porcelain(c: ptr<function, vec4f>, p: vec2f, s: Piece, a: Asked) {
    let d = s.d;
    let dark = a.dark;
    let up = 2.5 + s.lift * 5.0;
    let cov = ramp(-a.px, a.px, d);
    let shade = ramp(-up * 3.2, up, d + dot(s.n, vec2f(0.35, 0.95)) * up * 1.2) * (1.0 - cov);
    over(c, mix(vec3f(0.10, 0.19, 0.44), vec3f(0.0, 0.0, 0.03), dark), shade * mix(0.24, 0.55, dark) * (0.5 + s.lift * 0.5));
    if (cov <= 0.0) { return; }
    let body = mix(vec3f(0.982, 0.989, 1.0), vec3f(0.085, 0.115, 0.215), dark);
    let cobalt = tone(a.t);
    // The brush under the glaze: denser where it went slowly, darker where it stopped.
    let brush = 0.80 + 0.34 * fbm(vec2f(s.q.x * 0.010, s.q.y * 0.10) + s.seed) + 0.10 * (fbm(p * 0.02 + s.seed) - 0.5);
    var v = mix(body, cobalt, saturate(brush));
    v = mix(v, cobalt * mix(0.72, 1.18, dark), ramp(2.0, 3.0, d) * ramp(6.5, 3.6, d) * 0.75);
    let thick = ramp(5.0, 9.0, s.deep);
    v = mix(body, v, a.pigment * mix(1.0, ramp(1.4, 2.8, d + (vn(p * 0.25) - 0.5) * 0.9), thick));
    let wide = min(11.0, s.deep * 0.55);
    let rim = 1.0 - ramp(0.0, wide, d);
    v += rim * rim * max(a.lit, 0.0) * mix(0.20, 0.16, dark);
    v = mix(v, v * mix(vec3f(0.66, 0.78, 0.98), vec3f(0.4, 0.5, 0.8), dark), rim * max(-a.lit, 0.0) * 0.55);
    // The window of the room in the glaze; it moves as the eye moves.
    v += bell((d - wide * 0.42) / max(0.7, wide * 0.13)) * ramp(0.35, 0.95, a.lit) * mix(0.75, 0.42, dark);
    let across = dot(a.eye, vec2f(0.8, 0.6));
    v += exp(-across * across / 900.0) * exp(-dot2(a.eye) / 26000.0) * u.U.z * mix(0.16, 0.11, dark) * (1.0 + u.U.w);
    for (var i = 0; i < 5; i++) {
        let x = u.X[i];
        v += x.w * exp(-dot2(p - x.xy) / 500.0) * exp(-x.z * 9.0) * 0.5;
    }
    over(c, saturate(v), cov);
}

fn glass(c: ptr<function, vec4f>, p: vec2f, s: Piece, a: Asked) {
    let d = s.d;
    let dark = a.dark;
    let up = 3.0 + s.lift * 6.0;
    let cov = ramp(-a.px, a.px, d);
    let tint = tone(a.t);
    let shade = ramp(-up * 3.5, up, d + dot(s.n, vec2f(0.35, 0.95)) * up * 1.4) * (1.0 - cov);
    over(c, mix(mix(vec3f(0.25, 0.33, 0.62), tint, 0.45 * a.pigment), vec3f(0.0, 0.0, 0.04), dark * 0.8), shade * mix(0.20, 0.45, dark));
    if (cov <= 0.0) { return; }
    let wide = min(16.0, s.deep * 0.6);
    let edge = 1.0 - saturate(d / wide);
    let slope = edge * edge;
    var ripple = 0.0;
    for (var i = 0; i < 5; i++) {
        let x = u.X[i];
        let r = length(p - x.xy) - x.z * 620.0;
        ripple += x.w * exp(-r * r / 700.0) * exp(-x.z * 2.6);
    }
    let bend = s.n * (slope * 30.0) + ripple * 10.0;
    var back = vec3f(behind(p - bend * 1.5).r, behind(p - bend * 2.0).g, behind(p - bend * 2.6).b);
    let was = *c;
    back = mix(mix(back, was.rgb / max(was.a, 0.001), was.a), back, 0.35 + 0.65 * slope);
    var v = mix(back * mix(1.02, 1.25, dark) + mix(0.02, 0.035, dark), mix(back * tint * 1.05, tint, mix(0.62, 0.90, dark * (1.0 - a.t))) + 0.03, mix(0.92, 0.50, a.t) * a.pigment);
    v = mix(v, v * mix(0.86, 0.8, dark), bell((d - wide * 0.8) / (wide * 0.35)) * 0.35);
    let hues = 0.5 + 0.5 * cos(6.2832 * (p.x * 0.0016 + p.y * 0.0022 + vec3f(0.0, 0.33, 0.67)));
    let rim = exp(-d * d / 1.6) * (0.30 + 0.80 * pow(abs(a.lit), 1.4)) + exp(-(d - 2.5) * (d - 2.5) / 5.0) * 0.30 * max(a.lit, 0.0);
    v += rim * mix(vec3f(1.0), hues * 1.5, 0.22) * mix(0.75, 0.70, dark);
    v += slope * max(-a.lit, 0.0) * tint * 0.22;
    // Light goes in where it is touched and runs to the edge.
    let near = exp(-dot2(a.eye) / 9000.0) * u.U.z;
    v += near * mix(0.10, 0.16, dark) * (1.0 + u.U.w * 1.6) + near * rim * 0.5;
    v += ripple * mix(vec3f(0.55), hues, 0.35) * 0.55;
    over(c, saturate(v), cov);
}

fn paper(c: ptr<function, vec4f>, p: vec2f, s: Piece, a: Asked) {
    let d = s.d;
    let dark = a.dark;
    // Pressed paper gives way under the finger.
    let dent = u.U.w * exp(-dot2(a.eye) / 2600.0);
    let up = 1.6 + s.lift * 8.0;
    let cov = ramp(-a.px, a.px, d + (vn(p * 0.8 + s.seed) - 0.5) * 0.7);
    let shade = ramp(-up * 1.7, up * 0.6, d + dot(s.n, vec2f(0.55, 0.83)) * up * 1.15) * (1.0 - cov);
    over(c, mix(vec3f(0.32, 0.13, 0.05), vec3f(0.02, 0.005, 0.0), dark), shade * mix(0.42, 0.65, dark) * (1.0 - 0.35 * s.lift));
    if (cov <= 0.0) { return; }
    let sheet = mix(vec3f(0.996, 0.965, 0.905), vec3f(0.235, 0.115, 0.060), dark);
    var v = mix(sheet, tone(a.t), a.pigment);
    // A stamp leaves its ink unevenly.
    let dry = s.on * ramp(0.62, 0.80, vn(p * 0.30 + s.seed) * 0.6 + vn(p * 1.1) * 0.4);
    v = mix(v, mix(sheet, v, 0.55), dry * 0.32);
    v *= 1.0 + (fbm(p * 0.03 + s.seed * 3.0) - 0.5) * 0.10 + (h2(floor(p * u.D.x)) - 0.5) * 0.03;
    v = mix(v, mix(v * 0.80 + 0.10, v * 1.35, dark), fibre(p + s.seed * 40.0) * 0.26);
    // A lamp behind the sheet at night.
    v *= mix(1.0, 0.86 + 0.40 * ramp(-0.1, 1.1, p.y / u.R.y) * (0.7 + 0.6 * a.t), dark);
    v += ramp(2.2, 0.6, d) * (a.lit * 0.10 + 0.03);
    v = v * (1.0 - dent * 0.16) + dent * 0.10 * dot(normalize(a.eye + 0.01), LIGHT);
    over(c, saturate(v), cov);
}

fn ink(c: ptr<function, vec4f>, p: vec2f, s: Piece, a: Asked) {
    let d = s.d;
    let thick = ramp(4.0, 16.0, s.deep);
    let wander = (fbm(p * 0.055 + s.seed * 5.0) - 0.5) * mix(2.2, 9.0, thick) + (vn(p * 0.5) - 0.5) * mix(1.0, 2.6, thick);
    let e = d + wander - mix(0.0, 1.5, thick);
    let cov = ramp(-1.2, mix(1.0, 3.2, thick), e);
    var wet = (0.80 + 0.42 * (fbm(p * vec2f(0.013, 0.016) + s.seed) - 0.25)) * a.pigment;
    wet *= mix(1.0, 0.72 + 0.5 * vn(vec2f(s.q.x * 0.012, s.q.y * 0.55) + s.seed * 9.0), 0.55);
    wet += bell((e - 2.5) / 2.6) * 0.16 * a.pigment * thick;
    // A wet spot runs out from the touch, slower and slower, and dries.
    for (var i = 0; i < 5; i++) {
        let x = u.X[i];
        let r = sqrt(max(x.z, 0.0)) * 46.0 + (fbm(p * 0.05 + f32(i)) - 0.5) * 44.0;
        wet += x.w * a.pigment * ramp(12.0, -10.0, length(p - x.xy) - r) * 0.42 * exp(-x.z * 0.55);
    }
    let v = mix(tone(a.t), u.C[0].rgb, clamp(wet - 1.0, 0.0, 0.45));
    over(c, v, cov * saturate(wet));
    var line = bell((d - 2.0 + wander * 0.25) / mix(0.8, 1.1, vn(p * 0.03 + s.seed)));
    line *= 0.35 + 0.65 * ramp(0.25, 0.6, vn(vec2f(p.x * 0.05 + p.y * 0.05, s.seed * 7.0)));
    over(c, mix(vec3f(0.10), vec3f(0.85), a.dark), line * a.bare * (1.0 - s.on) * 0.62);
}

fn lacquer(c: ptr<function, vec4f>, p: vec2f, s: Piece, a: Asked) {
    let d = s.d;
    let dark = a.dark;
    let t = a.t;
    let up = 2.6 + s.lift * 5.0;
    let cov = ramp(-a.px, a.px, d);
    let shade = ramp(-up * 3.0, up, d + dot(s.n, vec2f(0.35, 0.95)) * up * 1.25) * (1.0 - cov);
    over(c, mix(vec3f(0.23, 0.10, 0.05), vec3f(0.0), dark), shade * mix(0.30, 0.65, dark));
    if (cov <= 0.0) { return; }
    // The coats lie deeper than the surface: they shift against it as the eye moves.
    let z = p + (u.U.xy - u.R.xy * 0.5) * u.U.z * 0.012;
    let m = fbm(z * 0.018 + s.seed);
    let red = mix(vec3f(0.420, 0.040, 0.028), vec3f(0.735, 0.120, 0.070), ramp(0.25, 0.75, m));
    let brown = mix(vec3f(0.125, 0.045, 0.024), vec3f(0.330, 0.130, 0.058), ramp(0.2, 0.8, m));
    // Small pieces carry whole leaf: a tear would eat the words on them.
    let worn = mix(vec3f(0.885, 0.655, 0.27), mix(vec3f(0.70, 0.22, 0.09), red, dark * 0.6), ramp(26.0, 48.0, s.deep));
    let gold = leaf(z, s.seed, worn);
    var v: vec3f;
    if (dark < 0.5) {
        let egg = shell(z + s.seed * 40.0, 13.0, vec3f(0.950, 0.835, 0.630), vec3f(0.45, 0.24, 0.12), 0.42);
        v = select(mix(gold, egg, ramp(0.62, 0.93, t)), mix(red, gold, ramp(0.0, 0.5, t)), t < 0.5);
    } else {
        v = select(mix(red * 0.86, brown * 0.86, ramp(0.62, 0.93, t)), mix(gold, red * 0.86, ramp(0.0, 0.5, t)), t < 0.5);
    }
    v = mix(mix(vec3f(0.985, 0.945, 0.865), vec3f(0.092, 0.050, 0.036), dark), v, a.pigment);
    // While it is ground, the coats between show as rings.
    v = mix(v, select(vec3f(0.93, 0.70, 0.30), vec3f(0.30, 0.10, 0.045), s.on < 0.5), s.on * (1.0 - s.on) * 3.2);
    // The ground edge shows every coat: black, red, gold.
    let thick = ramp(4.0, 8.0, s.deep);
    var rim = vec3f(0.90, 0.68, 0.31);
    if (d < 1.3) {
        rim = mix(vec3f(0.10, 0.035, 0.022), vec3f(0.020, 0.012, 0.010), dark);
    } else if (d < 2.3) {
        rim = vec3f(0.66, 0.13, 0.065);
    }
    v = mix(v, rim, thick * (1.0 - ramp(3.0, 3.5, d)) * mix(0.92, 0.80, dark) * mix(1.0, 0.75, a.bare * (1.0 - s.on)));
    // The clear top coat: a sharp light along the edge, a broad one where the eye is.
    v += bell((d - 4.6) / 1.1) * ramp(0.3, 0.95, a.lit) * mix(0.34, 0.22, dark) * thick;
    let across = dot(a.eye, vec2f(0.62, 0.78));
    v += exp(-across * across / 2600.0) * exp(-dot2(a.eye) / 42000.0) * u.U.z * mix(0.085, 0.060, dark) * (1.0 + 0.6 * u.U.w);
    for (var i = 0; i < 5; i++) {
        let x = u.X[i];
        v += x.w * exp(-dot2(p - x.xy) / 2200.0) * exp(-x.z * 3.0) * vec3f(0.20, 0.13, 0.05);
    }
    over(c, saturate(v), cov);
}

fn cinder(c: ptr<function, vec4f>, p: vec2f, s: Piece, a: Asked) {
    let d = s.d;
    let dark = a.dark;
    // Coal takes light in: no rim, no gloss. What it means is how hot it is.
    let cov = ramp(-a.px, a.px, d);
    let up = 2.0 + s.lift * 5.0;
    let shade = ramp(-up * 3.0, up, d + dot(s.n, vec2f(0.35, 0.95)) * up * 1.2) * (1.0 - cov);
    over(c, mix(vec3f(0.17, 0.10, 0.06), vec3f(0.0), dark), shade * mix(0.22, 0.60, dark));
    // What burns warms the ash around it.
    over(c, mix(u.C[1].rgb, u.C[2].rgb, dark), exp(-max(-d, 0.0) / (6.0 + 8.0 * s.lift)) * (1.0 - cov) * (1.0 - a.t) * a.pigment * mix(0.10, 0.45, dark));
    if (cov <= 0.0) { return; }
    let grain = vn(p * 1.7) * 0.6 + vn(p * 0.6) * 0.4 - 0.5;
    var ash = mix(vec3f(0.985, 0.976, 0.965), vec3f(0.075, 0.067, 0.064), dark) + grain * 0.012;
    ash += dark * ramp(2.4, 0.6, d) * max(-s.n.y, 0.0) * 0.05;
    // Even right through, a shade cooler at the edge, where air takes the heat.
    let own = tone(a.t) * (1.0 - 0.13 * ramp(5.0, 0.0, d));
    var v = mix(ash, own, a.pigment);
    // A hand and a touch leave one smooth field of warmth.
    var wake = u.U.z * exp(-dot2(a.eye) / 3600.0) * (0.55 + 0.45 * u.U.w);
    for (var i = 0; i < 5; i++) {
        let x = u.X[i];
        wake += x.w * exp(-dot2(p - x.xy) / (1200.0 + 5200.0 * min(x.z, 1.0))) * exp(-x.z * 1.7) * 0.7;
    }
    wake = min(wake, 1.0);
    let warm = mix(v * mix(vec3f(1.0), u.C[1].rgb * 0.55 + 0.52, 0.62 * wake), v + fire(wake * 0.50) * (1.0 - 0.75 * a.pigment * (1.0 - a.t)), dark);
    v = mix(warm, warm * mix(0.93, 1.10, dark), wake * a.pigment);
    over(c, saturate(v), cov);
}

fn lay(c: ptr<function, vec4f>, p: vec2f, s: Piece) {
    var a: Asked;
    a.px = 1.0 / u.D.x;
    a.dark = u.D.z;
    a.bare = step(1.5, s.tone);
    a.t = mix(min(s.tone, 1.0), 0.0, s.on);
    a.pigment = 1.0 - a.bare * (1.0 - s.on);
    a.lit = dot(s.n, LIGHT);
    a.eye = p - u.U.xy;
    if (M == 0) {
        porcelain(c, p, s, a);
    } else if (M == 1) {
        glass(c, p, s, a);
    } else if (M == 2) {
        paper(c, p, s, a);
    } else if (M == 3) {
        ink(c, p, s, a);
    } else if (M == 5) {
        lacquer(c, p, s, a);
    } else if (M == 6) {
        cinder(c, p, s, a);
    } else {
        over(c, mix(mix(vec3f(0.930, 0.950, 0.935), vec3f(0.080, 0.165, 0.140), a.dark), tone(a.t), a.pigment), step(0.5, s.d));
    }
}

// A rounded box: the way out, and how far inside.
fn inside(p: vec2f, r: vec4f, bow: f32) -> vec3f {
    let h = r.zw * 0.5;
    let c = p - r.xy - h;
    let q = abs(c) - h + bow;
    let g = sign(c);
    if (q.x > 0.0 && q.y > 0.0) {
        let l = length(q);
        return vec3f(q / max(l, 1e-4) * g, bow - l);
    }
    if (q.x > q.y) { return vec3f(g.x, 0.0, bow - q.x); }
    return vec3f(0.0, g.y, bow - q.y);
}
fn corner(r: f32) -> f32 {
    if (M == 1) { return r * 1.15; }
    if (M == 2) { return min(r, 2.5); }
    if (M == 4) { return 0.0; }
    if (M == 5 || M == 6) { return min(r, 7.0); }
    return r;
}

fn bands(c: ptr<function, vec4f>, p: vec2f) {
    if (p.x < 0.0 || p.x > u.R.x || p.y > u.R.y) { return; }
    let x = p.x / u.R.x * 255.0;
    let w = u.R.x / 255.0;
    let i = min(i32(x), 254);
    let f = x - f32(i);
    for (var b = i32(u.N.y) - 1; b >= 0; b--) {
        let a = cell(i, 5 + b);
        let e = cell(i + 1, 5 + b);
        let top = mix(a.x, e.x, f);
        let foot = mix(a.y, e.y, f);
        let k = (e.x - a.x) / w;
        let co = 1.0 / sqrt(1.0 + k * k);
        if (foot - top < 0.4) { continue; }
        var s: Piece;
        s.d = (p.y - top) * co;
        s.n = vec2f(k, -1.0) * co;
        // Paper and wool reach behind the band in front; the others stop there.
        let to_foot = (foot - p.y) * co;
        if (M != 2 && M != 4 && b > 0 && to_foot < s.d) {
            s.d = to_foot;
            s.n = -s.n;
        }
        if (M == 1) { s.d -= 0.8; }
        s.tone = a.z;
        s.on = 0.0;
        s.lift = a.w;
        s.seed = f32(b) * 3.7;
        s.q = vec2f(p.x, p.y - top);
        s.deep = min(40.0, foot - top);
        lay(c, p, s);
    }
}

// How large a stitch is. A week is worked in a finer wool, a whole number to an hour.
fn stitch() -> vec2f {
    if (P != 2) { return vec2f(9.0, 7.2); }
    let hour = u.G.zw / vec2f(24.0, 7.0);
    let x = hour.x / max(3.0, round(hour.x / 6.5));
    return vec2f(x, hour.y / max(3.0, round(hour.y / (x * 0.8))));
}

fn week(c: ptr<function, vec4f>, p: vec2f) {
    let hour = u.G.zw / vec2f(24.0, 7.0);
    let here = vec2i(floor((p - u.G.xy) / hour));
    for (var oy = -1; oy <= 0; oy++) {
        for (var ox = -1; ox <= 0; ox++) {
            let k = here + vec2i(ox, oy);
            if (k.x < 0 || k.y < 0 || k.x > 23 || k.y > 6) { continue; }
            let i = k.y * 24 + k.x;
            let a = cell(i, 3);
            let b = cell(i, 4);
            var r = vec4f(u.G.xy + vec2f(k) * hour, hour - 3.0);
            if (M == 4) { r = vec4f(r.xy + (stitch() - 3.0) * 0.5, hour - stitch()); }
            let e = inside(p, r, corner(min(8.0, r.z * 0.24)));
            var s: Piece;
            s.d = e.z;
            s.n = e.xy;
            s.seed = f32(i) * 1.37;
            s.q = vec2f(p.x * 0.970 + p.y * 0.243, p.y * 0.970 - p.x * 0.243);
            s.deep = min(r.z, r.w) * 0.5;
            s.lift = b.z;
            s.on = 0.0;
            let f = run(p, b.xy, a.z, length(hour) * 0.9);
            s.tone = select(a.x, a.y, f >= 1.0);
            var was = *c;
            lay(c, p, s);
            if (f > 0.0 && f < 1.0) {
                s.tone = a.y;
                lay(&was, p, s);
                *c = mix(*c, was, f);
            }
        }
    }
}

fn boxes(c: ptr<function, vec4f>, p: vec2f) {
    for (var i = 0; i < i32(u.N.x); i++) {
        var r = cell(i, 0);
        if (p.x < r.x - 40.0 || p.y < r.y - 40.0 || p.x > r.x + r.z + 40.0 || p.y > r.y + r.w + 46.0) { continue; }
        let a = cell(i, 1);
        let b = cell(i, 2);
        if (M == 0 || M == 4) { r.y += max(-a.w, 0.0) * 1.5; }
        if (M == 4) { r += STITCH; }
        let e = inside(p, r, corner(b.w));
        var s: Piece;
        s.d = e.z;
        s.n = e.xy;
        s.tone = a.x;
        s.lift = a.w;
        s.seed = a.z;
        s.q = vec2f(p.x * 0.984 - p.y * 0.177, p.y * 0.984 + p.x * 0.177);
        s.deep = min(min(r.z, r.w) * 0.5, 30.0);
        s.on = run(p, r.xy + b.xy, a.y, length(r.zw));
        if (M != 2) {
            lay(c, p, s);
            continue;
        }
        // A chosen sheet has its corner folded.
        let fold = min(26.0, min(r.z, r.w) * 0.34) * ramp(0.3, 1.0, a.y) * step(60.0, r.z) * b.z;
        let away = vec2f(r.x + r.z - p.x, p.y - r.y);
        let cut = (away.x + away.y - fold) * 0.7071;
        if (fold > 0.0 && cut < s.d) {
            s.d = cut;
            s.n = vec2f(0.7071, -0.7071);
        }
        lay(c, p, s);
        if (fold > 0.0) {
            let flap = min(min(fold - away.x, fold - away.y), cut);
            if (flap < 0.0) {
                let shade = 0.28 * ramp(7.0, 0.0, length(max(away - fold, vec2f(0.0)))) * step(0.0, cut) * step(0.0, s.d);
                *c = vec4f((*c).rgb * (1.0 - shade), (*c).a);
            }
            over(c, mix(vec3f(0.96, 0.80, 0.68), vec3f(0.62, 0.30, 0.14), u.D.z) * (1.0 - 0.24 * flap / fold), ramp(-0.5, 0.5, flap));
        }
    }
}

fn scene(p: vec2f) -> vec4f {
    var c = vec4f(0.0);
    if (P == 0) { bands(&c, p); }
    if (P == 2) { week(&c, p); }
    boxes(&c, p);
    return c;
}

// FemtoVG multiplies a texture it borrows by its cover itself.
fn apart(c: vec4f) -> vec4f { return vec4f(c.rgb / max(c.a, 0.001), c.a); }

@fragment
fn paint(@builtin(position) at: vec4f) -> @location(0) vec4f {
    let p = at.xy / u.D.x - u.D.w;
    if (M != 4) { return apart(scene(p)); }
    // Knitted: the picture is worked stitch by stitch, in the stitches of wool.rs.
    let size = stitch();
    var first = vec2f(0.0);
    if (P == 2) { first = u.G.xy + (size - 3.0) * 0.5; }
    let q = (p - first) / size;
    let column = floor(q.x);
    let across = q.x - column - 0.5;
    let side = sign(across);
    let up = q.y + abs(across) * 1.35;
    let row = floor(up);
    let along = up - row - 0.5;
    let w = (abs(across) - 0.25) / 0.25;
    var middle = first + (vec2f(column, row) + vec2f(0.5, 0.16)) * size;
    // Stitches move aside for a finger and close again.
    for (var k = 0; k < 5; k++) {
        let x = u.X[k];
        let e = middle - x.xy;
        let n = length(e) + 0.1;
        middle -= e / n * x.w * 7.0 * exp(-n * n / 1800.0) * exp(-x.z * 7.0);
    }
    let o = scene(middle);
    let twice = along * along * 4.0;
    let bow = sqrt(max(0.0, 1.0 - w * w)) * (1.0 - twice * twice * 0.45);
    let ply = sin((along * 1.6 + w * 0.42 * side) * 6.2832);
    let light = 0.72 + 0.34 * bow - 0.09 * w * side - 0.10 * along + 0.035 * ply * bow;
    let dent = u.U.w * exp(-dot2(p - u.U.xy) / 1800.0);
    let rgb = o.rgb * (1.0 + (light - 0.96) * mix(0.85, 1.0, u.D.z) + (h2(vec2f(column, row)) - 0.5) * 0.05) * (1.0 - dent * 0.18);
    return apart(vec4f(min(rgb, vec3f(o.a)), o.a));
}
