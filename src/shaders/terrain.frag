// vD: freshly cut rock, and how deep under the old ground.
in vec3 vP; in vec3 vN; in vec2 vD; uniform float uClip; out vec4 o;
void layer(float l,vec2 uv,out vec3 c,out vec4 n){ vec4 a=texture(uAlb,vec3(uv,l)); c=a.rgb*a.rgb; n=texture(uNrm,vec3(uv,l)); }
void main(){
  if(uClip>.5&&vP.y<0.) discard;
  vec3 N=normalize(vN),V=normalize(uCam-vP); vec2 q=vP.xz-uIsle.xy; float cut=smoothstep(.3,.7,vD.x),old=1.-cut; gFar=mix(1.,smoothstep(3.,1.,vD.y),cut); daylight(vP+N*.55);
  vec3 cs,cm,cr; vec4 ns,nm,nr; layer(13.,q*.23,cs,ns); layer(9.,q*.31,cm,nm);
  vec2 ru=abs(N.x)>abs(N.z)?vec2(q.y,vP.y):vec2(q.x,vP.y); if(N.y>.8) ru=q; layer(16.,ru*.17,cr,nr);
  float moss=mossAt(q,vP.y,N.y), rock=smoothstep(.80,.68,N.y+(nr.w-.6)*.25);
  int K=biome(); bool ice=K==5||K==8,fire=K==4||K==13; cs*=SOIL[K]; if(ice) cs=mix(cs,vec3(.78,.86,.95),smoothstep(.2,1.2,vP.y)*.8); if(fire) cr*=.34; if(ice) cr*=vec3(.95,1.02,1.12); if(K==6) cr*=vec3(1.45,.92,.70); if(K==16||K==19) cr*=vec3(1.75,.72,.42)*(.82+.30*smoothstep(-.3,.3,sin(vP.y*4.2+vnoise(q*.3)*2.)));
  if(K==7&&vP.y>-3.){ vec3 ct; vec4 nt; vec2 tu=N.y>.75?q:ru; layer(1.,tu*.19,ct,nt); float pave=smoothstep(-3.,-1.,vP.y); vec2 g=abs(fract(tu/1.9)-.5); float seam=smoothstep(.47,.49,max(g.x,g.y)); ct*=vec3(1.25,1.22,1.08)*(1.-.55*seam)*(.75+.5*hash1(floor(tu/1.9))); cs=mix(cs,ct,pave); ns=mix(ns,nt,pave); cr=mix(cr,ct*.8,pave); nr=mix(nr,nt,pave); moss*=smoothstep(.45,.7,vnoise(q*.7)); }
  vec3 alb=mix(cs,cm*TURF[K],moss); vec4 n=mix(ns,nm,moss); alb=mix(alb,cr*1.05,rock); n=mix(n,nr,rock);
  // Ground under the grass takes the grass's own colour, so the sward reads as one.
  float gr=grassAt(q,vP.y,N.y)*(1.-rock)*old; vec3 gc=mix(BLADE[K],TIP[K],.35)*(.35+1.3*dot(cm,vec3(1.))*.9); float gst=smoothstep(4.,30.,length(vP-uCam)); alb=mix(alb,gc*mix(.45,1.,gst),gr*.88); alb*=1.+.35*gr*gst*windAt(vP.xz).z;
  if(cut>0.){ // Soil on top, beds of rock under it, trodden earth on the floors.
    vec3 p=vec3(q.x,vP.y,q.y),w=pow(abs(N),vec3(5.)); w/=w.x+w.y+w.z; vec3 a,b,d; vec4 na,nb,nd; layer(16.,p.zy*.24,a,na); layer(16.,p.xz*.24,b,nb); layer(16.,p.xy*.24,d,nd);
    vec3 rc=(a*w.x+b*w.y+d*w.z)*(fire?.40:1.); vec4 rn=na*w.x+nb*w.y+nd*w.z; float bed=p.y*1.5+fbm(p.xz*.16)*2.6+vnoise(p.xz*.9+p.y)*.5; rc*=mix(vec3(.70,.66,.64),vec3(1.12,1.07,1.),smoothstep(.2,.8,sin(bed*2.1)*.5+.5))*(.80+.4*vnoise(p.xz*2.1+p.y*1.7));
    if(ice) rc=mix(rc,vec3(.42,.60,.78),.55); if(K==6) rc*=vec3(1.35,.95,.78); if(K==16||K==19) rc*=vec3(1.70,.78,.50);
    float so=smoothstep(.95,.30,vD.y+vnoise(q*1.4)*.6-.2)*(ice?.3:1.),fl=smoothstep(.70,.92,N.y); vec3 soil=cs*vec3(.50,.36,.25)*(.7+.6*vnoise(p.xz*7.+p.y*5.));
    rc=mix(rc,cs*vec3(.50,.46,.42)*(.75+.5*vnoise(q*3.)),fl*.72); rn=mix(rn,ns,fl*.6); rc=mix(rc,soil,so); rn=mix(rn,ns,so*.7); rn.z=mix(rn.z,.92,.5);
    // Close by the grain of the stone shows.
    float near=smoothstep(7.,2.,length(vP-uCam)); if(near>0.){ vec2 u=w.x>max(w.y,w.z)?p.zy:w.y>w.z?p.xz:p.xy; vec3 gc; vec4 gn; layer(16.,u*1.13+.37,gc,gn); float k=near*(1.-.5*so); rc*=mix(1.,.45+dot(gc,vec3(1.))*(fire?3.2:1.5),k*.75); rn.xy=clamp(rn.xy+(gn.xy-.5)*1.1*k,0.,1.); rn.w*=mix(1.,gn.w,k*.6); }
    alb=mix(alb,rc,cut); n=mix(n,rn,cut); }
  float sno=snowAt(q,vP.y,N.y)*old; alb=mix(alb,vec3(.80,.87,.95),sno);
  alb*=mix(.75+.5*fbm(q*.12),1.,sno*.6);
  // Damp sand near the water, silt below it.
  float wet=smoothstep(.75,.05,vP.y)*old; alb*=mix(1.,.55,wet); float rough=mix(n.z,.24,wet*.8*step(0.,vP.y+.2));
  if(uStorm>.05) rough=mix(rough,.35,uStorm*.6*gOpen);
  vec2 b=(n.xy*2.-1.)*(ice?.30:fire?.6:mix(.75,1.15,cut)); vec3 T=normalize(vec3(1,0,0)-N*N.x),B=cross(T,N); N=normalize(N*.9+T*b.x+B*b.y);
  if(ice) rough=mix(rough,.38,.5);
  vec3 c=shade(vP,N,V,alb,rough,0.,mix(.5,1.,n.w));
  if(fire){ // Fire showing through the crust, brighter towards the crater.
    float w=abs(fbm(q*.20+fbm(q*.5)*.6)-.5); float k=smoothstep(.013,.001,w)*max(smoothstep(5.,8.5,vP.y)*old,cut*smoothstep(1.5,4.,vD.y))*smoothstep(.35,.65,fbm(q*.09+4.))*(.6+.4*sin(uTime*.8+q.x*.4+q.y*.3)); c+=(K==13?vec3(1.3,.35,3.2):vec3(3.0,.52,.07))*k*(.5+.7*uNight); }
  if(ice) c+=uSunCol*step(.9965,hash1(floor(q*28.)))*pow(max(dot(reflect(-V,normalize(vN+hash1(floor(q*28.)+3.)*.4)),uSunDir),0.),8.)*.8*step(0.,vP.y);
  c=aerial(c,vP);
  // Dissolve the sea bed into the deep before the mesh ends.
  float e=smoothstep(uIsle.z*.77,uIsle.z*.975,length(q)); if(uUnder>.5) c=mix(c,deepCol()*exp(1.3*normalize(vP-uCam).y),e); o=vec4(c,length(vP-uCam));
}
