// Tileable PBR materials, drawn once at start into two texture arrays.
in vec2 vU; uniform int uMat; layout(location=0) out vec4 oA; layout(location=1) out vec4 oN;
vec2 wr(vec2 i,float p){ return mod(i,p); }
float pn(vec2 u,float p){ u*=p; vec2 i=floor(u),f=fract(u); f=f*f*(3.-2.*f); return mix(mix(hash1(wr(i,p)),hash1(wr(i+vec2(1,0),p)),f.x),mix(hash1(wr(i+vec2(0,1),p)),hash1(wr(i+1.,p)),f.x),f.y); }
float pf(vec2 u,float p){ float a=.5,s=0.; for(int i=0;i<6;i++){ s+=a*pn(u+float(i)*.37,p); p*=2.; a*=.5; } return s; }
vec3 wor(vec2 u,float p){ u*=p; vec2 i=floor(u),f=fract(u); float a=9.,b=9.,id=0.; for(int y=-1;y<2;y++)for(int x=-1;x<2;x++){ vec2 g=vec2(x,y); vec2 h=hash2(wr(i+g,p)+p); float d=length(g+h-f); if(d<a){b=a;a=d;id=h.x;}else if(d<b)b=d; } return vec3(a,b,id); }
float pq(vec2 u,vec2 p){ u*=p; vec2 i=floor(u),f=fract(u); f=f*f*(3.-2.*f); return mix(mix(hash1(mod(i,p)),hash1(mod(i+vec2(1,0),p)),f.x),mix(hash1(mod(i+vec2(0,1),p)),hash1(mod(i+1.,p)),f.x),f.y); }
struct M{ float h; vec3 c; float r,m; };
M mat(vec2 u){
  M o; float n=pf(u,4.), f=pf(u+.31,16.); vec3 w;
  if(uMat==0){ w=wor(u,9.); float dent=smoothstep(0.,.75,w.x); float v=smoothstep(.50,.66,n+f*.20-.08); o.h=.55*dent*.35+v*.10+f*.06;
    vec3 cu=mix(vec3(.78,.40,.24),vec3(.95,.60,.38),f); vec3 ve=mix(vec3(.13,.42,.38),vec3(.32,.66,.56),f); o.c=mix(cu,ve,v*.85); o.r=mix(.30+.25*f,.82,v); o.m=1.-v*.9; }
  else if(uMat==1){ w=wor(u,5.); vec3 w2=wor(u+.2,17.); float cr=smoothstep(.0,.045,w.y-w.x), c2=smoothstep(0.,.06,w2.y-w2.x); o.h=.12*cr+.05*c2+n*.10; float st=smoothstep(.45,.75,n);
    o.c=mix(vec3(.80,.77,.68),vec3(.62,.72,.68),st)*mix(.55,1.,cr)*mix(.82,1.,c2)*(.88+.2*f); o.r=mix(.65,.17+.2*st,cr); o.m=0.; }
  else if(uMat==2){ vec2 g=u*24.; vec2 i=floor(g),q=fract(g)-.5; float chk=mod(i.x+i.y,2.); float a=chk>.5?q.x:q.y,b=chk>.5?q.y:q.x; float s=sqrt(max(1.-a*a*4.2,0.))*(1.-b*b*1.1); o.h=s*.45+f*.05; float t=hash1(wr(chk>.5?vec2(i.x,3.):vec2(7.,i.y),24.));
    vec3 k=mix(vec3(.70,.50,.24),vec3(.52,.52,.26),t); k=mix(k,vec3(.18,.42,.42),step(.80,t)); o.c=k*(.35+.65*s)*(.75+.5*f); o.r=.82; o.m=0.; }
  else if(uMat==3){ w=wor(u,6.); float cr=smoothstep(0.,.10,w.y-w.x); o.h=.35*pf(u,8.)+.14*cr+.08*w.z; o.c=mix(vec3(.15,.17,.20),vec3(.34,.35,.36),f*.7+w.z*.3)*mix(.6,1.,cr); o.c=mix(o.c,vec3(.30,.36,.22),smoothstep(.55,.72,n)*.5); o.r=.78-.2*f; o.m=0.; }
  else if(uMat==4){ float br=pn(vec2(u.x,u.y*1.)*1.,64.)*.5+pn(u,128.)*.5; float ru=smoothstep(.50,.68,n+f*.15); o.h=.05*br+ru*.12*f; o.c=mix(vec3(.30,.34,.38)*(.8+.3*br),vec3(.40,.20,.12)*(.6+f),ru*.75); o.r=mix(.40,.88,ru); o.m=1.-ru*.8; }
  else if(uMat==5){ w=wor(u,4.); o.h=w.x*.12; o.c=vec3(.9); o.r=.08+.08*f; o.m=0.; }
  else if(uMat==6){ w=wor(u,8.); vec3 w2=wor(u,40.); float sp=smoothstep(.30,.18,w.x)*step(.45,w.z); o.h=.05*w2.x+n*.06; o.c=mix(mix(vec3(.16,.17,.33),vec3(.30,.28,.48),n),vec3(.25,.95,.80),sp); o.r=.28+.2*f; o.m=0.; }
  else if(uMat==7){ float v=abs(fract(u.x*2.)-.5)*2.; float s=abs(fract(u.y*8.+v*1.)-.5)*2.; float ve=max(smoothstep(.10,.0,v),smoothstep(.14,.0,s)*.6); o.h=ve*.22+f*.04; o.c=mix(vec3(.30,.46,.22),vec3(.44,.60,.27),n)*(1.+ve*.35); o.r=.42; o.m=0.; }
  else if(uMat==8){ vec2 g=u*40.; float s=.5+.25*(sin(g.x*2.*PI)+sin(g.y*2.*PI)); float seam=smoothstep(.025,.0,abs(fract(u.x*2.)-.5)); o.h=s*.05+n*.12+seam*.10; vec3 k=mix(vec3(.74,.36,.30),vec3(.82,.48,.36),n); o.c=k*(.82+.2*s)*(1.-seam*.3); o.r=.86; o.m=0.; }
  else if(uMat==9){ o.h=.25*f+.2*n; o.c=mix(vec3(.24,.34,.20),vec3(.48,.50,.24),f)*(.6+.6*n); o.r=.9; o.m=0.; }
  else if(uMat==10){ w=wor(u,12.); o.h=.12*w.x+f*.05+.1*n; o.c=mix(vec3(.24,.32,.36),vec3(.36,.42,.42),n)*(.7+.4*w.x); o.r=.62; o.m=0.; }
  else if(uMat==11){ float a=fract(u.x*4.+u.y*4.); float s=sqrt(max(1.-(a*2.-1.)*(a*2.-1.),0.)); o.h=s*.35+f*.04; o.c=vec3(.66,.60,.46)*(.3+.7*s)*(.75+.5*f); o.r=.85; o.m=0.; }
  else if(uMat==13){ float rp=sin((u.y*14.+pn(u,5.)*1.6+pn(u+.4,11.)*.5)*2.*PI)*.5+.5; float g=pn(u,256.); o.h=rp*.10+n*.12+g*.03; float sh=step(.985,wor(u,26.).z)*smoothstep(.30,.22,wor(u,26.).x); o.c=mix(vec3(.72,.62,.50),vec3(.86,.78,.66),f*.6+g*.4)*(.88+.12*rp); o.c=mix(o.c,vec3(.95,.90,.86),sh); o.r=.86-.3*sh; o.m=0.; }
  else if(uMat==14){ w=wor(u,22.); vec3 w2=wor(u+.3,44.); float e=smoothstep(0.,.16,w.y-w.x); o.h=.16*e*(1.-w.x*.5)+.03*w2.x+n*.05; o.c=vec3(.80)*mix(.52,1.,e)*(.82+.30*w.z*.6+.2*n); o.r=.52+.2*(1.-e); o.m=0.; }
  else if(uMat==15){ vec2 q=vec2(u.x,u.y); float a=pn(vec2(q.x+pn(q,6.)*.08,q.y*.25),24.), b=1.-abs(pf(vec2(q.x*1.,q.y*.25)+.2,12.)*2.-1.); float cr=smoothstep(.45,.95,b); o.h=.30*cr+.14*a+.05*f; o.c=mix(vec3(.24,.19,.15),vec3(.58,.52,.45),cr*.6+a*.35)*(.75+.5*n); o.c=mix(o.c,vec3(.46,.52,.36),smoothstep(.60,.75,n)*.45); o.r=.92; o.m=0.; }
  else if(uMat==16){ float s=pf(vec2(u.x,u.y*3.)*1.,3.), g=pf(u+.6,24.), c2=1.-abs(pf(u+.13,4.)*2.-1.); float crack=smoothstep(.93,.99,c2)*.45; o.h=.42*s+.12*g-.10*crack; o.c=mix(vec3(.34,.33,.32),vec3(.64,.62,.58),s*.8+g*.25)*(.80+.3*g)*(1.-.45*crack); o.c=mix(o.c,vec3(.62,.60,.42),smoothstep(.62,.74,pf(u+.8,9.))*.30); o.r=.88; o.m=0.; }
  else if(uMat==17){ float a=pn(vec2(u.x,u.y*.25),96.); o.h=a*.05; o.c=vec3(.70)*(.72+.45*a)*(.88+.24*n); o.r=.86; o.m=0.; }
  else if(uMat==18){ vec2 g=u*128.; float s=.5+.25*(sin(g.x*2.*PI)+sin(g.y*2.*PI)), sl=pq(u,vec2(10,128))*.5+pq(u+.3,vec2(128,10))*.5; o.h=s*.05+n*.09+sl*.03; o.c=vec3(.93,.92,.89)*(.80+.14*s+.16*sl); o.r=.90; o.m=0.; }
  else if(uMat==19){ float be=pq(u,vec2(5,2))*.05, b=pq(u+vec2(be,0),vec2(22,2)), g=pq(u+vec2(be,0),vec2(120,6)), k=pq(u+vec2(be,.3),vec2(256,24)), r=abs(fract(b*2.6+pq(u,vec2(4,1))*1.6)*2.-1.), po=smoothstep(.80,.92,k);
    o.h=.05*g+.06*r-.05*po; o.c=mix(vec3(.60,.52,.42),vec3(.84,.76,.64),r*.45+g*.35+.2*n)*(1.-.28*po); o.r=.58+.16*g; o.m=0.; }
  else if(uMat==20){ float s=pf(u,3.), g=pf(u+.6,32.), c2=1.-abs(pf(u+.13,5.)*2.-1.), crack=smoothstep(.945,.99,c2), ba=smoothstep(.60,.66,s+.10*g); o.h=.22*s+.10*g-.10*crack-.14*ba; o.c=mix(vec3(.88,.86,.80),vec3(.74,.70,.62),smoothstep(.35,.65,n))*(.86+.20*g)*(1.-.40*crack); o.c=mix(o.c,vec3(.56,.52,.47)*(.7+.6*g),ba); o.r=.92; o.m=0.; }
  else { o.h=.55*pf(u,5.)+.25*(1.-abs(pf(u+.5,7.)*2.-1.)); o.c=vec3(.5); o.r=.1; o.m=0.; }
  return o;
}
void main(){ const float e=1./512.; M m=mat(vU); float hx=mat(fract(vU+vec2(e,0))).h-m.h, hy=mat(fract(vU+vec2(0,e))).h-m.h;
  float k=uMat==12?26.:22.; vec3 n=normalize(vec3(-hx*k,-hy*k,1.)); oA=vec4(clamp(m.c,0.,1.),m.m); oN=vec4(n.xy*.5+.5,m.r,clamp(.55+m.h*1.2,0.,1.)); }
