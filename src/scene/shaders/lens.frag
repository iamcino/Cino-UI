#version 100
precision highp float;
varying vec2 p,uv;uniform sampler2D S;uniform vec4 V,P;uniform vec3 C,T;uniform float dark,A,fill,flash;
// distance to a capsule cut by two level lines; the same as Piece::distance
float sd(vec2 q){vec2 ab=P.zw-P.xy;float h=clamp(dot(q-P.xy,ab)/dot(ab,ab),0.,1.);float d=length(q-P.xy-ab*h)-C.x;float r=12.;
 float e=max(C.y-q.y,q.y-C.z);return length(max(vec2(d+r,e+r),0.))-r+min(max(d,e)+r,0.);}
float al(vec2 q){vec2 ab=P.zw-P.xy;float L=length(ab);return (dot(q-P.xy,ab)/L+C.x)/(L+2.*C.x);}
vec3 at(vec2 o){vec2 q=clamp(uv+vec2(o.x/V.z,-o.y/V.w),vec2(.002),vec2(.998));vec4 v=texture2D(S,q);return v.rgb+(1.-v.a)*mix(vec3(.80,.87,.97),vec3(.10,.09,.18),dark);}
void main(){float d=sd(p);
 if(d>0.){float s=sd(p-vec2(5.,15.));float a=(1.-smoothstep(-16.,24.,s))*mix(.24,.42,dark);vec3 c=mix(mix(vec3(.12,.20,.44),T*.62,fill>.01?.75*smoothstep(0.,.6,fill):0.),vec3(0.,.01,.06),dark*.8);
  gl_FragColor=vec4(c*a,a)*A*smoothstep(0.,1.2,d);if(d>60.)discard;return;}
 vec2 n=normalize(vec2(sd(p+vec2(.6,0.))-sd(p-vec2(.6,0.)),sd(p+vec2(0.,.6))-sd(p-vec2(0.,.6)))+1e-5);
 float cov=clamp(-d,0.,1.2)/1.2,dep=-d,bz=23.,th=46.;float x=clamp(dep/bz,0.,1.),u=1.-x,u4=u*u*u*u,h=pow(max(1.-u4,0.),.25),hp=x>.999?0.:min(u*u*u/pow(max(1.-u4,1e-4),.75),8.5);
 float sl=hp*th/bz,iv=1./sqrt(sl*sl+1.);vec3 N=vec3(n*sl*iv,iv);float z=h*th+th*.32;vec3 col=vec3(0.),ww=vec3(0.);
 for(int i=0;i<7;i++){float t=float(i)/6.;float eta=1./(1.50+.20*(t-.5));float k=max(1.-eta*eta*(1.-N.z*N.z),0.);float cf=-eta*N.z+sqrt(k);vec3 r=vec3(-cf*N.xy,-eta-cf*N.z);vec2 o=r.xy/max(-r.z,.15)*z;vec3 w=vec3(max(0.,1.-abs(t-.12)*2.6),max(0.,1.-abs(t-.5)*2.6),max(0.,1.-abs(t-.88)*2.6));col+=at(o)*w;ww+=w;}
 col/=ww;
 float fr=.04+.96*pow(1.-N.z,5.);col=mix(col,at(n*28.),clamp(fr*.40,0.,.5));float lu=dot(col,vec3(.3,.59,.11));col=clamp(lu+(col-lu)*1.35,0.,1.);
 // colour runs through the glass; the front of it is a little brighter
 float a=al(p);float f=smoothstep(-.06,.06,fill*1.14-a-.05)*step(.001,fill),fw=exp(-pow((fill*1.14-a-.05)/.10,2.))*step(.001,fill)*step(fill,.985);
 vec3 cc=mix(vec3(lu),col,1.3);vec3 tr=mix(vec3(1.),T,mix(.80,.78,dark));vec3 tc=mix(clamp((mix(vec3(lu),col,.9)-.74)*1.25+.84,.42,1.12),cc*1.35+.10,dark)*tr*mix(.74,1.,dark)+T*mix(.30,.26,dark);
 vec3 raw=mix(clamp((mix(vec3(lu),col,1.05)-.80)*1.2+.84,0.,1.)*vec3(.95,.97,1.),col*1.15+vec3(.05,.06,.11),dark);col=mix(raw,tc,f)+fw*.25;
 float ring=pow(1.-clamp(abs((dep-bz*.22)/(bz*.28)),0.,1.),2.)*.12;col*=1.-ring;
 float nl=dot(n,vec2(-.7071)),tl=pow(max(nl,0.),1.25),br=pow(max(-nl,0.),1.85)*.58;float rim=clamp(1.-dep/2.2,0.,1.)*(.20+.88*tl+.60*br);float in2=pow(clamp(1.-dep/(bz*.72),0.,1.),2.)*(.34*tl+.20*br);
 col+=(vec3(.70)+col*.35)*(rim+in2)+flash*.18*(1.-x*.6);
 gl_FragColor=vec4(clamp(col,0.,1.),1.)*(cov*A);}
