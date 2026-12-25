// What glass and paper share. The numbers follow `material.rs` line by line, so a surface
// from the card and one from the CPU are the same; `tests` in `mod.rs` compares them.
// S is the stage: 0 the ground, 1 makes room for what glass bends, 2 puts it there, 3 the
// surfaces themselves.
struct Window {
    size: vec2f,  // physical pixels
    scale: f32,
    dark: f32,
    clear: f32,   // the ground lets the desktop through
    cover: f32,   // how much of it the ground hides
    veil: f32,    // and a card on it
    spare: f32,
}
struct Item {
    at: vec2f,
    size: vec2f,
    radius: f32,
    on: f32,
    press: f32,
    glow: f32,
    touch: vec2f,
    part: u32,
    seed: u32,
    fill: vec3f,
    alpha: f32,
}
@group(0) @binding(0) var<uniform> w: Window;
@group(0) @binding(1) var<storage, read> items: array<Item>;

const PAD = 24.0;
const KEY = 0u;
const CARD = 1u;
const WELL = 2u;
const FRAME = 4u;

struct Seen {
    @builtin(position) at: vec4f,
    @location(0) @interpolate(flat) i: u32,
}
@vertex
fn corner_at(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> Seen {
    let c = vec2f(f32(v == 1u || v == 2u || v == 4u), f32(v == 2u || v == 4u || v == 5u));
    if (S == 0u) { return Seen(vec4f(c * 2.0 - 1.0, 0.0, 1.0), 0u); }
    let q = items[i];
    // Only the round shoulder of a key or a card bends light, and nothing outside of it.
    let bends = q.part == KEY || q.part == CARD;
    let room = select(PAD, 0.0, S < 3u);
    var p = (q.at + mix(vec2f(-room), q.size + room, c)) * w.scale / w.size;
    if (S < 3u && !bends) { p = vec2f(0.0); }
    return Seen(vec4f(p.x * 2.0 - 1.0, 1.0 - p.y * 2.0, 0.0, 1.0), i);
}

fn sm(a: f32, b: f32, x: f32) -> f32 {
    let t = saturate((x - a) / (b - a));
    return t * t * (3.0 - 2.0 * t);
}
fn hash(x: i32, y: i32, s: u32) -> f32 {
    var h = (bitcast<u32>(x) * 0x27d4eb2du) ^ (bitcast<u32>(y) * 0x165667b1u) ^ (s * 0x9e3779b9u);
    h ^= h >> 15u;
    h *= 0x85ebca6bu;
    h ^= h >> 13u;
    h *= 0xc2b2ae35u;
    h ^= h >> 16u;
    return f32(h) / 4294967295.0;
}
fn noise(p: vec2f, s: u32) -> f32 {
    let c = floor(p);
    let i = vec2i(c);
    let f = p - c;
    let k = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash(i.x, i.y, s), hash(i.x + 1, i.y, s), k.x), mix(hash(i.x, i.y + 1, s), hash(i.x + 1, i.y + 1, s), k.x), k.y);
}
fn fbm(p: vec2f, s: u32) -> f32 {
    return (0.5 * noise(p, s) + 0.25 * noise(p * 2.03, s + 1u) + 0.125 * noise(p * 4.1209, s + 2u) + 0.0625 * noise(p * 8.365427, s + 3u)) / 0.9375;
}
// Distance to the rounded box, negative inside.
fn away(p: vec2f, size: vec2f, r: f32) -> f32 {
    let q = abs(p - size / 2.0) - size / 2.0 + r;
    return length(max(q, vec2f(0.0))) + min(max(q.x, q.y), 0.0) - r;
}
fn shade(d: f32, blur: f32) -> f32 {
    return 1.0 - sm(-blur, blur, d);
}
fn cov(d: f32) -> f32 {
    return saturate(0.5 - d * w.scale);
}
// `c` over `p`; the colours of `p` are multiplied by their cover.
fn over(p: vec4f, c: vec3f, a: f32) -> vec4f {
    let k = saturate(a);
    return vec4f(c * k, k) + p * (1.0 - k);
}
fn light(p: vec4f, c: vec3f, a: f32) -> vec4f {
    let most = max(max(c.r, c.g), c.b);
    if (most <= 0.004 || a <= 0.0) { return p; }
    return over(p, mix(c / most, vec3f(1.0), 0.22), a * most);
}
fn pow5(x: f32) -> f32 {
    return x * x * x * x * x;
}
// The shadow around a floating panel, the same in both.
fn frame(q: Item, p: vec2f, d: f32) -> vec4f {
    let out = 1.0 - cov(d);
    let c = vec3f(0.03, 0.04, 0.08);
    let s = select(vec2f(0.42, 0.26), vec2f(0.80, 0.60), w.dark > 0.5);
    let far = over(vec4f(0.0), c, out * shade(away(p - vec2f(0.0, 5.0), q.size, q.radius), 17.0) * s.x);
    return over(far, c, out * shade(away(p - vec2f(0.0, 1.0), q.size, q.radius), 3.0) * s.y);
}
// Which way is out.
fn slope_of(q: Item, p: vec2f) -> vec2f {
    let e = vec2f(0.5, 0.0);
    return vec2f(away(p + e.xy, q.size, q.radius) - away(p - e.xy, q.size, q.radius), away(p + e.yx, q.size, q.radius) - away(p - e.yx, q.size, q.radius));
}

@fragment
fn paint(in: Seen) -> @location(0) vec4f {
    if (S == 0u) { return ground(in.at.xy); }
    let q = items[in.i];
    let p = in.at.xy / w.scale - q.at;
    let d = away(p, q.size, q.radius);
    if (d > PAD) { return vec4f(0.0); }
    if (S < 3u) { return through(q, p, d, in.at.xy) * q.alpha; }
    if (q.part == FRAME) { return frame(q, p, d) * q.alpha; }
    return surface(q, p, d) * q.alpha;
}
