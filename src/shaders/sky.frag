in vec2 vU; uniform mat4 uInvVP; uniform vec4 uPillar[6]; out vec4 o;
void main(){
  vec4 w=uInvVP*vec4(vU*2.-1.,1,1); vec3 d=normalize(w.xyz/w.w-uCam); d.y=abs(d.y);
  if(uUnder>.5){ vec3 r=normalize(w.xyz/w.w-uCam); o=vec4(deepCol()*exp(1.3*r.y),60.); return; }
  vec3 c=skyBase(d);
  // Stars and a pale aurora at night.
  vec2 g=vec2(atan(d.x,d.z)*60.,d.y*70.); vec2 id=floor(g),f=fract(g)-.5; vec2 h=hash2(id);
  float st=step(.86,h.x)*smoothstep(.16,.0,length(f-(h-.5)*.6))*(.5+.5*sin(uTime*2.+h.y*40.));
  c+=uNight*(1.-uStorm)*st*vec3(.7,.9,1.)*smoothstep(.02,.25,d.y)*1.3;
  float az=atan(d.x,-d.z); float au=fbm(vec2(az*3.+uTime*.02,uTime*.05)); float band=smoothstep(.12+au*.35,.16+au*.35,d.y)*exp(-(d.y-.12-au*.35)*7.);
  c+=uNight*band*mix(vec3(.05,.55,.42),vec3(.5,.18,.5),smoothstep(.2,.7,d.y))*.45*(.5+vnoise(vec2(az*40.,uTime*.4)));
  // The ringed moon.
  vec3 md=normalize(vec3(.62,.44,-.66)); vec3 mx=normalize(cross(vec3(.25,1,0),md)),my=cross(md,mx);
  vec2 m=vec2(dot(d,mx),dot(d,my))/.105; float r=length(m); float front=step(0.,dot(d,md));
  float vis=mix(.38,1.,uNight);
  vec2 rg=vec2(m.x,(m.y+m.x*.12)*4.2); float rr=length(rg);
  float ring=smoothstep(1.35,1.42,rr)*smoothstep(2.25,2.1,rr)*(.45+.55*vnoise(vec2(rr*22.,1.)));
  if(front>.5){
    float disc=smoothstep(1.,.975,r); float z=sqrt(max(1.-r*r,0.)); float li=clamp(dot(vec3(m,z),normalize(vec3(-.7,.35,.6))),0.,1.);
    float b=fbm(vec2(m.x*.9,m.y*5.)+2.); vec3 mc=mix(vec3(.95,.72,.56),vec3(.45,.62,.66),b)*(li+.03);
    c=mix(c,c*.4+mc*vis*.75,disc*vis);
    float behind=(m.y+m.x*.12)>0.?1.-disc:1.; c+=ring*behind*vec3(.75,.66,.55)*vis*.5; }
  // Clouds, lit from the sun side.
  if(d.y>.015){ vec2 p=d.xz/(d.y+.14)*1.15+vec2(uTime*.006,uTime*.014); float n=fbm(p*1.3); float n2=fbm((p+uSunDir.xz*.16)*1.3);
    float cov=smoothstep(.50-.30*uStorm,.78-.25*uStorm,n)*smoothstep(.015,.12,d.y); float li=clamp(.55+(n-n2)*3.2,0.,1.);
    li*=1.-.6*uStorm; vec3 cc=mix(uSkyTop*.7+uSkyHor*.18,uSkyHor*.75+uSunCol*.16,li); float s=max(dot(d,uSunDir),0.); cc=mix(cc,cc*vec3(.55,.62,.66),uStorm)+uFlash*n*.9; cc+=uGlow*pow(s,10.)*.6*(1.-cov*.6)*(1.-uStorm);
    c=mix(c,cc,cov*.88); }
  // Lit beacons stand on the horizon as pillars of light: direction x, z, half width, strength (below 0: the Howl's violet).
  for(int i=0;i<6;i++){ vec4 b=uPillar[i]; if(b.w==0.) continue; vec2 f=normalize(d.xz+1e-5); float al=dot(f,b.xy); if(al<=0.) continue; float off=abs(f.x*b.y-f.y*b.x); float up=exp(-d.y*(b.w<0.?3.:4.5));
    float g=(exp(-off*off/(b.z*b.z))+.22*exp(-off/(b.z*5.)))*up*abs(b.w); c+=g*(b.w<0.?vec3(.55,.28,1.1)*(.6+.4*sin(uTime*7.+d.y*30.)):vec3(1.5,.95,.45))*(.22+uNight*.5); }
  float s=dot(d,uSunDir); c+=uSunCol*smoothstep(.9992,.9996,s)*8.*(1.-uNight)*(1.-uStorm);
  o=vec4(c,900.);
}
