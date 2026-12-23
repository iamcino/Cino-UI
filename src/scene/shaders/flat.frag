#version 100
precision highp float;
varying vec4 k;
void main() {
    gl_FragColor = k;
}
