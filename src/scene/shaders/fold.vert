#version 100
attribute vec2 a;
attribute vec3 h;
attribute vec2 q;
attribute vec4 c;
attribute vec3 e;
varying vec3 H, E;
varying vec2 q0, p;
varying vec4 c0;
uniform vec4 V;
void main() {
    H = h;
    E = e;
    q0 = q;
    c0 = c;
    p = a;
    gl_Position = vec4((a.x - V.x) / V.z * 2.0 - 1.0, 1.0 - (a.y - V.y) / V.w * 2.0, 0.0, 1.0);
}
