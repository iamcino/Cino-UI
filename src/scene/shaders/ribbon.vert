#version 100
attribute vec2 a;
attribute vec3 n;
attribute vec4 q;
uniform vec4 V;
varying vec3 N;
varying vec4 q0;
void main(){
N=n;
q0=q;
gl_Position=vec4((a.x-V.x)/V.z*2.-1.,1.-(a.y-V.y)/V.w*2.,0.,1.);
}
