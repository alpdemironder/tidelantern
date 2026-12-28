// Glowpads: an endless drifting field placed entirely from gl_InstanceID.
layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in vec2 aU; layout(location=3) in vec3 aD; layout(location=4) in vec3 aC;
uniform mat4 uVP; uniform int uSide; uniform sampler2D uShore;
out vec3 vP; out vec3 vN; out vec2 vU; out vec3 vC; flat out float vL; out vec2 vE; out vec2 vDmg; out vec3 vO;
void main(){
  const float C=2.6; ivec2 g=ivec2(gl_InstanceID%uSide,gl_InstanceID/uSide)-uSide/2;
  vec2 cell=floor((uCam.xz-uDrift.xz)/C)+vec2(g); vec2 h=hash2(cell),h2=hash2(cell+91.7);
  vec2 c=(cell+h)*C+uDrift.xz; float den=vnoise(cell*.13+4.);
  float s=smoothstep(.60,.72,den+h2.x*.12)*mix(.45,1.25,h2.y);
  float e=float(uSide/2)*C; s*=smoothstep(e,e*.75,length(c-uCam.xz));
  float sh=all(lessThan(abs(c),vec2(23.)))?texture(uShore,deckP(c)/48.+.5).r*4.:4.; s*=smoothstep(.7,1.4,sh)*smoothstep(-1.,-2.5,isleH(c))*step(coveredAt(c-uIsle.xy),1.5)*step(uPool.z*(length(c-uPool.xy)<48.?1.:0.),.5);
  float a=h.x*6.283+uTime*.05*(h.y-.5); mat2 r=mat2(cos(a),sin(a),-sin(a),cos(a));
  vec3 p=aP*s; p.xz=r*p.xz; vec2 q=c+p.xz; vec3 w=waves(q,uTime); vP=vec3(q.x,p.y+w.x+.03,q.y);
  vN=normalize(vec3((r*aN.xz)-w.yz*.8,aN.y).xzy); vU=aU; vC=aC*mix(vec3(.75,.9,1.1),vec3(1.2,1.,.7),h2.x); vL=aD.x;
  vE=vec2(aD.y*(.25+1.6*uNight)*(.7+.3*sin(uTime*1.1+h.x*20.)),0.); vDmg=vec2(0); vO=aP;
  gl_Position=s<.05?vec4(2,2,2,1):uVP*vec4(vP,1);
}
