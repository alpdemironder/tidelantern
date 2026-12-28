layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in vec2 aU;
layout(location=3) in vec3 aD; // layer, emissive, sway
layout(location=4) in vec3 aC;
layout(location=5) in vec4 iA; layout(location=6) in vec4 iB; layout(location=7) in vec4 iC;
layout(location=8) in vec4 iT; // tint, emissive gain
layout(location=9) in vec4 iQ; // anim kind, phase, damage, flash
uniform mat4 uVP;
out vec3 vP; out vec3 vN; out vec2 vU; out vec3 vC; flat out float vL; out vec2 vE; out vec2 vDmg; out vec3 vO;
void main(){
  vec3 p=aP,n=aN; int k=int(iQ.x+.5);
  if(k==1){ float w=aD.z; vec2 at=vec2(iA.w,iC.w); vec3 g=windAt(at+p.xz*.8); vec2 f=vec2(dot(vec3(iA.x,0,iC.x),vec3(g.x,0,g.y)),dot(vec3(iA.z,0,iC.z),vec3(g.x,0,g.y))); // wind turned into the tree's own space
    float up=clamp(p.y*.12,0.,.6); p.xz+=f*g.z*up*(.35+.65*w)*.75+vec2(sin(uTime*1.7+iQ.y+p.y*2.),cos(uTime*1.3+iQ.y*1.7+p.y))*.035*w;
    float fl=step(.5,w)*(.25+g.z); p+=vec3(sin(uTime*9.+p.x*17.+p.y*11.),sin(uTime*11.+p.z*19.)*.7,cos(uTime*8.+p.z*13.))*.020*fl; }
  if(k==2){ float x=abs(p.x); float a=uTime*1.5+iQ.y; float w=x*x*.105;
    p.y+=(sin(a-x*.85-p.z*.55)+.18)*w; n.x-=sign(p.x)*(sin(a-x*.85-p.z*.55)+.18)*x*.21; n.z+=cos(a-x*.85-p.z*.55)*w*.55; n=normalize(n);
    float t=max(p.z-1.2,0.); p.x+=sin(a*.8-t*1.1)*t*t*.045; }
  if(k==3){ // legs swing from the hip and lift going forward; tails trail; the chest breathes
    float amp=clamp(iQ.z,0.,1.6), sw=aD.z;
    if(sw>9.){ float a=sw-10.; p.x+=sin(uTime*(1.6+amp*3.)+iQ.y-p.z*1.6)*a*(.05+.05*amp); p.y+=sin(uTime*1.1+p.z)*a*.012; }
    else { float ph=iQ.y*4.2+p.x*1.6, c=cos(ph)*sign(sw); p.z+=sin(ph)*sw*.105*amp; p.y+=max(c,0.)*abs(sw)*.075*amp; if(abs(sw)<.02) p.y+=(sin(ph*2.)*.022*amp+sin(uTime*1.9+iQ.y)*.006)*smoothstep(.1,.6,p.y); }
  }
  if(k==4) p.x+=sin(uTime*9.+iQ.y+p.z*5.)*aD.z*.07;
  if(k==5){ float s=sin(uTime*2.2+iQ.y); p.xz*=1.+.16*s*smoothstep(-.5,.2,p.y); p.x+=sin(uTime*1.3+iQ.y+p.y*3.)*.13*aD.z; p.z+=cos(uTime*1.1+iQ.y+p.y*2.6)*.13*aD.z; }
  if(k==7){ float z=max(p.z-1.,0.); p.y+=sin(uTime*.75-p.z*.16)*z*z*.011; p.y+=sin(uTime*.6)*max(abs(p.x)-3.6,0.)*.28*step(p.z,2.); }
  if(k==6) p.y+=abs(p.x)*sin(uTime*15.+iQ.y)*.95;
  vec4 o=vec4(p,1);
  vP=vec3(dot(iA,o),dot(iB,o),dot(iC,o));
  mat3 m=mat3(iA.x,iB.x,iC.x,iA.y,iB.y,iC.y,iA.z,iB.z,iC.z);
  vN=m*n; vU=aU; vC=aC*iT.rgb; vL=aD.x; vE=vec2(aD.y*iT.w,iQ.w); vDmg=vec2(k==3?0.:iQ.z,iQ.y); vO=aP;
  gl_Position=uVP*vec4(vP,1);
}
