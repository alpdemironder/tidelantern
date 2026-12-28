in vec3 vP; in vec4 vC; in vec3 vU; flat in vec2 vR; in float vW; out vec4 o;
void main(){ float t=vC.a; vec3 col=vC.rgb;
  if(vR.x>1.5){ // Cut a tuft into separate stems that splay outwards.
    float x=(vU.x-.5)*(1.-.18*vU.y)+.5; float n=vR.x; float i=floor(x*n); float r=hash1(vec2(i,vR.y*91.)),r2=hash1(vec2(i+9.,vR.y*57.)); float top=.45+.55*r; float q=abs(fract(x*n)-.5+(r2-.5)*.7*vU.y);
    if(vU.y>top||q>.46*(1.-pow(vU.y/top,1.6))+.03) discard; col*=.78+.44*r2; }
  vec3 V=normalize(uCam-vP); float sh=shadowAt(vP+vec3(0,.05,0)); float back=pow(max(dot(-V,uSunDir),0.),3.);
  float base=mix(.40,1.,smoothstep(0.,.6,t));
  vec3 c=col*base*(uSunCol*sh*(.16+.12*uSunDir.y+back*.55*t)+(uSkyTop*1.1+uSkyHor*.55));
  // Bent stems turn their pale side up, so gusts run across a slope as light.
  c+=(col*.9+.018)*base*(uSunCol*sh*.17+uSkyHor*.35)*smoothstep(.25,.95,vW);
  for(int i=0;i<uLN;i++){ vec3 l=uLP[i].xyz-vP; float d2=dot(l,l),r=uLP[i].w; float f=clamp(1.-d2/(r*r),0.,1.); c+=col*uLC[i]*f*f*.25/(d2+.25); }
  o=vec4(aerial(c,vP),length(vP-uCam)); }
