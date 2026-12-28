layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in vec3 aC; layout(location=3) in vec2 aM; layout(location=4) in vec3 aT;
uniform mat4 uVP, uModel, uB[17]; uniform vec4 uGait; // breath, shoulder half width, wrist x, wrist z
out vec3 vP; out vec3 vN; out vec3 vC; out vec2 vM; out vec3 vT; out vec3 vO; out vec3 vON;
void main(){
  vec3 p=aP; float x=abs(p.x), sh=uGait.y; int s=p.x<0.?0:1;
  // How much of this point belongs to an arm: a line runs from the armpit down past the hip.
  float in0=mix(sh+.030,sh-.016,smoothstep(1.02,1.28,p.y));
  float wide=mix(.006,.045,smoothstep(1.16,1.32,p.y));
  float arm=smoothstep(in0-wide,in0+wide,x)*step(.70,p.y)*step(p.y,1.47);
  bool hand=aM.x<.5&&p.y<1.3; if(hand) arm=1.;
  if(aM.x>4.5&&p.y>1.03||aM.x>7.5) arm=0.; // metal, belt, hose, glass and loose cloth
  float leg=smoothstep(.965,.800,p.y)*(1.-step(.5,arm))*step(aM.x,7.5);
  mat4 m;
  if(arm>0.){
    int b=9+s*4;
    float el=smoothstep(1.175,1.055,p.y), wr=smoothstep(.905,.860,p.y);
    m=uB[b]*(1.-el)+uB[b+1]*el; m=m*(1.-wr)+uB[b+2]*wr;
    if(hand){ vec3 q=vec3(x,p.y,p.z)-vec3(uGait.z,.880,uGait.w); float f=smoothstep(.074,.100,dot(q,vec3(.1005,-.9745,.2009))); f*=smoothstep(.036,.030,dot(q,vec3(.171,.217,.961))); m=m*(1.-f)+uB[b+3]*f; }
    if(arm<1.){ m=uB[1]*(1.-arm)+m*arm; }
  } else {
    float up=smoothstep(.985,1.235,p.y), hd=smoothstep(1.484,1.496,p.y);
    m=uB[0]*(1.-up)+uB[1]*up; m=m*(1.-hd)+uB[2]*hd;
    if(leg>0.){
      int b=3+s*3; float kn=smoothstep(.565,.425,p.y), ft=smoothstep(.155,.075,p.y);
      mat4 g=uB[b]*(1.-kn)+uB[b+1]*kn; g=g*(1.-ft)+uB[b+2]*ft;
      // The crotch blends both thighs so that it never tears.
      float mid=.5+.5*smoothstep(0.,.045,x)*1.; if(p.y>.74){ g=g*mid+uB[6-s*3]*(1.-mid); }
      m=m*(1.-leg)+g*leg;
    }
  }
  // Breathing lifts the chest a little.
  p.z+=uGait.x*.004*smoothstep(1.05,1.25,p.y)*smoothstep(1.42,1.30,p.y)*step(0.,aN.z)*(1.-arm);
  vO=aP; vON=aN; vC=aC; vM=aM; m=uModel*m; mat3 r=mat3(m); vN=r*aN; vT=r*aT; vP=(m*vec4(p,1)).xyz;
  if(aM.x>7.5&&p.y<1.40){ vec3 g=windAt(vP.xz); float f=smoothstep(1.40,.62,p.y); f*=f; vP.xz+=g.xy*(g.z*.10+sin(uTime*5.+p.y*9.+p.x*14.)*.030*(.3+g.z))*f; }
  if(aM.x>1.5&&aM.x<2.5&&aM.y<=1.){ vec3 g=windAt(vP.xz); float f=aM.y*aM.y*smoothstep(1.74,1.50,p.y+.0)*.5+aM.y*aM.y*.12; vP.xz+=g.xy*(g.z*.045+sin(uTime*7.+p.x*40.)*.008*(.3+g.z))*f; } gl_Position=uVP*vec4(vP,1);
}
