in vec3 vP; in vec2 vS; uniform sampler2D uRefl, uShore; uniform vec2 uRes; uniform float uSpeed; uniform vec4 uStacks[4]; out vec4 o;
void main(){
  // The sea stays out of what is dug into dry land.
  if(uIsle.z>.5&&coveredAt(vP.xz-uIsle.xy)>1.5) discard;
  vec3 V=uCam-vP; float dist=length(V); V/=dist; vec2 q=vP.xz-uDrift.xz;
  vec2 n1=texture(uNrm,vec3(q*.11+uTime*vec2(.012,.02),12.)).xy*2.-1., n2=texture(uNrm,vec3(q.yx*.31-uTime*vec2(.03,.017),12.)).xy*2.-1.,n3=texture(uNrm,vec3(q*.027+uTime*.004,12.)).xy*2.-1.;
  float fade=1./(1.+dist*.02); vec2 sl=vS+(n1*.32+n2*.26*fade+n3*.22)*mix(.6,1.,fade);
  vec3 N=normalize(vec3(-sl.x,1.,-sl.y));
  if(uUnder>.5){ // Looking up: Snell's window with total reflection outside it.
    vec3 R=refract(-V,-N,1.33); float k=smoothstep(0.,.35,length(R)>0.?R.y:0.); vec3 c=mix(deepCol()*1.5,skyBase(normalize(R+vec3(0,.02,0)))*vec3(.55,.9,.9)+uSunCol*pow(max(dot(R,uSunDir),0.),90.)*2.5,k);
    o=vec4(min(aerial(c,vP),vec3(30)),dist); return; }
  float nv=max(dot(N,V),.02); float F=.02+.98*pow(1.-nv,5.); F=mix(F,min(F,.72),smoothstep(20.,200.,dist));
  // Planar reflection, pushed around by the wave normal.
  vec2 uv=gl_FragCoord.xy/uRes; uv+=vec2(-sl.x,-abs(sl.y)*.8)*.11*min(1.,14./dist+.12); uv=clamp(uv,.002,.998);
  vec3 refl=min(texture(uRefl,uv).rgb,vec3(2.2));
  float sh=shadowAt(vP+vec3(0,.05,0));
  vec2 dk=deckP(vP.xz); float shore=texture(uShore,dk/48.+.5).r*4.; if(any(greaterThan(abs(dk),vec2(23.5)))) shore=4.;
  float rk=9.; for(int i=0;i<4;i++) rk=min(rk,length(vP.xz-uStacks[i].xy)-uStacks[i].z);
  float ih=isleH(vP.xz-V.xz*.0), depth=vP.y-ih; float near=min(min(shore,rk),max(depth*2.2,0.));
  vec3 light=uSunCol*max(uSunDir.y+.15,0.)*.5+uSkyTop*1.4+uSkyHor*.45;
  vec3 deep=vec3(.006,.050,.066), shal=vec3(.03,.24,.22);
  float back=pow(max(dot(V,-normalize(vec3(uSunDir.x,.0,uSunDir.z))),0.),3.);
  float crest=clamp(vP.y*2.6+.35,0.,1.);
  vec3 body=mix(deep,shal,crest*(.22+.6*back)+.35*exp(-max(near,0.)*1.6))*light*mix(.45,1.,sh);
  if(ih>-9.){ // Shallows: the sea bed seen through the water, bent by the waves.
    vec2 g=vP.xz-V.xz/max(V.y,.25)*min(depth,3.)*.55-sl*.6*min(depth,1.5); vec3 a=texture(uAlb,vec3((g-uIsle.xy)*.23,13.)).rgb; float path=depth*(1.+.6/max(V.y,.3));
    vec3 bed=a*a*SOIL[biome()]*(uSunCol*max(uSunDir.y,.1)*.42*sh*caustic(g)+uSkyTop*.9+uSkyHor*.35)*exp(-path*vec3(.55,.13,.12)); body=mix(body,bed+body*(1.-exp(-path*.25)),exp(-path*.16)); }
  vec3 H=normalize(V+uSunDir); float sp=pow(max(dot(N,H),0.),420.)*6.+pow(max(dot(N,H),0.),70.)*.16;
  vec3 c=mix(body,refl,F)+uSunCol*sp*sh*.6;
  for(int i=0;i<uLN;i++){ vec3 l=uLP[i].xyz-vP; float d2=dot(l,l),r=uLP[i].w; float f=clamp(1.-d2/(r*r),0.,1.); l=normalize(l);
    c+=uLC[i]*f*f*(shal*.12/(d2*.2+1.)*max(l.y,0.)+pow(max(dot(N,normalize(V+l)),0.),160.)*.5/(d2*.15+1.)); }
  // Foam: a lapping ring round solid things plus loose streaks on the crests.
  float fn=fbm(q*2.3+n1*.5), lap=.5+.5*sin(near*7.-uTime*1.8+fn*5.);
  float foam=smoothstep(.75,.0,near)*smoothstep(.45,1.,fn+lap*.35)*.85+smoothstep(.72,.95,crest+fn*.35)*.35*smoothstep(.45,.7,fn);
  // Waves breaking up the beach.
  float sw=sin(depth*3.2+uTime*1.1+fbm(q*.35)*5.)*.5+.5; foam=max(foam,smoothstep(1.5,.0,depth)*smoothstep(.55,.95,sw)*smoothstep(.25,.65,fn)*.9);
  // Wake: two spreading lines and a churned strip between them.
  if(dk.y>-3.&&uSpeed>.9){ float z=dk.y+2.,wd=2.2+z*.30,ed=abs(abs(dk.x)-wd),f=exp(-z/(6.*uSpeed)); foam=max(foam,(smoothstep(.40+z*.022,.0,ed)*.8+smoothstep(wd,wd*.3,abs(dk.x))*.45*exp(-z/(2.2*uSpeed)))*f*smoothstep(.34,.70,fn)*smoothstep(.9,3.2,uSpeed)*1.15*step(.0,shore-.05)); }
  if(uPool.z>.5){ vec2 v=vP.xz-uPool.xy; float d=length(v); if(d<54.){ float a=atan(v.y,v.x); float sp2=sin(a*3.-log(max(d,.6))*7.+uTime*2.6)*.5+.5; float k=smoothstep(54.,8.,d); foam=max(foam,smoothstep(.62,1.,sp2*.7+fn*.55)*k*.9); c=mix(c,deep*light*.5,smoothstep(16.,2.,d)*.85); } }
  foam+=uStorm*smoothstep(.55,1.,crest+fn*.4)*smoothstep(.4,.7,fn)*.5;
  c=mix(c,(light*.55+uSunCol*.06*sh)*vec3(.85,.95,.92),clamp(foam,0.,.85));
  c=aerial(c,vP); o=vec4(min(c,vec3(40)),dist);
}
