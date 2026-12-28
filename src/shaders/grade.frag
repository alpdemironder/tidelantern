// Exposure, ACES tone curve, then lift / gamma / gain, split toning and saturation.
in vec2 vU; uniform sampler2D uHdr, uVol, uBloomA, uBloomB, uAO; uniform float uAOon; uniform vec3 uLift, uGamma, uGain; uniform float uSat, uExpo, uHurt; out vec4 o;
void main(){
  vec2 t=1./vec2(textureSize(uVol,0)); vec4 v=vec4(0); v+=texture(uVol,vU+t*vec2(.5,.5)); v+=texture(uVol,vU+t*vec2(-.5,.5)); v+=texture(uVol,vU+t*vec2(.5,-.5)); v+=texture(uVol,vU-t*.5);
  v+=texture(uVol,vU+t*vec2(1.5,0)); v+=texture(uVol,vU-t*vec2(1.5,0)); v+=texture(uVol,vU+t*vec2(0,1.5)); v+=texture(uVol,vU-t*vec2(0,1.5)); v*=.125;
  vec2 wob=uUnder*vec2(sin(vU.y*14.+uTime*1.6),cos(vU.x*12.+uTime*1.3))*.0022;
  float ao=1.; if(uAOon>.5){ vec2 t2=1./vec2(textureSize(uAO,0)); ao=0.; for(int y=-1;y<=1;y++)for(int x=-1;x<=1;x++) ao+=texture(uAO,vU+wob+(vec2(x,y)*1.33)*t2).r; ao=ao/9.; }
  vec3 hd=texture(uHdr,vU+wob).rgb; ao=mix(ao,1.,smoothstep(1.2,4.,max(hd.r,max(hd.g,hd.b)))); vec3 c=hd*mix(vec3(.10,.13,.17),vec3(1),ao)*v.a+v.rgb; c+=texture(uBloomA,vU).rgb*.35+texture(uBloomB,vU).rgb*.45; c*=uExpo;
  c=clamp((c*(2.51*c+.03))/(c*(2.43*c+.59)+.14),0.,1.); c=pow(c,vec3(1./2.2));
  c=pow(max(c*uGain+uLift*(1.-c),0.),1./uGamma); float l=dot(c,vec3(.2126,.7152,.0722)); c=mix(vec3(l),c,uSat);
  vec2 q=vU-.5; float vg=dot(q,q); c*=1.-vg*.55; c=mix(c,vec3(.62,.05,.10),uHurt*smoothstep(.08,.5,vg)*.8);
  c+=(hash1(gl_FragCoord.xy+fract(uTime)*97.)-.5)/160.; o=vec4(c,1);
}
