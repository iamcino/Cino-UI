#version 100
precision highp float;
varying vec3 N;varying vec4 q0;uniform float lamp,dark,A,ring;
// a dark room with three soft boxes; what is between them stays clear
float env(float s){float a=pow(.5+.5*sin(s*3.1+lamp),5.),b=pow(.5+.5*sin(s*7.3-lamp*.7+1.7),18.);return a*.74+b*.12;}
vec3 film(float t){return .5+.5*cos(6.2832*(t+vec3(0.,.33,.67)));}
vec3 face(float t){return mix(vec3(.40,.80,1.),vec3(.74,.64,1.),.5+.5*cos(6.2832*t));}
void main(){float v=q0.x,s=q0.y,al=q0.z,k=q0.w;if(k<0.){vec3 f=face(s*.6+lamp*.06);float z=exp(-v*v*3.4)*(1.-smoothstep(.75,1.,abs(v)))*al*A*mix(.50,.36,dark);vec3 c=mix(mix(vec3(1.),f,.42),mix(vec3(.10,.22,.95),f,.42),dark);gl_FragColor=vec4(c*z,z*mix(.85,.45,dark));return;}vec3 n=normalize(N);float nz=abs(n.z),fr=pow(1.-nz,2.4);float w=n.x*.86+n.y*.62+s*1.3;
 float d=.015+.05*fr;vec3 e=vec3(env(w-d),env(w),env(w+d));
 vec3 f=face(w*.30+s*.5+lamp*.10),fire=film(s*1.6+lamp*.10);
 vec3 body=mix(mix(vec3(.24,.56,1.),f,.40),mix(vec3(.10,.26,.95),f,.45),dark);
 float edge=smoothstep(.90,.985,abs(v))*(1.-smoothstep(.994,1.,abs(v)));float cov=(1.-smoothstep(.985,1.,abs(v)))*smoothstep(0.,.16,nz);
 float ba=mix(.13,.14,dark)+mix(.46,.55,dark)*fr;
 vec3 c=body*ba*mix(1.,.95,dark)+e*mix(.78,.60,dark)*(.45+.55*fr)+mix(vec3(1.),fire,.55)*edge*.70;
 float gr=exp(-pow((s-ring)*7.,2.));c+=gr*(vec3(.25)+f*.5)*(.3+fr);
 float a=clamp(ba+dot(e,vec3(.33))*mix(.34,.30,dark)+edge*.5,0.,1.);float z=cov*al*A*k;gl_FragColor=vec4(min(c,vec3(a+.30))*z,a*z);}
