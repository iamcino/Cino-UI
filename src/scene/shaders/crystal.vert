#version 100
attribute vec2 a;
attribute vec3 h, e, n;
attribute vec3 q;
attribute vec2 o;
varying vec3 H, E, N, q0;
varying vec2 o0;
uniform vec4 V;
void main() {
    H = h;
    E = e;
    N = n;
    q0 = q;
    o0 = o;
    gl_Position = vec4((a.x - V.x) / V.z * 2.0 - 1.0, 1.0 - (a.y - V.y) / V.w * 2.0, 0.0, 1.0);
}
