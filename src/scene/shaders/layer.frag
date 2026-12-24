#version 100
// One picture, moved, folded, bent by the ring and revealed along its map.
// The same steps as `layer` in cpu.rs.
precision highp float;
varying vec2 p;
uniform sampler2D T, M;
uniform vec4 B;  // the picture's place
uniform vec4 X;  // moved by, pivot
uniform vec4 W;  // turn, size, alpha, how much is reached
uniform vec4 H;  // fold, sky, how it is revealed, how wide the edge is
uniform vec4 R;  // ring: from, how far, how strong
uniform vec4 L;  // light that passes over: where, how strong; bobbing: how much, time

void main() {
    vec2 q = p;
    if (R.z > 0.0 && R.w > 0.0) {
        vec2 e = q - R.xy;
        float r = length(e) + 0.001;
        float k = (r - R.z * 620.0) / 70.0;
        q -= e / r * sin(k * 3.1) * exp(-k * k) * R.w * exp(-R.z * 1.6);
    }
    q -= X.xy + X.zw;
    float s = sin(W.x), o = cos(W.x);
    q = X.zw + vec2(o * q.x + s * q.y, -s * q.x + o * q.y) / W.y;
    float light = 1.0;
    if (abs(H.x) > 0.001) {
        float foot = B.y + B.w + 10.0;
        float a = H.x * 1.5707963;
        float up = (foot - q.y) / max(cos(a), 0.01);
        float z = 1.0 + up * sin(a) * 0.0011;
        q.y = foot - up * z;
        q.x = 380.0 + (q.x - 380.0) * z;
        light = 1.0 - H.x * 0.62;
    }
    q += L.z * vec2(0.55 * sin(q.y * 0.016 + L.w * 1.1),
                    sin(q.x * 0.011 - L.w * 1.6) + 0.35 * sin(q.x * 0.0253 - L.w * 2.72));
    vec2 u = (q - B.xy) / B.zw;
    if (u.x < 0.0 || u.x > 1.0 || u.y > 1.0 || (u.y < 0.0 && H.y < 0.5)) discard;
    u.y = max(u.y, 0.0);
    vec4 v = texture2D(T, u);
    v.rgb *= light;
    float cover = 1.0;
    if (H.z > 0.5) {
        float m = texture2D(M, u).r;
        float z = (W.w * (1.0 + H.w) - m) / H.w;
        cover = smoothstep(0.0, 1.0, z);
        if (H.z > 1.5 && H.z < 2.5) {
            float wet = exp(-pow((z - 1.2) / 1.5, 2.0));
            float n = min(v.a * cover * (1.0 + 1.15 * wet) + wet * cover * v.a * 0.10, 1.0);
            v.rgb *= v.a > 0.0 ? n / v.a : 0.0;
            v.a = n;
            cover = 1.0;
        } else if (H.z > 3.5) {
            // Brown you can almost see through, a red film, then the picture.
            vec3 c = vec3(0.1485, 0.055, 0.02475) + v.rgb * 0.22;
            c = mix(c, v.rgb * vec3(0.80, 0.40, 0.26) + vec3(0.06, 0.012, 0.004), smoothstep(0.34, 0.48, z));
            float gold = exp(-pow((z - 0.16) / 0.05, 2.0)) + 0.8 * exp(-pow((z - 0.46) / 0.05, 2.0));
            v.rgb = mix(c, v.rgb, smoothstep(0.66, 0.90, z)) + gold * vec3(0.23, 0.13, 0.044);
            cover = smoothstep(0.0, 0.12, z);
        } else if (H.z < 1.5) {
            v.rgb += vec3(exp(-pow((z - 1.4) / 0.9, 2.0)) * step(0.5, m) * 0.35) * v.a;
        }
    }
    float b = (p.x * 0.86 + p.y * 0.5 - L.x) / 70.0;
    v.rgb += vec3(exp(-b * b) * L.y) * v.a;
    gl_FragColor = v * (W.z * cover);
}
