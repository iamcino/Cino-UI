// What lies under the pieces drawn now.
@group(0) @binding(2) var B: texture_2d<f32>;
@group(0) @binding(3) var linear: sampler;

fn ground(at: vec2f) -> vec4f {
    let dark = w.dark > 0.5;
    if (w.clear > 0.5) {
        // A thin veil, and light that falls in from above on the left.
        let veil = select(vec3f(0.9719, 0.9810, 0.9972), vec3f(0.0393, 0.0594, 0.1034), dark);
        let along = vec2f(0.42262, 0.90631);
        let t = dot(at - w.size / 2.0, along) / dot(w.size, along) + 0.5;
        return over(over(vec4f(0.0), veil, w.cover), vec3f(1.0), select(0.32, 0.09, dark) * saturate(1.0 - t / 0.42));
    }
    let i = at - 0.5;
    let uv = i / w.size;
    let g = hash(i32(i.x / w.scale * 2.0), i32(i.y / w.scale * 2.0), 3u) - 0.5;
    let k = ((uv.x - 0.18) * 0.8 + uv.y * 0.8 - 0.06) / 0.42;
    let sh = exp(-k * k);
    if (dark) {
        let c = mix(vec3f(0.020, 0.030, 0.095), vec3f(0.060, 0.040, 0.190), uv.y);
        return vec4f(mix(c, vec3f(0.055, 0.100, 0.290), sh * 0.6) + g * 0.006, 1.0);
    }
    let c = mix(vec3f(0.930, 0.955, 1.0), vec3f(0.940, 0.905, 0.985), uv.y);
    return vec4f(saturate(mix(c, vec3f(0.985, 0.992, 1.0), sh) + g * 0.004), 1.0);
}

// How strongly heavy crystal bends red, green and blue.
const GLASS = vec3f(1.46, 1.55, 1.68);
// How wide the round shoulder is; the middle is flat and bends nothing.
fn shoulder(q: Item) -> f32 {
    let wide = select(select(9.0, 6.0, q.size.y < 40.0), 7.0, q.part == CARD);
    return min(wide, min(q.size.x, q.size.y) * 0.42);
}
// By Snell, how far a ray of each colour is bent at a place of the shoulder.
fn bent(slope: f32) -> vec3f {
    let tilt = atan2(slope, sqrt(max(1.0 - slope * slope, 1e-4)));
    return tan(tilt - asin(sin(tilt) / GLASS));
}

// What lies behind the shoulder, bent. In the first pass only how much of it is covered.
fn through(q: Item, p: vec2f, d: f32, at: vec2f) -> vec4f {
    let b = shoulder(q);
    if (d > 1.0 || d < -b) { return vec4f(0.0); }
    let a = cov(d);
    if (S == 1u) { return vec4f(0.0, 0.0, 0.0, a); }
    let u = saturate(-d / b);
    let slope = 1.0 - u;
    let up = sqrt(max(1.0 - slope * slope, 0.0));
    // A card is a thin pane, a key a thick piece of crystal that is pushed in under a finger.
    let thick = b * select(1.35 - 0.45 * q.press, 0.8, q.part == CARD) * w.scale;
    let far = bent(slope) * (up + 0.28) * thick;
    let g = slope_of(q, p);
    let n = g / max(length(g), 1e-4);
    let red = behind(at - n * far.r);
    let green = behind(at - n * far.g);
    let blue = behind(at - n * far.b);
    let cover = green.a;
    return vec4f(min(vec3f(red.r, green.g, blue.b), vec3f(cover)), cover) * a;
}
fn behind(at: vec2f) -> vec4f {
    return textureSampleLevel(B, linear, clamp(at, vec2f(0.5), w.size - 0.5) / w.size, 0.0);
}

// Three rings side by side, one for each colour.
fn rings(x: vec3f, wide: f32) -> vec3f {
    let k = x / wide;
    return exp(-k * k);
}

fn surface(q: Item, p: vec2f, d: f32) -> vec4f {
    let dark = w.dark > 0.5;
    let a = cov(d);
    let g = slope_of(q, p);
    if (q.part == WELL) {
        let top = max(-g.y * 0.8 - g.x * 0.4, 0.0);
        let low = max(g.y * 0.8 + g.x * 0.4, 0.0);
        var c = over(vec4f(0.0), vec3f(0.04, 0.07, 0.18), a * (select(0.09, 0.30, dark) + (1.0 - sm(0.0, 6.0, -d)) * top * select(0.16, 0.35, dark)));
        c = light(c, rings(-d - vec3f(1.6, 2.5, 3.6), 1.1), a * low * low * 0.26);
        return over(c, vec3f(1.0), saturate(1.0 - abs(d + 0.4) / 0.8) * low * select(0.9, 0.35, dark));
    }
    let card = q.part == CARD;
    let small = q.size.y < 40.0;
    let on = q.on;
    let out = 1.0 - a;
    let up = 1.0 - 0.6 * q.press;
    let k = select(1.0, 0.6, small);
    let thin = min(q.size.x, q.size.y);
    let b = shoulder(q);
    let li = -(g.x * 0.57 + g.y * 0.82);  // 1 facing the lamp
    let off = max(-li, 0.0);
    let touch = length(p - q.touch);
    var c = vec4f(0.0);
    if (out > 0.0) {
        let s = select(shade(away(p - vec2f(1.5, 4.0 * up) * k, q.size, q.radius), 6.0 * k) * select(0.25, 0.36, dark),
            shade(away(p - vec2f(2.0, 8.0), q.size, q.radius), 14.0) * select(0.12, 0.26, dark), card);
        c = over(c, vec3f(0.03, 0.05, 0.14), out * s);
        if (!card && thin > 16.0) {
            let pool = shade(away(p - vec2f(q.size.x * 0.06, q.size.y * 0.80), q.size * vec2f(0.88, 0.26), q.size.y * 0.13), 9.0 * k);
            let x = (p.x / q.size.x - 0.55) / 0.36;
            c = over(c, mix(vec3f(1.0), mix(q.fill, vec3f(1.0), 0.25), on), out * pool * exp(-x * x) * mix(select(0.50, 0.12, dark), 0.75, on));
        }
    }
    if (d > 0.0) {
        let far = select(k * mix(0.45, 1.0, up), 0.9, card);
        c = light(c, rings(d / far - vec3f(3.4, 4.9, 6.6), 1.5), out * off * off * off * select(select(0.27, 0.17, small), 0.12, card) * (1.0 - 0.3 * on));
    }
    if (d > 1.0) { return c; }
    if (card && w.clear > 0.5) {
        c = over(c, select(vec3f(0.9719, 0.9810, 0.9972), vec3f(0.0393, 0.0594, 0.1034), dark), a * w.veil);
    }
    c = over(c, select(vec3f(1.0), vec3f(0.05, 0.07, 0.12), dark), a * select(select(0.30, 0.22, dark), select(0.30, 0.10, dark), card));
    let reach = max(q.size.x, q.size.y) * 1.25;
    if (on > 0.0) {
        let front = 1.0 - sm(reach * on - 10.0, reach * on + 2.0, touch);
        c = over(c, mix(q.fill * 0.84, mix(q.fill, vec3f(1.0), 0.17), p.y / q.size.y), a * front * 0.90);
    }
    let near = touch / (q.size.x * 0.42);
    let glow = a * q.glow * 0.62 * exp(-near * near);
    if (d < -b - 1.0) { return over(c, vec3f(1.0), glow); }
    let slope = 1.0 - saturate(-d / b);
    let turn = bent(slope);
    let deep = select(select(vec3f(0.13, 0.25, 0.42), vec3f(0.0, 0.02, 0.05), dark), q.fill * 0.42, on > 0.5);
    c = over(c, deep, a * slope * slope * (1.0 - 0.7 * off) * select(1.0, 0.5, card) * select(select(0.30, 0.36, dark), 0.60, on > 0.5));
    // The lamp is seen again opposite, gathered by the shoulder.
    let calm = select(select(1.0, 0.5, thin < 16.0), 0.42, card);
    let face = max(li, 0.0);
    c = light(c, rings(turn - 0.26, 0.10), a * pow(off, 1.3) * calm * 0.78);
    c = light(c, rings(turn - 0.34, 0.14), a * face * face * calm * 0.22);
    let line = sm(0.0, 0.5, -d) * (1.0 - sm(0.7, 1.5, -d));
    c = over(c, vec3f(1.0), a * line * select(1.0, 0.62, card && dark) * (0.20 + 0.80 * pow(face, 1.3) + 0.62 * off * off));
    c = over(c, vec3f(1.0), a * slope * slope * face * face * 0.30 * calm);
    if (!dark) {
        c = over(c, vec3f(0.10, 0.18, 0.36), saturate(1.0 - abs(d + 0.1) / 0.8) * (0.22 - 0.16 * abs(li)));
    }
    return over(c, vec3f(1.0), glow);
}
