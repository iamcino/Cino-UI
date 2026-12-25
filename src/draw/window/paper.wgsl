// The long fibres, on a tile that repeats.
@group(0) @binding(2) var F: texture_2d<f32>;
fn fibre(p: vec2f) -> f32 {
    return textureLoad(F, vec2i(p) & vec2i(511), 0).r;
}

fn ground(at: vec2f) -> vec4f {
    let dark = w.dark > 0.5;
    let i = at - 0.5;
    let p = i / w.scale * 2.0;
    let v = i.y / w.size.y;
    let g = hash(i32(p.x), i32(p.y), 3u) - 0.5;
    let cloud = fbm(p * 0.012, 9u) - 0.5;
    let sheet = select(mix(vec3f(0.980, 0.925, 0.835), vec3f(0.965, 0.855, 0.735), v), mix(vec3f(0.088, 0.046, 0.028), vec3f(0.170, 0.074, 0.034), v), dark);
    let c = sheet * (1.0 + cloud * 0.09 + g * 0.012);
    return vec4f(saturate(mix(c, select(vec3f(0.70, 0.56, 0.40), vec3f(0.25, 0.19, 0.13), dark), fibre(p) * select(0.22, 0.18, dark))), 1.0);
}

// Paper lets nothing through.
fn through(q: Item, p: vec2f, d: f32, at: vec2f) -> vec4f {
    return vec4f(0.0);
}

fn surface(q: Item, p: vec2f, d0: f32) -> vec4f {
    let dark = w.dark > 0.5;
    let key = q.part == KEY;
    let small = q.size.y < 40.0;
    let ox = (f32(q.seed) * 37.0) % 300.0;
    let gp = (p + PAD) * 2.0 + vec2f(ox, ox * 0.7);
    let g = slope_of(q, p);
    // The torn edge, the shadow and the cut show near the edge only.
    let flat_ = d0 < -7.0;
    var rough = 0.0;
    if (!flat_ && d0 <= 3.0) { rough = (fbm(gp * 0.21, q.seed + 1u) - 0.5) * select(1.3, 1.1, key); }
    if (q.part == WELL) {
        // a window cut in the top sheet
        let d = d0 + rough * 0.35;
        let row = q.size.y < 50.0;
        let base = select(select(vec3f(0.868, 0.80, 0.70), vec3f(0.085, 0.066, 0.045), dark), select(vec3f(0.942, 0.900, 0.832), vec3f(0.108, 0.084, 0.058), dark), row);
        let sh = 1.0 - shade(away(p - vec2f(2.6, 4.2), q.size, q.radius), 5.0);
        let c = over(vec4f(0.0), mix(base, select(vec3f(0.46, 0.34, 0.24), vec3f(0.02, 0.012, 0.005), dark), sh * select(0.62, 0.36, row)), cov(d));
        return over(c, vec3f(1.0, 0.985, 0.95), saturate(1.0 - abs(d - 0.5) / 0.7) * max(g.y * 0.8 + g.x * 0.5, 0.0) * select(0.95, 0.16, dark));
    }
    let on = q.on;
    let fb = fibre(gp);
    var cloud = 0.0;
    if (d0 <= 1.5) { cloud = fbm(gp * 0.018, 21u) - 0.5; }
    let up = select(1.0, 1.0 - max(on, q.press) * 0.86, key);
    let lift = select(3.0, select(3.2, 2.0, small), key) * up;
    var c = vec4f(0.0);
    if (!flat_) {
        if (dark && on > 0.4) {
            // lantern light on what is around it
            c = over(c, q.fill, exp(-max(d0, 0.0) / 11.0) * on * 0.42 * (1.0 - sm(6.0, 24.0, d0)));
        } else {
            // the corners stand up a little
            let cx = min(abs(p.x / q.size.x - 0.5) * 2.0, 1.0);
            let corner = cx * cx * cx * cx * sm(0.3, 1.0, saturate(p.y / q.size.y));
            let lf = lift * (1.0 + corner * select(0.7, 0.35, key));
            c = over(c, select(vec3f(0.30, 0.19, 0.10), vec3f(0.0), dark), shade(away(p - lf * vec2f(0.6, 1.25), q.size, q.radius), lift * 1.6 + 0.8) * select(0.34, 0.55, dark));
        }
    }
    let d = d0 + rough * select(0.25, 0.35, key);
    let a = cov(d);
    if (a <= 0.0) { return c; }
    let uv = p / q.size - 0.5;
    var s = select(select(vec3f(0.988, 0.962, 0.912), vec3f(0.995, 0.975, 0.93), key), select(vec3f(0.205, 0.108, 0.058), vec3f(0.330, 0.185, 0.100), key), dark);
    if (dark) {
        let low = uv.y - 0.05;
        s *= 0.80 + 0.32 * (1.0 - (uv.x * uv.x * 1.6 + low * low * 1.8));
    } else if (!key) {
        // the pine-needle brush leaves streaks of crushed shell
        let wv = gp.y + (noise(gp * vec2f(0.006, 0.01), 30u) - 0.5) * 14.0;
        let st = noise(vec2f(gp.x * 0.012, wv * 0.16), 31u) * 0.55 + noise(vec2f(gp.x * 0.02, wv * 0.55), 32u) * 0.45;
        let sp = sm(0.86, 0.97, hash(i32(gp.x / 1.6), i32(gp.y / 1.6), 40u)) * sm(0.52, 0.72, st);
        s = mix(s, vec3f(1.0), sm(0.45, 0.8, st) * 0.24);
        s = mix(s, select(vec3f(0.90, 0.98, 1.0), vec3f(1.0, 0.93, 0.97), (i32(gp.x) / 3) % 2 == 0), sp * 0.60);
        s *= 1.0 - 0.012 * (1.0 - st);
    }
    s *= 1.0 + cloud * select(0.035, 0.16, dark) + (fb - fibre(gp + 2.0)) * select(0.045, 0.20, dark);
    s = mix(s, select(vec3f(0.62, 0.48, 0.32), vec3f(0.36, 0.28, 0.19), dark), fb * select(0.20, 0.22, dark));
    if (key && on > 0.0) {
        // stamped: pigment sits in the fibres, thin where they are high
        let inn = select(select(1.0, 0.6, small), -2.0, dark);
        var ed = sm(inn - 0.4, inn + 0.7, -d0 + rough);
        var t = q.fill * (1.0 + cloud * 0.18);
        if (dark) {
            let r = dot(uv, uv) * 2.0;
            t = mix(mix(q.fill, vec3f(1.0, 0.86, 0.62), 0.42 * (1.0 - r)), q.fill * 0.72, r * 0.8) * (1.0 - fb * 0.16);
        } else {
            ed *= 1.0 - sm(0.60, 0.86, fbm(gp * 0.16, 51u)) * 0.20 - fb * 0.10;
        }
        s = mix(s, t, ed * on);
    }
    s = saturate(s);
    if (flat_) { return vec4f(s, 1.0); }
    c = over(c, s, a);
    let li = -(g.x * 0.55 + g.y * 0.83);
    let line = saturate(1.0 - abs(d + 0.45) / 0.6);  // the cut edge of the sheet
    if (!(key && on > 0.5 && dark)) {
        c = over(c, vec3f(1.0, 0.99, 0.96), a * line * max(li, 0.0) * up * select(0.9, 0.22, dark));
        c = over(c, vec3f(0.35, 0.22, 0.12), a * line * max(-li, 0.0) * up * 0.38);
    }
    if (key) {
        c = over(c, vec3f(0.10, 0.03, 0.0), a * max(on, q.press) * (1.0 - sm(0.0, 3.4, -d)) * max(li, 0.0) * select(0.42, 0.0, dark));
    }
    return c;
}
