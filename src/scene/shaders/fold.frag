#version 100
// One face of the folded sheet, as `draw` in fold.rs.
precision highp float;
varying vec3 H, E;
varying vec2 q0, p;
varying vec4 c0;
uniform sampler2D T;
uniform float dark, A;

void main() {
    float grain = texture2D(T, q0 / 256.0).r - 0.5;
    float folded = c0.a;
    vec3 c = c0.rgb * (1.0 + grain * 0.13);
    float near = min(H.x, min(H.y, H.z));
    float kind = H.x <= near + 0.001 ? E.x : H.y <= near + 0.001 ? E.y : E.z;
    float ink = 1.0 - smoothstep(0.25, 1.15, near);
    float quiet = smoothstep(275.0, 370.0, p.y + max(0.0, p.x - 350.0) * 1.5);
    float dash = kind > 1.5 ? step(0.42, fract((q0.x + q0.y) / 11.0)) : 1.0;
    ink *= step(0.5, kind);
    c = mix(c, mix(vec3(0.62, 0.33, 0.20), vec3(1.0, 0.62, 0.34), dark), ink * (1.0 - folded) * dash * 0.42 * quiet);
    vec3 ridge = mix(vec3(1.0, 0.95, 0.86), vec3(1.0, 0.78, 0.50), dark);
    c = kind > 1.5 ? mix(c, c * 0.72, ink * folded * 0.5) : mix(c, ridge, ink * folded * 0.55);
    gl_FragColor = vec4(min(c, vec3(1.0)) * A, A);
}
