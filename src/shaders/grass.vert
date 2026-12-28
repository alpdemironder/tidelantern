// Grass placed from gl_InstanceID on the island height field, in three rings round the camera.
// Close up each instance is one blade; further out it is a tuft whose blades are cut in the fragment shader.
uniform mat4 uVP; uniform int uSide; uniform vec4 uRing; // cell, inner radius, outer radius, blades per tuft
out vec3 vP; out vec4 vC; out vec3 vU; flat out vec2 vR; out float vW;
void main(){
  float C=uRing.x; ivec2 g=ivec2(gl_InstanceID%uSide,gl_InstanceID/uSide)-uSide/2; vec2 base=uCam.xz-uIsle.xy;
  vec2 cell=floor(base/C)+vec2(g); vec2 h=hash2(cell+uRing.w*17.),h2=hash2(cell+37.3+uRing.w); vec2 l=(cell+h)*C, w=l+uIsle.xy;
  gl_Position=vec4(2,2,2,1); vP=vec3(0); vC=vec4(0); vU=vec3(0); vR=vec2(0); vW=0.;
  vec2 to=w-uCam.xz; float d=length(to);
  // Rings hand over with a random edge, so no line shows.
  if(d>uRing.z*(.80+.20*h2.x)||d<uRing.y*(.80+.20*h2.y)) return;
  float y=isleH(w); vec4 c0=uVP*vec4(w.x,y+.2,w.y,1); if(c0.w<-.5||abs(c0.x)>c0.w*1.25+1.) return;
  vec3 n=normalize(vec3(isleH(w-vec2(.5,0))-isleH(w+vec2(.5,0)),1.,isleH(w-vec2(0,.5))-isleH(w+vec2(0,.5))));
  float m=grassAt(l,y,n.y)*step(mod(coveredAt(l),2.),.5); if(h2.x>m*1.15) return;
  int K=biome(); float clump=vnoise(l*.55)*.6+vnoise(l*2.1)*.4;
  float H=TALL[K]*mix(.55,1.35,clump)*(.70+.6*h2.y)*mix(.6,1.,m); bool one=uRing.w<4.5;
  float t=float(gl_VertexID/2)/3.; float sd=float(gl_VertexID%2)*2.-1.;
  // Tufts turn towards the viewer; single blades face any way.
  float a=h.x*6.283; vec3 side=vec3(cos(a),0,sin(a)); { vec2 f=to/max(d,.01); side=normalize(mix(side,vec3(-f.y,0,f.x)*sign(dot(side.xz,vec2(-f.y,f.x))+1e-4),one?.35:.75)); }
  vec3 lean=vec3(-sin(a),0,cos(a)); float wide=one?max(C*.85,.075):C*1.05;
  // Wind: a gust bends the whole stem along an arc and each stem shivers in its own time.
  vec3 gs=windAt(w); float bend=(.22+.35*h2.x)*(one?.8:.5)+gs.z*1.15+sin(uTime*(5.+3.*h.y)+h.x*20.)*(.05+.13*gs.z);
  vec3 dir=normalize(lean*(one?.55:.2)+vec3(gs.x,0,gs.y)*(.15+gs.z*1.6)); float an=bend*t;
  vec3 p=vec3(w.x,y-.02,w.y)+side*sd*wide*(one?.75+.5*t:1.)+(dir*sin(an*.75)*1.05+vec3(0,cos(an*.75),0))*H*t;
  vec2 f=p.xz-uCam.xz; float k=smoothstep(.8,.2,length(f))*t; p.xz+=normalize(f+1e-4)*k*.22; p.y-=k*H*.5;
  vP=p; vec3 c=mix(BLADE[K]*.42,mix(TIP[K],BLADE[K]*1.25,h2.x*.75),t*t*.6+t*.4); float dry=smoothstep(.50,.78,vnoise(l*.19+5.)); c=mix(c,DRY[K]*(.35+.75*t),dry*.65+step(.86,h.y)*.35);
  vC=vec4(c*(.80+.40*h.y),t); vU=vec3(sd*.5+.5,t,h.x); vR=vec2(uRing.w,h2.x); vW=gs.z*t; gl_Position=uVP*vec4(p,1);
}
