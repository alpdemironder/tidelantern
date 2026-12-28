// Biome air: 3 spores, 4 embers, 5 snow. Placed from gl_InstanceID.
uniform mat4 uVP; uniform vec3 uRight, uUp; uniform int uKind; uniform float uAmt; out vec4 vCol; out vec2 vQ;
void main(){ float id=float(gl_InstanceID); vec3 h=vec3(hash2(vec2(id,2.3)),hash1(vec2(id,7.1))); vec3 B=vec3(26,11,26);
  vec3 v=uKind==5?vec3(.9,-1.5-h.z,.6):uKind==4?vec3(.5,.9+h.z*1.4,.3):vec3(4.2,.05-.25*h.z,3.1);
  vec3 p=h*B+v*uTime*(1.+uStorm)+vec3(sin(uTime*.9+id),0,cos(uTime*.7+id*1.3))*.45; p=mod(p-uCam,B)-B*.5+uCam;
  vec2 q=vec2(float(gl_VertexID&1),float(gl_VertexID>>1))*2.-1.; vQ=q; float d=length(p-uCam); float tw=.6+.4*sin(uTime*3.+id*2.1);
  float s=uKind==5?.012+.014*h.z:uKind==4?.010+.012*h.z:.008+.012*h.z;
  vec3 c=uKind==5?uSunCol*.20+uSkyTop*1.2+uSkyHor*.6:uKind==4?vec3(1.1,.30,.08)*tw:(uSunCol*.10+uSkyHor*.5)*tw;
  vCol=vec4(c,smoothstep(13.,7.,d)*smoothstep(.4,1.2,d)*(uKind==3?.25+windAt(p.xz).z:1.)*step(0.,p.y)*step(h.x,uAmt)); gl_Position=uVP*vec4(p+(uRight*q.x+uUp*q.y)*s,1); }
