// The charts of `ui/chart.slint` as things made of a material: each one answers light
// and touch in its own way. gpu.rs puts the version and two numbers in front: M, the
// material, and P, what is drawn (0 bands, 1 a flow, 2 tiles, 3 a week). A small
// program for each pair compiles at once where one for everything would stall.
out vec4 o;
uniform vec2 R;       // the picture without its margin, in logical pixels
uniform vec4 D;       // pixel ratio, seconds, 1 for dark, margin
uniform ivec3 N;      // how many boxes, streams, bands
uniform vec4 U;       // pointer: x, y, how much it is there, how much it pushes
uniform vec4 X[5];    // touches: x, y, seconds ago, strength
uniform vec4 G;       // where the flow or the week is
uniform vec3 C[3];    // strong, middle and pale tone
uniform sampler2D S;  // rows: 0-2 boxes, 3-4 streams, 5-6 hours, 7 and on bands

const vec2 LIGHT = vec2(-0.6, -0.8);
// Taken off a box of wool, so that one whole stitch of ground stays beside it.
const vec4 STITCH = vec4(2.6, 1.7, -5.2, -3.4);

float K() { return D.z; }
float h2(vec2 p) {
    p = fract(p * vec2(0.1031, 0.1030));
    p += dot(p, p.yx + 33.33);
    return fract((p.x + p.y) * p.x * 7.31 + p.y * 3.17);
}
float vn(vec2 p) {
    vec2 i = floor(p), f = fract(p);
    f = f * f * (3.0 - 2.0 * f);
    return mix(mix(h2(i), h2(i + vec2(1, 0)), f.x), mix(h2(i + vec2(0, 1)), h2(i + 1.0), f.x), f.y);
}
float fbm(vec2 p) {
    float a = 0.5, s = 0.0;
    for (int i = 0; i < 4; i++) {
        s += a * vn(p);
        p = p * 2.03 + 17.1;
        a *= 0.5;
    }
    return s / 0.9375;
}
float bell(float x) { return exp(-x * x); }
float dot2(vec2 v) { return dot(v, v); }
vec4 at(int i, int row) { return texelFetch(S, ivec2(i, row), 0); }
vec3 tone(float t) { return t < 0.5 ? mix(C[0], C[1], t * 2.0) : mix(C[1], C[2], min(t, 1.0) * 2.0 - 1.0); }
// Colours are kept multiplied by their cover, so the window shows through.
void over(inout vec4 c, vec3 v, float a) { c = mix(c, vec4(v, 1.0), clamp(a, 0.0, 1.0)); }

// One piece of the material under this pixel.
struct Piece {
    float d;     // how far inside its edge
    vec2 n;      // the way out
    float tone;  // 0 strong to 1 pale, 2 bare
    float on;    // 0 its own tone to 1 the strong one
    float lift;  // up from the ground
    float seed;
    vec2 q;      // place along its grain
    float deep;  // half of how thick it is
};

#if M == 1
// What glass bends: the ground of a glass window.
vec3 behind(vec2 p) {
    vec2 u = p / R;
    float a = R.x / R.y;
    vec2 q = p / R.y - vec2(a * 0.78, 0.30), r = p / R.y - vec2(a * 0.22, 0.86);
    vec3 c = mix(mix(vec3(0.93, 0.955, 1.0), vec3(0.94, 0.905, 0.985), u.y), mix(vec3(0.02, 0.03, 0.095), vec3(0.06, 0.04, 0.19), u.y), K());
    c = mix(c, mix(vec3(0.70, 0.88, 1.0), vec3(0.05, 0.20, 0.62), K()), exp(-dot2(q) * 3.2) * 0.75);
    return mix(c, mix(vec3(0.86, 0.78, 1.0), vec3(0.24, 0.10, 0.52), K()), exp(-dot2(r) * 3.0) * 0.75);
}
#endif
#if M == 2
float fibre(vec2 p) {
    float a = vn(vec2(p.x * 0.018 + p.y * 0.05, p.y * 0.62 - p.x * 0.11));
    float b = vn(vec2(p.x * 0.55 + p.y * 0.16, p.y * 0.02 + 7.0));
    return smoothstep(0.74, 0.95, a) + 0.7 * smoothstep(0.80, 0.97, b);
}
#endif
#if M == 5
// Crushed eggshell with lacquer in the cracks.
vec3 shell(vec2 p, float size, vec3 egg, vec3 crack, float k) {
    vec2 q = p / size, i = floor(q), f = fract(q), id = i;
    float a = 9.0, b = 9.0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        vec2 g = vec2(x, y);
        float d = dot2(g + vec2(h2(i + g), h2(i + g + 57.3)) * 0.86 + 0.07 - f);
        if (d < a) { b = a; a = d; id = i + g; } else if (d < b) b = d;
    }
    return mix(egg * (0.985 + 0.03 * h2(id + 9.0)), crack, (1.0 - smoothstep(0.03, 0.11, sqrt(b) - sqrt(a))) * k);
}
// Gold leaf in squares that overlap, worn through in places. Metal answers the eye.
vec3 leaf(vec2 p, float seed, vec3 under) {
    vec2 q = p / 34.0 + seed, f = fract(q), e = p - U.xy;
    vec3 c = vec3(0.885, 0.655, 0.270) * (0.93 + 0.13 * h2(floor(q)));
    c *= 1.0 + (vn(p * vec2(0.05, 0.5) + seed) - 0.5) * 0.10;
    c = mix(c, vec3(1.0, 0.83, 0.46), smoothstep(0.055, 0.0, min(f.x, f.y)) * 0.55);
    c = mix(c, under, smoothstep(0.70, 0.78, fbm(p * 0.055 + seed * 3.0) + 0.10 * vn(p * 0.9)) * 0.55);
    c *= 1.0 + U.z * 0.26 * exp(-dot2(e) / 22000.0);
    return c + U.z * 0.10 * exp(-dot2(e) / 2600.0);
}
#endif

#if M == 6
// Charcoal split in blocks wider than they are tall: how far to the nearest crack, how
// the lump faces the light, and how well it burns.
vec3 coal(vec2 p) {
    vec2 q = (p + 13.0 * (vec2(vn(p / 16.0 + 5.0), vn(p / 16.0 + 31.0)) - 0.5)) / vec2(23.0, 15.0), i = floor(q), f = fract(q), id = i, m = vec2(0.0);
    float a = 9.0, b = 9.0;
    for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) {
        vec2 g = vec2(x, y), r = g + vec2(h2(i + g), h2(i + g + 57.3)) * 0.92 + 0.04 - f;
        float d = dot2(r);
        if (d < a) { b = a; a = d; id = i + g; m = r; } else if (d < b) b = d;
    }
    float face = 0.5 + 0.42 * (m.y * 0.9 + m.x * 0.5) + 0.36 * (h2(id + 9.0) - 0.5) + 0.22 * (vn(p / 2.0) - 0.5);
    float fire = clamp((fbm(p * 0.022 + 3.0) - 0.36) / 0.30 + 0.5 * (h2(id + 71.0) - 0.5), 0.0, 1.0);
    return vec3((sqrt(b) - sqrt(a)) * 9.0, clamp(face, 0.0, 1.0), fire);
}
// The light of the fire by its heat: from a dull glow to nearly white.
vec3 flame(vec3 own, float heat) {
    float most = max(own.r, max(own.g, own.b)), least = min(own.r, min(own.g, own.b)) * 0.85;
    vec3 pure = clamp((own - least) / max(most - least, 0.01), 0.0, 1.0);
    vec3 lit = min(pure * (0.42 + 1.25 * heat), 1.0);
    return lit + (1.0 - lit) * max(heat - 0.62, 0.0) * 0.75;
}
#endif

// How far a colour has run from where it was touched.
float run(vec2 p, vec2 from, float k, float size) {
    if (k <= 0.0) return 0.0;
    if (k >= 1.0) return 1.0;
#if M == 2
    return smoothstep(0.25, 0.6, k);  // a stamp comes down all at once
#else
    float r = k * (size + 40.0) - 20.0, soft = 7.0, ragged = 0.0;
#if M == 0
    soft = 16.0;
#elif M == 1
    soft = 46.0;
#elif M == 3
    ragged = (fbm(p * 0.045) - 0.5) * 70.0 + (vn(p * 0.35) - 0.5) * 8.0;
#elif M == 5
    soft = 26.0;
    ragged = (fbm(p * 0.03) - 0.5) * 90.0;
#elif M == 6
    soft = 12.0;
    ragged = (vn(p * 0.09) - 0.5) * 34.0;
#endif
    return smoothstep(soft, -soft, length(p - from) - r + ragged);
#endif
}

void lay(inout vec4 c, vec2 p, Piece s) {
    float px = 1.0 / D.x, d = s.d, dark = K();
    float bare = step(1.5, s.tone), t = mix(min(s.tone, 1.0), 0.0, s.on);
    float pigment = 1.0 - bare * (1.0 - s.on), lit = dot(s.n, LIGHT);
    vec2 eye = p - U.xy;
#if M == 0
    float up = 2.5 + s.lift * 5.0, cov = smoothstep(-px, px, d);
    float shade = smoothstep(-up * 3.2, up, d + dot(s.n, vec2(0.35, 0.95)) * up * 1.2) * (1.0 - cov);
    over(c, mix(vec3(0.10, 0.19, 0.44), vec3(0.0, 0.0, 0.03), dark), shade * mix(0.24, 0.55, dark) * (0.5 + s.lift * 0.5));
    if (cov <= 0.0) return;
    vec3 body = mix(vec3(0.982, 0.989, 1.0), vec3(0.085, 0.115, 0.215), dark), cobalt = tone(t);
    // The brush under the glaze: denser where it went slowly, darker where it stopped.
    float brush = 0.80 + 0.34 * fbm(vec2(s.q.x * 0.010, s.q.y * 0.10) + s.seed) + 0.10 * (fbm(p * 0.02 + s.seed) - 0.5);
    vec3 v = mix(body, cobalt, clamp(brush, 0.0, 1.0));
    v = mix(v, cobalt * mix(0.72, 1.18, dark), smoothstep(2.0, 3.0, d) * smoothstep(6.5, 3.6, d) * 0.75);
    float thick = smoothstep(5.0, 9.0, s.deep);
    v = mix(body, v, pigment * mix(1.0, smoothstep(1.4, 2.8, d + (vn(p * 0.25) - 0.5) * 0.9), thick));
    float wide = min(11.0, s.deep * 0.55), rim = 1.0 - smoothstep(0.0, wide, d);
    v += rim * rim * max(lit, 0.0) * mix(0.20, 0.16, dark);
    v = mix(v, v * mix(vec3(0.66, 0.78, 0.98), vec3(0.4, 0.5, 0.8), dark), rim * max(-lit, 0.0) * 0.55);
    // The window of the room in the glaze; it moves as the eye moves.
    v += bell((d - wide * 0.42) / max(0.7, wide * 0.13)) * smoothstep(0.35, 0.95, lit) * mix(0.75, 0.42, dark);
    float across = dot(eye, vec2(0.8, 0.6));
    v += exp(-across * across / 900.0) * exp(-dot2(eye) / 26000.0) * U.z * mix(0.16, 0.11, dark) * (1.0 + U.w);
    for (int i = 0; i < 5; i++) v += X[i].w * exp(-dot2(p - X[i].xy) / 500.0) * exp(-X[i].z * 9.0) * 0.5;
    over(c, clamp(v, 0.0, 1.0), cov);
#elif M == 1
    float up = 3.0 + s.lift * 6.0, cov = smoothstep(-px, px, d);
    vec3 tint = tone(t);
    float shade = smoothstep(-up * 3.5, up, d + dot(s.n, vec2(0.35, 0.95)) * up * 1.4) * (1.0 - cov);
    over(c, mix(mix(vec3(0.25, 0.33, 0.62), tint, 0.45 * pigment), vec3(0.0, 0.0, 0.04), dark * 0.8), shade * mix(0.20, 0.45, dark));
    if (cov <= 0.0) return;
    float wide = min(16.0, s.deep * 0.6), u = 1.0 - clamp(d / wide, 0.0, 1.0), slope = u * u;
    float ripple = 0.0;
    for (int i = 0; i < 5; i++) {
        float r = length(p - X[i].xy) - X[i].z * 620.0;
        ripple += X[i].w * exp(-r * r / 700.0) * exp(-X[i].z * 2.6);
    }
    vec2 bend = s.n * (slope * 30.0) + ripple * 10.0;
    vec3 back = vec3(behind(p - bend * 1.5).r, behind(p - bend * 2.0).g, behind(p - bend * 2.6).b);
    back = mix(mix(back, c.rgb / max(c.a, 0.001), c.a), back, 0.35 + 0.65 * slope);
    vec3 v = mix(back * mix(1.02, 1.25, dark) + mix(0.02, 0.035, dark), mix(back * tint * 1.05, tint, mix(0.62, 0.90, dark * (1.0 - t))) + 0.03, mix(0.92, 0.50, t) * pigment);
    v = mix(v, v * mix(0.86, 0.8, dark), bell((d - wide * 0.8) / (wide * 0.35)) * 0.35);
    vec3 fire = 0.5 + 0.5 * cos(6.2832 * (p.x * 0.0016 + p.y * 0.0022 + vec3(0.0, 0.33, 0.67)));
    float rim = exp(-d * d / 1.6) * (0.30 + 0.80 * pow(abs(lit), 1.4)) + exp(-(d - 2.5) * (d - 2.5) / 5.0) * 0.30 * max(lit, 0.0);
    v += rim * mix(vec3(1.0), fire * 1.5, 0.22) * mix(0.75, 0.70, dark);
    v += slope * max(-lit, 0.0) * tint * 0.22;
    // Light goes in where it is touched and runs to the edge.
    float near = exp(-dot2(eye) / 9000.0) * U.z;
    v += near * mix(0.10, 0.16, dark) * (1.0 + U.w * 1.6) + near * rim * 0.5;
    v += ripple * mix(vec3(0.55), fire, 0.35) * 0.55;
    over(c, clamp(v, 0.0, 1.0), cov);
#elif M == 2
    // Pressed paper gives way under the finger.
    float dent = U.w * exp(-dot2(eye) / 2600.0), up = 1.6 + s.lift * 8.0;
    float cov = smoothstep(-px, px, d + (vn(p * 0.8 + s.seed) - 0.5) * 0.7);
    float shade = smoothstep(-up * 1.7, up * 0.6, d + dot(s.n, vec2(0.55, 0.83)) * up * 1.15) * (1.0 - cov);
    over(c, mix(vec3(0.32, 0.13, 0.05), vec3(0.02, 0.005, 0.0), dark), shade * mix(0.42, 0.65, dark) * (1.0 - 0.35 * s.lift));
    if (cov <= 0.0) return;
    vec3 sheet = mix(vec3(0.996, 0.965, 0.905), vec3(0.235, 0.115, 0.060), dark), v = mix(sheet, tone(t), pigment);
    // A stamp leaves its ink unevenly.
    float dry = s.on * smoothstep(0.62, 0.80, vn(p * 0.30 + s.seed) * 0.6 + vn(p * 1.1) * 0.4);
    v = mix(v, mix(sheet, v, 0.55), dry * 0.32);
    v *= 1.0 + (fbm(p * 0.03 + s.seed * 3.0) - 0.5) * 0.10 + (h2(floor(p * D.x)) - 0.5) * 0.03;
    v = mix(v, mix(v * 0.80 + 0.10, v * 1.35, dark), fibre(p + s.seed * 40.0) * 0.26);
    // A lamp behind the sheet at night.
    v *= mix(1.0, 0.86 + 0.40 * smoothstep(-0.1, 1.1, p.y / R.y) * (0.7 + 0.6 * t), dark);
    v += smoothstep(2.2, 0.6, d) * (lit * 0.10 + 0.03);
    v = v * (1.0 - dent * 0.16) + dent * 0.10 * dot(normalize(eye + 0.01), LIGHT);
    over(c, clamp(v, 0.0, 1.0), cov);
#elif M == 3
    float thick = smoothstep(4.0, 16.0, s.deep);
    float wander = (fbm(p * 0.055 + s.seed * 5.0) - 0.5) * mix(2.2, 9.0, thick) + (vn(p * 0.5) - 0.5) * mix(1.0, 2.6, thick);
    float e = d + wander - mix(0.0, 1.5, thick), cov = smoothstep(-1.2, mix(1.0, 3.2, thick), e);
    float wet = (0.80 + 0.42 * (fbm(p * vec2(0.013, 0.016) + s.seed) - 0.25)) * pigment;
    wet *= mix(1.0, 0.72 + 0.5 * vn(vec2(s.q.x * 0.012, s.q.y * 0.55) + s.seed * 9.0), 0.55);
    wet += bell((e - 2.5) / 2.6) * 0.16 * pigment * thick;
    // A wet spot runs out from the touch, slower and slower, and dries.
    for (int i = 0; i < 5; i++) {
        float r = sqrt(max(X[i].z, 0.0)) * 46.0 + (fbm(p * 0.05 + float(i)) - 0.5) * 44.0;
        wet += X[i].w * pigment * smoothstep(12.0, -10.0, length(p - X[i].xy) - r) * 0.42 * exp(-X[i].z * 0.55);
    }
    vec3 v = mix(tone(t), C[0], clamp(wet - 1.0, 0.0, 0.45));
    over(c, v, cov * clamp(wet, 0.0, 1.0));
    float line = bell((d - 2.0 + wander * 0.25) / mix(0.8, 1.1, vn(p * 0.03 + s.seed)));
    line *= 0.35 + 0.65 * smoothstep(0.25, 0.6, vn(vec2(p.x * 0.05 + p.y * 0.05, s.seed * 7.0)));
    over(c, mix(vec3(0.10), vec3(0.85), dark), line * bare * (1.0 - s.on) * 0.62);
#elif M == 5
    float up = 2.6 + s.lift * 5.0, cov = smoothstep(-px, px, d);
    float shade = smoothstep(-up * 3.0, up, d + dot(s.n, vec2(0.35, 0.95)) * up * 1.25) * (1.0 - cov);
    over(c, mix(vec3(0.23, 0.10, 0.05), vec3(0.0), dark), shade * mix(0.30, 0.65, dark));
    if (cov <= 0.0) return;
    // The coats lie deeper than the surface: they shift against it as the eye moves.
    vec2 z = p + (U.xy - R * 0.5) * U.z * 0.012;
    float m = fbm(z * 0.018 + s.seed);
    vec3 red = mix(vec3(0.420, 0.040, 0.028), vec3(0.735, 0.120, 0.070), smoothstep(0.25, 0.75, m));
    vec3 brown = mix(vec3(0.125, 0.045, 0.024), vec3(0.330, 0.130, 0.058), smoothstep(0.2, 0.8, m));
    // Small pieces carry whole leaf: a tear would eat the words on them.
    vec3 worn = mix(vec3(0.885, 0.655, 0.27), mix(vec3(0.70, 0.22, 0.09), red, dark * 0.6), smoothstep(26.0, 48.0, s.deep));
    vec3 gold = leaf(z, s.seed, worn), v;
    if (dark < 0.5) {
        vec3 egg = shell(z + s.seed * 40.0, 13.0, vec3(0.950, 0.835, 0.630), vec3(0.45, 0.24, 0.12), 0.42);
        v = t < 0.5 ? mix(red, gold, smoothstep(0.0, 0.5, t)) : mix(gold, egg, smoothstep(0.62, 0.93, t));
    } else {
        v = t < 0.5 ? mix(gold, red * 0.86, smoothstep(0.0, 0.5, t)) : mix(red * 0.86, brown * 0.86, smoothstep(0.62, 0.93, t));
    }
    v = mix(mix(vec3(0.985, 0.945, 0.865), vec3(0.092, 0.050, 0.036), dark), v, pigment);
    // While it is ground, the coats between show as rings.
    v = mix(v, s.on < 0.5 ? vec3(0.30, 0.10, 0.045) : vec3(0.93, 0.70, 0.30), s.on * (1.0 - s.on) * 3.2);
    // The ground edge shows every coat: black, red, gold.
    float thick = smoothstep(4.0, 8.0, s.deep);
    vec3 rim = d < 1.3 ? mix(vec3(0.10, 0.035, 0.022), vec3(0.020, 0.012, 0.010), dark) : d < 2.3 ? vec3(0.66, 0.13, 0.065) : vec3(0.90, 0.68, 0.31);
    v = mix(v, rim, thick * (1.0 - smoothstep(3.0, 3.5, d)) * mix(0.92, 0.80, dark) * mix(1.0, 0.75, bare * (1.0 - s.on)));
    // The clear top coat: a sharp light along the edge, a broad one where the eye is.
    v += bell((d - 4.6) / 1.1) * smoothstep(0.3, 0.95, lit) * mix(0.34, 0.22, dark) * thick;
    float across = dot(eye, vec2(0.62, 0.78));
    v += exp(-across * across / 2600.0) * exp(-dot2(eye) / 42000.0) * U.z * mix(0.085, 0.060, dark) * (1.0 + 0.6 * U.w);
    for (int i = 0; i < 5; i++) v += X[i].w * exp(-dot2(p - X[i].xy) / 2200.0) * exp(-X[i].z * 3.0) * vec3(0.20, 0.13, 0.05);
    over(c, clamp(v, 0.0, 1.0), cov);
#elif M == 6
    vec3 k = coal(p + s.seed * 53.0);
    float e = d + 0.8 * (k.y - 0.5), cov = smoothstep(-px, px, e);
    float up = 2.0 + s.lift * 5.0, shade = smoothstep(-up * 3.0, up, d + dot(s.n, vec2(0.35, 0.95)) * up * 1.2) * (1.0 - cov);
    over(c, mix(vec3(0.17, 0.10, 0.06), vec3(0.0), dark), shade * mix(0.26, 0.60, dark));
    if (cov <= 0.0) return;
    vec3 own = tone(t), low = mix(vec3(0.42, 0.39, 0.36), vec3(0.05, 0.045, 0.045), dark);
    vec3 ash = mix(mix(vec3(0.90, 0.87, 0.83), vec3(0.995, 0.985, 0.97), k.y), mix(vec3(0.13, 0.115, 0.105), vec3(0.22, 0.20, 0.185), k.y), dark);
    // What is there burns in its own tone, a little uneven; words lie on it.
    vec3 v = mix(ash, own * (0.93 + 0.12 * k.y), pigment);
    float seam = exp(-max(k.x - 0.25, 0.0) / 0.6);
    v = mix(v, mix(low, own * 0.55, pigment), seam * mix(0.16, 0.38, dark));
    // Fire at the edge, in the cracks near the hand, and where it was touched.
    float wake = U.z * exp(-dot2(eye) / 5200.0) * (0.75 + 0.6 * U.w);
    for (int i = 0; i < 5; i++) wake += X[i].w * exp(-dot2(p - X[i].xy) / (900.0 + 5200.0 * min(X[i].z, 1.0))) * exp(-X[i].z * 1.7);
    float heat = (0.35 + 0.5 * k.z + wake) * max(pigment, 0.55 * wake);
    float glow = exp(-max(k.x - 0.25, 0.0) / (0.35 + 1.1 * heat)) * min(wake * 1.4 + 0.28 * k.z * pigment * smoothstep(8.0, 20.0, s.deep), 1.0);
    vec3 fire = flame(mix(C[0], C[1], 0.35), 0.35 + 0.6 * heat);
    v = mix(v, fire, glow);
    float edge = exp(-max(d - 0.4, 0.0) / 1.2) * (0.35 + 0.65 * max(-s.n.y, 0.0));
    v = mix(v, flame(mix(C[0], C[1], 0.35), 0.62 + 0.3 * wake), edge * (0.25 + 0.65 * pigment));
    v = mix(v, fire, s.on * (1.0 - s.on) * 2.4);
    over(c, clamp(v, 0.0, 1.0), cov);
#else
    over(c, mix(mix(vec3(0.930, 0.950, 0.935), vec3(0.080, 0.165, 0.140), dark), tone(t), pigment), step(0.5, d));
#endif
}

// A rounded box: how far inside, and the way out.
float inside(vec2 p, vec4 r, float round_, out vec2 n) {
    vec2 h = r.zw * 0.5, c = p - r.xy - h, q = abs(c) - h + round_, g = sign(c);
    if (q.x > 0.0 && q.y > 0.0) {
        float l = length(q);
        n = q / max(l, 1e-4) * g;
        return round_ - l;
    }
    n = q.x > q.y ? vec2(g.x, 0.0) : vec2(0.0, g.y);
    return round_ - max(q.x, q.y);
}
float corner(float r) {
#if M == 1
    return r * 1.15;
#elif M == 2
    return min(r, 2.5);
#elif M == 4
    return 0.0;
#elif M == 5 || M == 6
    return min(r, 7.0);
#else
    return r;
#endif
}

#if P == 0
void bands(inout vec4 c, vec2 p) {
    if (p.x < 0.0 || p.x > R.x || p.y > R.y) return;
    float x = p.x / R.x * 255.0, w = R.x / 255.0;
    int i = min(int(x), 254);
    float f = x - float(i);
    for (int b = N.z - 1; b >= 0; b--) {
        vec4 a = at(i, 7 + b), e = at(i + 1, 7 + b);
        float top = mix(a.x, e.x, f), foot = mix(a.y, e.y, f), k = (e.x - a.x) / w, co = 1.0 / sqrt(1.0 + k * k);
        if (foot - top < 0.4) continue;
        Piece s;
        s.d = (p.y - top) * co;
        s.n = vec2(k, -1.0) * co;
#if M != 2 && M != 4
        // Paper and wool reach behind the band in front; the others stop there.
        float to_foot = (foot - p.y) * co;
        if (b > 0 && to_foot < s.d) {
            s.d = to_foot;
            s.n = -s.n;
        }
#endif
#if M == 1
        s.d -= 0.8;
#endif
        s.tone = a.z;
        s.on = 0.0;
        s.lift = a.w;
        s.seed = float(b) * 3.7;
        s.q = vec2(p.x, p.y - top);
        s.deep = min(40.0, foot - top);
        lay(c, p, s);
    }
}
#endif

#if P == 1
void flow(inout vec4 c, vec2 p) {
    if (p.x < G.x || p.x > G.x + G.z) return;
    // The curve of `chart::flow`: solve its x for t, then take its y.
    float x = (p.x - G.x) / G.z, t = x;
    for (int i = 0; i < 4; i++) t -= (1.5 * t - 1.5 * t * t + t * t * t - x) / (1.5 - 3.0 * t + 3.0 * t * t);
    float y = t * t * (3.0 - 2.0 * t), dy = 6.0 * t * (1.0 - t) / (1.5 - 3.0 * t + 3.0 * t * t) / G.z;
    for (int i = 0; i < N.y; i++) {
        vec4 a = at(i, 3), b = at(i, 4);
        if (a.z <= 0.0) continue;
        float thick = a.z * 0.5, middle = G.y + mix(a.x, a.y, y) + thick, k = (a.y - a.x) * dy, co = 1.0 / sqrt(1.0 + k * k), v = p.y - middle;
#if M == 4
        thick = max(thick, 3.7 + 0.6 / co);  // at least one stitch
#endif
        Piece s;
        s.d = (thick - abs(v)) * co;
        if (s.d < -30.0) continue;
        s.n = vec2(-k, 1.0) * co * sign(v);
        s.tone = b.x;
        s.on = 0.0;
        s.lift = b.z;
        s.seed = float(i) * 2.3;
        s.q = vec2(p.x, v);
        s.deep = max(1.0, thick);
        // What travels: the middle runs ahead of the sides, as in any stream, and what
        // is stopped fades before it lands.
        float z = v / thick, go = 0.0;
        if (G.w > 0.0) go = pow(0.5 + 0.5 * cos(6.2832 * (x * G.z / 210.0 + z * z * min(thick / 90.0, 0.32) - D.y * 0.34 + s.seed)), 7.0) * max(0.0, 1.0 - 0.55 * z * z);
#if M == 2
        if (s.deep > 3.0) s.lift += go * 0.3;
#endif
        vec4 was = c;
        lay(c, p, s);
#if M == 0
        vec3 gleam = vec3(mix(0.10, 0.14, K()));
#elif M == 1
        vec3 gleam = vec3(0.15, 0.17, 0.20);
#elif M == 2
        vec3 gleam = vec3(0.05, 0.035, 0.02);
#elif M == 3
        vec3 gleam = vec3(mix(-0.10, 0.14, K()));
#elif M == 5
        vec3 gleam = vec3(0.16, 0.11, 0.04);
#elif M == 6
        vec3 gleam = vec3(0.30, 0.13, 0.03);
#else
        vec3 gleam = vec3(0.10);
#endif
        c.rgb = clamp(c.rgb + smoothstep(0.0, 2.0, s.d) * go * mix(1.0, smoothstep(0.98, 0.55, x), b.w) * gleam, 0.0, 1.0);
        c = mix(was, c, b.y);
    }
}
#endif

#if M == 4
// How large a stitch is. A week is worked in a finer wool, a whole number to an hour.
vec2 stitch() {
#if P == 3
    vec2 cell = G.zw / vec2(24.0, 7.0);
    float x = cell.x / max(3.0, round(cell.x / 6.5));
    return vec2(x, cell.y / max(3.0, round(cell.y / (x * 0.8))));
#else
    return vec2(9.0, 7.2);
#endif
}
#endif

#if P == 3
void week(inout vec4 c, vec2 p) {
    vec2 cell = G.zw / vec2(24.0, 7.0), q = (p - G.xy) / cell;
    ivec2 here = ivec2(floor(q));
    for (int oy = -1; oy <= 0; oy++) for (int ox = -1; ox <= 0; ox++) {
        ivec2 k = here + ivec2(ox, oy);
        if (k.x < 0 || k.y < 0 || k.x > 23 || k.y > 6) continue;
        int i = k.y * 24 + k.x;
        vec4 a = at(i, 5), b = at(i, 6), r = vec4(G.xy + vec2(k) * cell, cell - 3.0);
#if M == 4
        r = vec4(r.xy + (stitch() - 3.0) * 0.5, cell - stitch());
#endif
        Piece s;
        s.d = inside(p, r, corner(min(8.0, r.z * 0.24)), s.n);
        s.seed = float(i) * 1.37;
        s.q = vec2(p.x * 0.970 + p.y * 0.243, p.y * 0.970 - p.x * 0.243);
        s.deep = min(r.z, r.w) * 0.5;
        s.lift = b.z;
        s.on = 0.0;
        float f = run(p, b.xy, a.z, length(cell) * 0.9);
        s.tone = f >= 1.0 ? a.y : a.x;
        vec4 was = c;
        lay(c, p, s);
        if (f > 0.0 && f < 1.0) {
            s.tone = a.y;
            lay(was, p, s);
            c = mix(c, was, f);
        }
    }
}
#endif

void boxes(inout vec4 c, vec2 p) {
    for (int i = 0; i < N.x; i++) {
        vec4 r = at(i, 0);
        if (p.x < r.x - 40.0 || p.y < r.y - 40.0 || p.x > r.x + r.z + 40.0 || p.y > r.y + r.w + 46.0) continue;
        vec4 a = at(i, 1), b = at(i, 2);
#if M == 0 || M == 4
        r.y += max(-a.w, 0.0) * 1.5;
#endif
#if M == 4
        r += STITCH;
#endif
        Piece s;
        s.d = inside(p, r, corner(b.w), s.n);
        s.tone = a.x;
        s.lift = a.w;
        s.seed = a.z;
        s.q = vec2(p.x * 0.984 - p.y * 0.177, p.y * 0.984 + p.x * 0.177);
        s.deep = min(min(r.z, r.w) * 0.5, 30.0);
        s.on = run(p, r.xy + b.xy, a.y, length(r.zw));
#if M == 2
        // A chosen sheet has its corner folded.
        float fold = min(26.0, min(r.z, r.w) * 0.34) * smoothstep(0.3, 1.0, a.y) * step(60.0, r.z) * b.z;
        vec2 e = vec2(r.x + r.z - p.x, p.y - r.y);
        float cut = (e.x + e.y - fold) * 0.7071;
        if (fold > 0.0 && cut < s.d) {
            s.d = cut;
            s.n = vec2(0.7071, -0.7071);
        }
        lay(c, p, s);
        if (fold > 0.0) {
            float flap = min(min(fold - e.x, fold - e.y), cut);
            if (flap < 0.0) c.rgb *= 1.0 - 0.28 * smoothstep(7.0, 0.0, length(max(e - fold, 0.0))) * step(0.0, cut) * step(0.0, s.d);
            over(c, mix(vec3(0.96, 0.80, 0.68), vec3(0.62, 0.30, 0.14), K()) * (1.0 - 0.24 * flap / fold), smoothstep(-0.5, 0.5, flap));
        }
#else
        lay(c, p, s);
#endif
    }
}

vec4 scene(vec2 p) {
    vec4 c = vec4(0.0);
#if P == 0
    bands(c, p);
#elif P == 1
    flow(c, p);
#elif P == 3
    week(c, p);
#endif
    boxes(c, p);
    return c;
}

void main() {
    vec2 p = vec2(gl_FragCoord.x, (R.y + 2.0 * D.w) * D.x - gl_FragCoord.y) / D.x - D.w;
#if M == 4
    // Knitted: the picture is worked stitch by stitch, in the stitches of wool.rs.
    vec2 size = stitch(), first = vec2(0.0);
#if P == 3
    first = G.xy + (size - 3.0) * 0.5;
#endif
    vec2 q = (p - first) / size;
    float column = floor(q.x), across = q.x - column - 0.5, side = sign(across);
    float up = q.y + abs(across) * 1.35, row = floor(up), along = up - row - 0.5;
    float w = (abs(across) - 0.25) / 0.25;
    vec2 middle = first + (vec2(column, row) + vec2(0.5, 0.16)) * size;
    // Stitches move aside for a finger and close again.
    for (int k = 0; k < 5; k++) {
        vec2 e = middle - X[k].xy;
        float n = length(e) + 0.1;
        middle -= e / n * X[k].w * 7.0 * exp(-n * n / 1800.0) * exp(-X[k].z * 7.0);
    }
    o = scene(middle);
    float round_ = sqrt(max(0.0, 1.0 - w * w)) * (1.0 - pow(along * 2.0, 4.0) * 0.45);
    float ply = sin((along * 1.6 + w * 0.42 * side) * 6.2832);
    float light = 0.72 + 0.34 * round_ - 0.09 * w * side - 0.10 * along + 0.035 * ply * round_;
    float dent = U.w * exp(-dot2(p - U.xy) / 1800.0);
    o.rgb *= (1.0 + (light - 0.96) * mix(0.85, 1.0, K()) + (h2(vec2(column, row)) - 0.5) * 0.05) * (1.0 - dent * 0.18);
    o.rgb = min(o.rgb, vec3(o.a));
#else
    o = scene(p);
#endif
    // FemtoVG multiplies a texture it borrows by its cover itself.
    o.rgb /= max(o.a, 0.001);
}
