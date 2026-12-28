in vec3 vP; in vec3 vN; in vec3 vC; in vec2 vM; in vec3 vT; in vec3 vO; in vec3 vON; uniform float uClip; uniform vec4 uSkin, uWear; out vec4 o;
float n3(vec3 p){ vec3 i=floor(p),f=fract(p); f=f*f*(3.-2.*f); float a=mix(mix(hash1(i.xy+i.z*17.3),hash1(i.xy+vec2(1,0)+i.z*17.3),f.x),mix(hash1(i.xy+vec2(0,1)+i.z*17.3),hash1(i.xy+vec2(1,1)+i.z*17.3),f.x),f.y);
  i.z+=1.; float b=mix(mix(hash1(i.xy+i.z*17.3),hash1(i.xy+vec2(1,0)+i.z*17.3),f.x),mix(hash1(i.xy+vec2(0,1)+i.z*17.3),hash1(i.xy+vec2(1,1)+i.z*17.3),f.x),f.y); return mix(a,b,f.z); }
// Perturbs a normal from the screen-space slope of a height value.
vec3 bump(vec3 N,float h){ vec3 dx=dFdx(vP),dy=dFdy(vP); vec3 a=cross(dy,N),b=cross(N,dx); float d=dot(dx,a); vec3 g=sign(d)*(dFdx(h)*a+dFdy(h)*b); return normalize(abs(d)*N-g); }
float seg(vec2 p,vec2 a,vec2 b){ p-=a; b-=a; return length(p-b*clamp(dot(p,b)/dot(b,b),0.,1.)); }
// Badges sewn on the chest: star, wave, anchor, sun, fish. Below 0 is inside.
float badge(int k,vec2 p){
  if(k==1){ float a=atan(p.x,p.y),s=6.2832/5.; a=mod(a+s*.5,s)-s*.5; vec2 q=length(p)*vec2(cos(a),abs(sin(a))); vec2 u=vec2(.040,0.),v=.017*vec2(cos(s*.5),sin(s*.5)); vec2 e=v-u; return dot(q-u,normalize(vec2(-e.y,e.x)))*-1.; }
  if(k==2){ float w=.007*sin(p.x*110.); return max(min(min(abs(p.y-w-.018),abs(p.y-w)),abs(p.y-w+.018))-.0042,abs(p.x)-.040); }
  if(k==3){ float d=min(abs(length(p-vec2(0,.030))-.008)-.003,seg(p,vec2(0,.022),vec2(0,-.034))-.0038); d=min(d,seg(p,vec2(-.016,.010),vec2(.016,.010))-.0034); return min(d,max(abs(length(p-vec2(0,-.004))-.031)-.0040,p.y+.012)); }
  if(k==4){ float a=atan(p.y,p.x); return min(length(p)-.017,max(abs(length(p)-.031)-.009,abs(sin(a*4.))*length(p)-.0055)); }
  vec2 q=abs(p-vec2(.006,0)); return min(max(length(vec2(q.x,q.y+.020))-.036,-p.x-.026),max(abs(p.y)-(-.018-p.x)*.8,max(-p.x-.042,p.x+.020)));
}
vec3 lightAll(vec3 N,vec3 V,vec3 alb,float rough,float ao){ return shade(vP,N,V,alb,rough,0.,ao); }
void main(){
  if(uClip>.5&&vP.y<0.) discard;
  vec3 N=normalize(vN),V=normalize(uCam-vP); int m=int(vM.x+.5); bool glove=m==0&&vM.y>1.; if(glove) m=4; vec3 c; float dist=length(vP-uCam); float near=smoothstep(3.,.6,dist);
  if(m!=2&&dot(N,V)<0.) N=-N;
  daylight(vP+N*.35);
  if(m==0){
    // Skin: pores, mottling, freckles, then light bleeding red past the shadow edge.
    float pore=n3(vO*1500.), fine=n3(vO*620.); float mott=n3(vO*95.)*.6+n3(vO*240.)*.4;
    vec3 alb=vC*(.90+.20*mott); alb=mix(alb,alb*vec3(1.05,.90,.88),n3(vO*42.)*.5);
    float fk=smoothstep(.70,.80,n3(vO*vec3(430.,430.,300.)))*smoothstep(1.55,1.585,vO.y)*smoothstep(1.665,1.62,vO.y)*step(.03,vO.z); alb*=mix(vec3(1),vec3(.62,.45,.36),fk*uSkin.x);
    // Forehead lines and crow's feet.
    float ln=sin(vO.y*620.+sin(vO.x*70.)*.8)*smoothstep(1.640,1.652,vO.y)*smoothstep(1.682,1.670,vO.y)*smoothstep(.045,.025,abs(vO.x))*step(.05,vO.z);
    float cf=sin((vO.y-1.609)*1900./(1.+abs(abs(vO.x)-.045)*60.))*smoothstep(.0445,.050,abs(vO.x))*smoothstep(.066,.056,abs(vO.x))*smoothstep(.013,.006,abs(vO.y-1.609))*step(.03,vO.z);
    float h=(pore*.00009+fine*.00012)*near+(ln*.00028+cf*.00022)*max(uSkin.y-.35,0.)*1.5; vec3 B=bump(N,h);
    float rough=clamp(vM.y+.10*(pore-.5),.2,.8); float dark=1.-smoothstep(.05,.5,dot(vC,vec3(.33)));
    c=lightAll(B,V,alb,rough,1.);
    float sh=shadowAt(vP+N*uBias), nl=dot(N,uSunDir); vec3 wrap=max((vec3(nl)+vec3(.42,.16,.09))/(1.+vec3(.42,.16,.09)),0.)-max(nl,0.);
    vec3 bleed=alb*vec3(1.,.42,.30)*(uSunCol*gOpen)/PI*wrap*sh;
    for(int i=0;i<uLN;i++){ vec3 l=uLP[i].xyz-vP; float d2=dot(l,l),r=uLP[i].w,f=clamp(1.-d2/(r*r),0.,1.); float q=dot(N,normalize(l)); bleed+=alb*vec3(1.,.42,.30)*uLC[i]*f*f/(d2+.25)/PI*(max((vec3(q)+vec3(.42,.16,.09))/(1.+vec3(.42,.16,.09)),0.)-max(q,0.)); }
    c+=bleed*.60;
    if(uSkin.z>.5) c+=alb*((uSunCol*gOpen)*.075*(.6+.4*N.z)+(uSkyHor*gOpen)*.30); // light bouncing about inside the helmet
    // Thin ears glow when lit from behind.
    c+=vC*vec3(1.,.22,.10)*(uSunCol*gOpen)*pow(max(dot(-V,uSunDir),0.),2.)*smoothstep(.070,.082,abs(vO.x))*step(1.55,vO.y)*.35;
    c+=((uSkyHor*gOpen)*.5+(uSunCol*gOpen)*.05)*pow(1.-max(dot(N,V),0.),4.)*.10;
  } else if(m==6){
    // Beaten metal with sea wear in the hollows; enamel is not metallic.
    float a=n3(vO*38.)*.6+n3(vO*120.)*.4, d=n3(vO*75.); float ena=step(.6,min(vC.r,vC.b)); float pat=smoothstep(.62,.88,a)*(1.-ena)*step(.12,vC.r); float dull=smoothstep(.10,.12,vC.r);
    vec3 alb=vC*(.72+.45*a); alb=mix(alb,vec3(.11,.27,.22),pat*.75*step(.02,vC.r-vC.b)); alb=mix(alb,vec3(.16,.06,.025),ena*smoothstep(.72,.80,a)); float rough=clamp(vM.y+.22*a-.08+pat*.35,.12,.9);
    c=shade(vP,bump(N,(d*.0010+a*.0008)*near),V,alb,rough,(1.-ena)*(1.-pat*.8),1.);
  } else if(m==7){
    // Smoked glass: nothing shows through, only sky, sea and lamps mirrored in it.
    float f=.10+.90*pow(1.-abs(dot(N,V)),4.); vec3 R=reflect(-V,N); vec3 sky=skyBase(vec3(R.x,abs(R.y)+.03,R.z))*mix(.35,1.,smoothstep(-.15,.15,R.y));
    c=shade(vP,N,V,vec3(.006,.010,.012)*vC,.10,0.,1.)+sky*f*.8*vC+(vC-1.)*max((uSkyHor*gOpen),0.)*.05*step(1.01,max(vC.r,vC.b))+(uSunCol*gOpen)*pow(max(dot(R,uSunDir),0.),220.)*3.;
  } else if(m==1){
    c=lightAll(N,V,vC,.055,.85); vec3 R=reflect(-V,N); c+=skyBase(vec3(R.x,abs(R.y)+.05,R.z))*.05;
  } else if(m==2){
    // Hair: two shifted highlights along the strand, plus light passing through.
    vec3 T=normalize(vT); float j=hash1(floor(vO.xz*900.))-.5; vec3 c0=vC;
    float sh=shadowAt(vP+N*uBias); vec3 acc=vec3(0);
    for(int i=-1;i<uLN;i++){ vec3 L,col; if(i<0){ L=uSunDir; col=(uSunCol*gOpen)*sh; } else { vec3 l=uLP[i].xyz-vP; float d2=dot(l,l),r=uLP[i].w,f=clamp(1.-d2/(r*r),0.,1.); L=normalize(l); col=uLC[i]*f*f/(d2+.25); }
      vec3 H=normalize(L+V); vec3 T1=normalize(T+N*(-.10+j*.12)),T2=normalize(T+N*(.14+j*.16)); float a=dot(T1,H),b=dot(T2,H); float s1=pow(max(1.-a*a,0.),90.),s2=pow(max(1.-b*b,0.),22.);
      float tl=dot(T,L); float df=sqrt(max(1.-tl*tl,0.))*(.35+.65*max(dot(N,L)*.7+.3,0.)); float lit=smoothstep(-.35,.35,dot(N,L));
      acc+=col*lit*(c0*df*.42+vec3(.030)*s1+c0*.55*s2+c0*pow(max(dot(-V,L),0.),6.)*.7); }
    c=acc+c0*((uSkyTop*gOpen)*1.3+(uSkyHor*gOpen)*.55)*(.45+.55*max(N.y,0.));
    c+=skyBase(reflect(-V,N))*.012;
  } else {
    // Cloth and leather: weave, seams, straps and wear drawn from body position.
    vec3 alb=vC; float rough=glove?.55:vM.y,h=0.,metal=0.; vec3 q=vO; vec3 an=abs(vON); vec2 uv=an.x>max(an.y,an.z)?q.zy:an.y>an.z?q.xz:q.xy;
    float w=near; float worn=n3(q*24.)*.6+n3(q*70.)*.4;
    if(m==3){
      int k=int(uWear.w+.5); float ax=abs(q.x),arm=smoothstep(.198,.203,ax)*step(.86,q.y),on=0.;
      if(k==1) on=arm; else if(k==2) on=smoothstep(-.06,.06,sin(q.y*62.)); else if(k==3) on=smoothstep(-.0012,.0012,q.x);
      else if(k==4) on=smoothstep(.024,.022,abs(q.z+.004))*step(.12,ax); else if(k==5) on=smoothstep(.981,.979,q.y)*(1.-arm);
      alb=mix(alb,uWear.rgb,on);
      int e=int(uSkin.w+.5); if(e>0&&q.z>0.&&ax<.07){ float d=badge(e,q.xy-vec2(0.,1.140)); float ringd=length(q.xy-vec2(0.,1.140))-.056; alb=mix(alb,vec3(.030,.055,.062),smoothstep(.0012,-.0012,ringd)); alb=mix(alb,vec3(.62,.50,.27),max(smoothstep(.0010,-.0010,d),smoothstep(.0022,.0010,abs(ringd)))); }
    }
    if(m==3||m==4||m==8){
      vec2 g=uv*(m==3?3100.:2600.); float wv=sin(g.x+g.y*(m==4?1.:0.))*.5+sin(g.y)*.5*float(m==3); h+=wv*.00004*w; alb*=.84+.32*worn; alb*=1.+.07*wv*w; rough+=.06*worn;
      alb=mix(alb,alb*1.35+.012,smoothstep(.62,.85,worn)*.5);
    }
    if(m==3){
      // Heavy canvas: side and inner-leg seams, sewn knee patches, salt and rust marks.
      float ax=abs(q.x); float sm=smoothstep(.0022,.0007,abs(q.z+.004))*step(.09,ax)*step(q.y,1.30); vec2 kp=vec2(abs(ax-.098)-.056,abs(q.y-.50)-.082); float kb=max(kp.x,kp.y); float fr=step(0.,q.z);
      float edge=smoothstep(.0022,.0006,abs(kb))*fr, st=smoothstep(.0014,.0005,abs(kb+.006))*step(.4,fract((q.x+q.y)*120.))*fr; float front=smoothstep(.0022,.0007,ax)*fr*step(q.y,1.31);
      float seam=max(max(sm,edge),front); alb*=1.-.42*seam; h-=seam*.0009; h+=smoothstep(.002,-.002,kb)*fr*.0016; alb*=1.-.12*smoothstep(.002,-.002,kb)*fr; alb=mix(alb,alb*1.7+.03,st*.7);
      float grime=smoothstep(.35,.85,n3(q*vec3(9.,5.,9.))*.7+worn*.4); alb*=1.-.38*grime; alb=mix(alb,vec3(.20,.075,.028)*(.5+worn),smoothstep(1.31,1.23,q.y)*smoothstep(1.16,1.24,q.y+.05*n3(q*vec3(60.,3.,60.)))*.35*n3(q*vec3(70.,4.,70.)));
      alb*=mix(.62,1.,smoothstep(.17,.42,q.y));
    } else if(m==4||m==8){ h+=sin(q.y*700.)*.0002; }
    else { float cr=n3(q*vec3(150.,220.,150.)); alb*=.70+.55*worn; h+=cr*.0004; float lace=smoothstep(.004,.002,abs(fract(q.y*42.)-.5)/42.)*step(.10,q.z+.13)*smoothstep(.030,.024,abs(abs(q.x)-.102))*step(.10,q.y)*step(q.y,.27)*step(0.,q.z); alb=mix(alb,vec3(.50,.42,.30),lace); h+=lace*.002; rough=mix(rough,.8,lace); }
    vec3 B=bump(N,h); float ao=mix(.55,1.,smoothstep(.0,.08,abs(q.y-.86)))*1.; c=shade(vP,B,V,alb,rough,metal,1.);
    if(m!=5) c+=alb*((uSkyHor*gOpen)*.7+(uSunCol*gOpen)*.10)*pow(1.-max(dot(B,V),0.),3.)*.55; // cloth fuzz
  }
  o=vec4(aerial(c,vP),dist);
}
