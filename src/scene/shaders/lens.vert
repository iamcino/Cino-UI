#version 100
attribute vec2 a;
varying vec2 p;
varying vec2 uv;
uniform vec4 V;
void main(){
p=vec2(V.x+(a.x*.5+.5)*V.z,V.y+(.5-a.y*.5)*V.w);
uv=a*.5+.5;
gl_Position=vec4(a,0.,1.);
}
