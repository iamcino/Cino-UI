#version 100
// What was there before a change of theme, outside a circle that grows.
precision highp float;
varying vec2 p;
uniform sampler2D T;
uniform vec4 V;
uniform vec4 C;  // middle, radius, how soft
void main() {
    float keep = smoothstep(-C.w, 0.0, length(p - C.xy) - C.z);
    gl_FragColor = texture2D(T, vec2(p.x / V.z, 1.0 - p.y / V.w)) * keep;
}
