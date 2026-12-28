#version 300 es
precision highp float;
precision highp int;
precision highp sampler2D;
precision highp sampler2DShadow;
precision highp sampler2DArray;
precision highp sampler3D;
uniform vec3 uSunDir, uSunCol, uSkyTop, uSkyHor, uGlow, uCam;
uniform float uNight, uTime, uStorm, uUnder, uFlash;
// The world slides and turns past the raft: uDrift is minus its place, uTurn the cosine and sine of its heading, uPool a whirlpool (x, z, present).
uniform vec3 uDrift, uPool; uniform vec2 uTurn;
vec2 deckP(vec2 p){ return vec2(p.x*uTurn.x-p.y*uTurn.y,p.x*uTurn.y+p.y*uTurn.x); }
float poolDip(vec2 p){ if(uPool.z<.5) return 0.; float d=length(p-uPool.xy); return 5.2*exp(-d*d/190.)+1.1*(1.-smoothstep(0.,46.,d)); }
const float PI = 3.14159265;
float hash1(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
vec2 hash2(vec2 p){ vec3 q=fract(vec3(p.xyx)*vec3(.1031,.1030,.0973)); q+=dot(q,q.yzx+33.33); return fract((q.xx+q.yz)*q.zy); }
float vnoise(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.-2.*f);
  return mix(mix(hash1(i),hash1(i+vec2(1,0)),f.x),mix(hash1(i+vec2(0,1)),hash1(i+vec2(1,1)),f.x),f.y); }
float fbm(vec2 p){ float a=.5,s=0.; for(int i=0;i<5;i++){ s+=a*vnoise(p); p=mat2(1.6,1.2,-1.2,1.6)*p+7.3; a*=.5; } return s; }
// Wind at a place: direction and strength. Gust fronts roll across the world at walking pace and faster.
vec3 windAt(vec2 w){ vec2 D=normalize(vec2(.80,.60)+.25*vec2(sin(uTime*.07),cos(uTime*.05))); vec2 q=w-uDrift.xz-vec2(.80,.60)*uTime*5.5; float a=dot(q,vec2(.8,.6)),b=dot(q,vec2(-.6,.8));
  float g=smoothstep(.34,.80,vnoise(vec2(a*.13,b*.05)))*.75+smoothstep(.45,.85,vnoise(vec2(a*.42,b*.17)+9.))*.35; return vec3(D,clamp(.10+g*(.85+uStorm*.6)+uStorm*.25,0.,1.35)); }
vec3 skyBase(vec3 d){
  float h=max(d.y,0.);
  float s=max(dot(d,uSunDir),0.);
  float side=.6+.4*max(dot(normalize(d.xz+1e-4),normalize(uSunDir.xz+1e-4)),0.);
  vec3 c=mix(uSkyHor*side,uSkyTop,1.-exp(-h*4.2));
  c=mix(c,vec3(dot(c,vec3(.33)))*vec3(.42,.52,.56),uStorm*.75)+uFlash*vec3(.5,.6,.75);
  return c+uGlow*(1.-uStorm*.85)*(pow(s,6.)*.30+pow(s,48.)*.55)*(1.-.6*uNight);
}
// Matches util.rs WAVES. Returns height and d/dx, d/dz.
vec3 waves(vec2 p,float t){
  vec3 r=vec3(0); p-=uDrift.xz;
  vec4 A[4]; float W[4];
  A[0]=vec4(.80,.60,.32,.130); A[1]=vec4(-.45,.89,.55,.075); A[2]=vec4(.20,-.98,.95,.038); A[3]=vec4(-.95,-.31,1.6,.018);
  W[0]=1.05; W[1]=1.5; W[2]=2.1; W[3]=3.;
  for(int i=0;i<4;i++){ float a=dot(A[i].xy,p)*A[i].z-W[i]*t; r+=A[i].w*vec3(sin(a),cos(a)*A[i].z*A[i].xy); }
  return r*(1.+uStorm*.9);
}
vec3 deepCol(){ return vec3(.006,.060,.088)*(uSunCol*max(uSunDir.y,.1)*.35+uSkyTop*1.6+uSkyHor*.6); }
