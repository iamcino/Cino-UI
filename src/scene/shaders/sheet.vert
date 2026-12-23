#version 100
attribute vec2 a;
varying vec2 p;
uniform vec4 V;
void main() {
    p = vec2(V.x + (a.x * 0.5 + 0.5) * V.z, V.y + (0.5 - a.y * 0.5) * V.w);
    gl_Position = vec4(a, 0.0, 1.0);
}
