// A drop of clear glass over the finished window. S is the part of the window under it.
// Lengths are physical pixels, y goes up.
uniform sampler2D S;
uniform vec4 V;   // corner of this part in the window, its size
uniform vec4 Z;   // size of the texture, which can be larger
uniform vec4 A;   // middle and half size of the drop
uniform vec4 T;   // the bead behind it, corner radius, lift
uniform vec4 D;   // scale, dark, there is a drop
uniform vec4 W;   // ring: middle, how far, strength
uniform vec4 B;   // box of the ring: left, bottom, right, top
out vec4 o;

float box(vec2 p, vec2 h, float r) {
    vec2 q = abs(p) - h + r;
    return min(max(q.x, q.y), 0.0) + length(max(q, 0.0)) - r;
}
// Two shapes of water that touch flow into one.
float melt(float a, float b, float k) {
    float h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}
float shape(vec2 p) {
    float d = box(p - A.xy, A.zw, T.z);
    float far = clamp(length(T.xy - A.xy) / A.w - 0.35, 0.0, 1.0);
    return far > 0.0 ? melt(d, length(p - T.xy) - A.w * 0.58 * far, 18.0 * D.x * far) : d;
}
vec4 at(vec2 p) { return texture(S, clamp(p, vec2(0.5), V.zw - 0.5) / Z.xy); }

void main() {
    vec2 p = gl_FragCoord.xy - V.xy;
    vec4 under = at(p);
    vec4 c = under;
    // The ring pushes what is below outward on its front and back in behind it.
    if (W.w > 0.0) {
        vec2 v = p - W.xy;
        float q = length(v), x = (q - W.z) / (13.0 * D.x);
        if (abs(x) < 2.6 && q > 0.01 && p.x > B.x && p.x < B.z && p.y > B.y && p.y < B.w) {
            // Nothing from outside the box is drawn in.
            vec2 m = min(p - B.xy, B.zw - p);
            float wave = x * exp(-x * x) * 2.33 * W.w * smoothstep(0.0, 12.0 * D.x, min(m.x, m.y));
            // Steeper than this and the picture would fold over itself.
            c = at(p - v / q * wave * 4.6 * D.x);
            c.rgb += dot(v / q, vec2(-0.55, 0.83)) * wave * (D.y > 0.5 ? 0.10 : 0.16) * c.a;
        }
    }
    if (D.z > 0.5) {
        float px = D.x, d = shape(p), lift = T.w;
        vec2 e = vec2(0.75, 0.0);
        vec2 n = vec2(shape(p + e.xy) - shape(p - e.xy), shape(p + e.yx) - shape(p - e.yx));
        n /= max(length(n), 1e-4);
        // Its shadow lies on the window, below and a little to the right, with the light
        // that went through gathered at its edge.
        float s = shape(p + vec2(-1.5, 5.0) * px * lift);
        float shade = 0.15 * lift * exp(-pow(max(s, 0.0) / (8.0 * px), 2.0) * 1.4) * (D.y > 0.5 ? 1.5 : 1.0);
        vec4 outside = vec4(c.rgb * (1.0 - shade * vec3(1.0, 0.92, 0.72)), c.a + (1.0 - c.a) * shade * 0.6);

        // A round shoulder and a flat middle: the angle of the surface gives, by Snell, how
        // far a ray is bent, and blue is bent more than red.
        float wide = min(min(A.z, A.w) * 0.56, 24.0 * px);
        float u = clamp(-d / wide, 0.0, 1.0), k = 1.0 - u;
        float up = sqrt(max(1.0 - k * k, 1e-4));
        float tilt = atan(k / up), high = (up + 0.28) * wide * lift;
        vec3 bend = tan(tilt - asin(sin(tilt) / vec3(1.44, 1.52, 1.62))) * high;
        vec4 r = at(p - n * bend.r), g = at(p - n * bend.g), b = at(p - n * bend.b);
        vec3 glass = vec3(r.r, g.g, b.b);
        float full = g.a;
        // The body takes a little light, more above.
        float above = clamp((p.y - A.y) / A.w, -1.0, 1.0);
        glass = mix(glass, vec3(full), (D.y > 0.5 ? 0.04 : 0.05) + 0.03 * above);
        // The rim mirrors: Fresnel, bright towards the lamp above left and where the light
        // leaves again opposite, dark between them so it shows on white too.
        float lamp = dot(n, normalize(vec2(-0.55, 0.83)));
        float rim = pow(k, 5.0);
        glass *= 1.0 - (D.y > 0.5 ? 0.18 : 0.30) * rim * (1.0 - abs(lamp) * 0.75);
        float line = smoothstep(2.4 * px, 0.5 * px, abs(d + 1.3 * px));
        float shine = pow(max(lamp, 0.0), 2.2) + 0.62 * pow(max(-lamp, 0.0), 3.0);
        glass = mix(glass, vec3(1.0), clamp(line * (0.16 + 0.95 * shine), 0.0, 1.0));
        // Light gathered inside, opposite the lamp.
        float pool = smoothstep(0.0, 0.35, u) * smoothstep(0.95, 0.35, u) * max(-lamp, 0.0);
        glass += pool * (D.y > 0.5 ? 0.07 : 0.08);
        // A fine dark line holds the edge on a light window.
        glass *= 1.0 - (D.y > 0.5 ? 0.0 : 0.22) * smoothstep(1.1 * px, 0.0, abs(d + 0.2 * px)) * (1.0 - shine);
        float in_ = clamp(0.5 - d, 0.0, 1.0);
        vec4 all = mix(outside, vec4(clamp(glass, 0.0, 1.0), max(full, 0.4)), in_);
        c = mix(c, all, smoothstep(0.0, 0.55, lift));
    }
    o = clamp(c, 0.0, 1.0);
}
