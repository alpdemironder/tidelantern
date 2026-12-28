uniform sampler2DArray uAlb, uNrm;
uniform sampler2DShadow uShadow;
uniform sampler2DShadow uShadowB;
uniform mat4 uShadowM, uShadowMB;
uniform float uBias;
// Daylight in dug ground: a box of cubic metres round the camera (corner, on), red for light, green where no sea can be.
uniform sampler3D uCave; uniform vec4 uCaveAt;
float gOpen=1.,gDry=0.,gFar=1.; bool gSeen=false;
void daylight(vec3 p){ gSeen=true; gOpen=gFar; gDry=1.-gFar; if(uCaveAt.w<.5) return; vec3 q=(p-uCaveAt.xyz)/vec3(40,24,40); vec3 e=min(q,1.-q)*vec3(40,24,40); float k=min(min(e.x,e.y),e.z); if(k<=0.) return;
  vec2 t=texture(uCave,q.xzy).rg; k=smoothstep(0.,2.5,k); gOpen=mix(gOpen,t.r,k); gDry=mix(gDry,t.g,k); }
uniform vec4 uLP[8]; uniform vec3 uLC[8]; uniform int uLN;
float shadowAt(vec3 wp){
  vec3 s=(uShadowM*vec4(wp,1)).xyz*.5+.5;
  if(any(lessThan(s,vec3(.01)))||any(greaterThan(s,vec3(.99)))){
    // Wide second cascade for islands and distant shapes.
    s=(uShadowMB*vec4(wp,1)).xyz*.5+.5; if(any(lessThan(s,vec3(0)))||any(greaterThan(s,vec3(1)))) return 1.;
    float e=1./float(textureSize(uShadowB,0).x); return .5*(texture(uShadowB,vec3(s.xy+vec2(-.6,.4)*e,s.z-.0006))+texture(uShadowB,vec3(s.xy+vec2(.6,-.4)*e,s.z-.0006))); }
  float e=1.2/float(textureSize(uShadow,0).x), r=0.;
  r+=texture(uShadow,vec3(s.xy+vec2(-.5,-1.2)*e,s.z)); r+=texture(uShadow,vec3(s.xy+vec2(1.2,-.5)*e,s.z));
  r+=texture(uShadow,vec3(s.xy+vec2(.5,1.2)*e,s.z)); r+=texture(uShadow,vec3(s.xy+vec2(-1.2,.5)*e,s.z));
  return r*.25;
}
float caustic(vec2 q){ float a=textureLod(uNrm,vec3(q*.16+uTime*vec2(.03,.02),12.),1.).w,b=textureLod(uNrm,vec3(q.yx*.19-uTime*vec2(.02,.03),12.),1.).w; return .50+3.6*pow(max(1.-abs(a-b)*5.,0.),6.); }
vec3 brdf(vec3 N,vec3 V,vec3 L,vec3 alb,float rough,float metal){
  vec3 H=normalize(V+L); float nl=max(dot(N,L),0.),nv=max(dot(N,V),1e-3),nh=max(dot(N,H),0.),vh=max(dot(V,H),0.);
  float a=rough*rough,a2=a*a; float d=nh*nh*(a2-1.)+1.; float D=a2/(PI*d*d+1e-6);
  float k=(rough+1.)*(rough+1.)/8.; float G=1./((nl*(1.-k)+k)*(nv*(1.-k)+k));
  vec3 F0=mix(vec3(.04),alb,metal); vec3 F=F0+(1.-F0)*pow(1.-vh,5.);
  return ((1.-F)*(1.-metal)*alb/PI + min(D*G*.25,30.)*F)*nl;
}
vec3 shade(vec3 P,vec3 N,vec3 V,vec3 alb,float rough,float metal,float ao){
  if(!gSeen) daylight(P+N*.55);
  float sh=shadowAt(P+N*uBias); vec3 sun=uSunCol*smoothstep(.02,.30,gOpen);
  if(P.y<.25&&gDry<.99){ vec2 q=P.xz-uSunDir.xz/max(uSunDir.y,.2)*P.y; float k=smoothstep(.25,-.25,P.y)*(1.-gDry); sun*=mix(vec3(1),caustic(q)*exp(P.y*vec3(.22,.07,.06)),k); }
  vec3 c=brdf(N,V,uSunDir,alb,rough,metal)*sun*sh;
  for(int i=0;i<uLN;i++){ vec3 l=uLP[i].xyz-P; float d2=dot(l,l); float r=uLP[i].w; float f=clamp(1.-d2/(r*r),0.,1.);
    c+=brdf(N,V,normalize(l),alb,rough,metal)*uLC[i]*f*f/(d2+.25); }
  vec3 up=skyBase(vec3(0,1,0))*1.1+uSkyHor*.35, dn=vec3(.03,.09,.10)*(uSkyHor+uSkyTop);
  vec3 amb=mix(dn,up,N.y*.5+.5);
  vec3 F0=mix(vec3(.04),alb,metal); float nv=max(dot(N,V),0.);
  vec3 F=F0+(max(vec3(1.-rough),F0)-F0)*pow(1.-nv,5.);
  vec3 R=reflect(-V,N); vec3 env=mix(skyBase(normalize(vec3(R.x,abs(R.y)*mix(1.,.6,rough)+.02,R.z))),amb,rough*.7);
  if(R.y<0.) env*=mix(.35,1.,smoothstep(-.6,0.,R.y));
  if(P.y<0.) amb*=mix(exp(P.y*vec3(.20,.06,.05)),vec3(1),gDry);
  // Under the ground only a trace of light is left.
  amb=amb*gOpen+vec3(.0065,.0085,.011)*(1.-gOpen)*(.6+.4*N.y); env*=gOpen;
  return c+(amb*alb*(1.-metal)*(1.-F)+env*F)*ao;
}
vec3 aerial(vec3 c,vec3 P){ vec3 d=P-uCam; float l=length(d);
  if(uUnder>.5) return c*exp(-l*vec3(.11,.050,.045))+deepCol()*exp(1.3*d.y/max(l,.1))*(1.-exp(-l*.085));
  float f=(1.-exp(-l*l*.000050*(1.+uStorm*2.)))*gOpen;
  return mix(c,skyBase(normalize(vec3(d.x,max(d.y,0.)+l*.03,d.z))),f); }
