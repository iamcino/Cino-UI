#version 100
// One facet of cut crystal, as `draw` in crystal.rs.
precision highp float;
varying vec3 H, E, N, q0;
varying vec2 o0;
uniform float lamp, dark;

float env(vec3 d, float k) {
    float s = d.x * 0.82 + d.y * 0.58 + k;
    float v = pow(0.5 + 0.5 * sin(s * 7.0 + lamp * 1.7), 7.0) * 0.95
        + pow(0.5 + 0.5 * sin((d.y * 0.8 - d.x * 0.5 + k) * 11.0 - lamp * 1.1 + 2.0), 14.0) * 0.7;
    return v + 0.16 * (1.0 - d.y);
}

void main() {
    float behind = q0.x, alpha = q0.y, flash = q0.z;
    float cov = smoothstep(0.0, 1.1, min(E.x, min(E.y, E.z)));
    float line = min(H.x, min(H.y, H.z));
    vec3 n = normalize(N + vec3(o0 * 0.42, 0.0));
    vec3 v = vec3(0.0, 0.0, -1.0);
    vec3 r = refract(v, n, 0.64);
    r = mix(r, vec3(n.xy * 1.2, r.z), 0.45);
    float split = 0.075 + 0.05 * length(o0);
    vec3 c = vec3(env(r, -split), env(r, 0.0), env(r, split));
    vec3 f = reflect(v, n);
    float edge = 1.0 - abs(n.z);
    c += vec3(env(f, -0.03), env(f, 0.0), env(f, 0.03)) * (0.10 + 0.75 * edge * edge * edge);
    vec3 hue = 0.5 + 0.5 * cos(vec3(0.0, 2.1, 4.2) + (o0.x - o0.y) * 2.6 + N.x * 5.0 + lamp);
    c += exp(-line * line) * (vec3(0.75) + hue * 0.55);
    c *= (1.0 + flash * 1.6) * (behind > 0.5 ? 0.50 : 0.98);
    vec3 body = mix(vec3(0.17, 0.42, 0.90), vec3(0.30, 0.50, 1.0), dark);
    float ba = ((behind > 0.5 ? 0.10 : 0.13) + 0.16 * edge * edge) * mix(1.25, 0.75, dark);
    float w = dot(c, vec3(0.33));
    c = mix(c, vec3(w), 0.26);
    float a = clamp(ba + w * 0.62, 0.0, 1.0);
    vec3 rgb = min(min(body * ba + c * 0.74, vec3(1.05)), vec3(a + 0.35));
    float z = cov * alpha;
    gl_FragColor = vec4(rgb * z, a * z);
}
