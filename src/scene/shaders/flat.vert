#version 100
attribute vec2 a;
attribute vec4 c;
varying vec4 k;
uniform vec4 V;
void main() {
    k = c;
    gl_Position = vec4((a.x - V.x) / V.z * 2.0 - 1.0, 1.0 - (a.y - V.y) / V.w * 2.0, 0.0, 1.0);
}
