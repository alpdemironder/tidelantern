in vec3 vP; in vec3 vN; in vec2 vU; in vec3 vC; flat in float vL; in vec2 vE; in vec2 vDmg; in vec3 vO;
uniform float uClip, uGhost; uniform vec3 uGhostCol;
out vec4 o;
void main(){
  if(uClip>.5&&vP.y<0.) discard;
  vec3 V=normalize(uCam-vP), N=normalize(vN);
  if(uGhost>1.5){ // The sheet of light in a gate: arms that wind inward, brightest at the rim.
    vec2 q=vO.xy; float r=length(q), a=atan(q.y,q.x), k=vE.x, w=a*3.+log(r+.06)*5.+uTime*(1.1+k*1.6);
    float n=vnoise(vec2(cos(a),sin(a))*2.2+vec2(r*5.+uTime*.7,uTime*.23)), arm=pow(.5+.5*sin(w+n*3.),3.);
    float rim=smoothstep(.72,1.,r), core=exp(-r*r*9.);
    vec3 col=mix(vec3(.08,.55,.62),vec3(.55,1.,.86),arm*.7+rim*.3)*(arm*(.28+.5*r)+rim*.55+n*.10+core*(.15+k*.9));
    o=vec4(col*k*(.35+.65*abs(dot(N,V))),1.); return; }
  if(uGhost>.5){ float f=pow(1.-abs(dot(N,V)),2.); float s=.5+.5*sin((vP.x+vP.y+vP.z)*26.-uTime*5.);
    o=vec4(uGhostCol*(.5+f*1.8+smoothstep(.7,1.,s)*.8),.28+f*.5+smoothstep(.75,.95,s)*.25); return; }
  if(dot(N,V)<0.) N=-N;
  float fur=vL>16.95&&vL<17.95?(vL-17.)/.9:-1.;
  if(fur>.02){ vec2 g=vU*105.; vec2 q=fract(g)-.5; float r=hash1(floor(g)); if(length(q)>.62*(1.-fur*.85)||r<fur*.72) discard; }
  float lay=vL<17.95?min(vL,17.):vL; vec4 ta=texture(uAlb,vec3(vU,lay)), tn=texture(uNrm,vec3(vU,lay));
  vec3 alb=ta.rgb*ta.rgb*vC; float metal=ta.a, rough=clamp(tn.z,.06,1.), ao=mix(.45,1.,tn.w);
  // Tangent frame from screen derivatives.
  vec3 dx=dFdx(vP),dy=dFdy(vP); vec2 ux=dFdx(vU),uy=dFdy(vU);
  vec3 a=cross(dy,N),b=cross(N,dx); vec3 T=a*ux.x+b*uy.x,B=a*ux.y+b*uy.y;
  float inv=inversesqrt(max(max(dot(T,T),dot(B,B)),1e-20)); vec2 q=tn.xy*2.-1.;
  N=normalize(N*sqrt(max(1.-dot(q,q),.05))+T*inv*q.x+B*inv*q.y);
  daylight(vP+normalize(vN)*.45);
  // Wet band near the water line.
  float wet=smoothstep(.45,-.05,vP.y)*(1.-gDry); alb*=mix(1.,.5,wet); rough=mix(rough,.16,wet*.8);
  if(uStorm>.05){ float w=uStorm*smoothstep(.3,.9,N.y)*.8; alb*=1.-.3*w; rough=mix(rough,.14,w); }
  float dm=vDmg.x; vec3 em=vec3(0);
  if(dm>.01){ float c=vnoise(vO.xz*5.+3.)*.6+vnoise(vO.xz*13.)*.4; float m=smoothstep(1.-dm,1.12-dm,c+.05);
    alb=mix(alb,vec3(.02,.025,.03),m*.85); rough=mix(rough,.9,m); em+=vec3(1.,.28,.12)*smoothstep(.06,.0,abs(c+.05-(1.05-dm)))*.8*dm; }
  float glassy=vL>4.5&&vL<5.5&&vE.x<.9?1.:0.; vec3 inner=vec3(0);
  if(glassy>.5){ // Fake depth: streaks and flaws seen inside, bright grazing edges.
    vec3 p=vO-normalize(V)*.35; float st=fbm(vec2(p.x+p.z,p.y*.35)*3.2), fl=smoothstep(.70,.74,vnoise(p.xy*3.+p.z*2.)); float f=pow(1.-max(dot(N,V),0.),2.5);
    alb*=.35+st*.7; vec3 through=skyBase(normalize(-V+N*-.35+vec3(0,.25,0))); inner=vC*(through*(.25+.45*st)+uSunCol*pow(max(dot(-V,uSunDir),0.),3.)*.35*st)+(uSkyHor+uSunCol*.05)*(f*.8+fl*.12); }
  vec3 c=shade(vP,N,V,alb,rough,metal,ao)+inner*gOpen;
  bool leafy=vL>6.5&&vL<7.5, living=vL>13.5&&vL<14.5||fur>=0.;
  // Light through leaves; soft red scatter in hide; a halo on fur.
  if(leafy) c+=alb*vec3(1.15,1.25,.45)*uSunCol*shadowAt(vP+N*.05)*(pow(max(dot(-V,uSunDir),0.),2.)*.38+max(dot(-N,uSunDir),0.)*.16);
  if(living) c+=gOpen*alb*vec3(1.,.55,.35)*uSunCol*.05*smoothstep(-.4,.4,dot(N,uSunDir));
  if(fur>=0.) c+=gOpen*alb*(uSkyHor*.6+uSunCol*.14*max(dot(-V,uSunDir)*.5+.5,0.))*pow(1.-abs(dot(N,V)),3.);
  if(vE.x>.94&&vE.x<.96&&vL>4.5&&vL<5.5){ c=shade(vP,N,V,vC,.08,0.,1.); c+=skyBase(reflect(-V,N))*.06*gOpen; }
  else c+=vC*vE.x*(vL>5.5&&vL<6.5?ta.rgb*ta.rgb:vec3(1))+em;
  c=mix(c,vec3(1.6,1.1,.7),vE.y*.6);
  c=aerial(c,vP);
  o=vec4(min(c,vec3(60)),length(vP-uCam));
}
