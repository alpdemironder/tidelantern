// Screen-space ambient occlusion from the distance kept in the HDR alpha channel.
in vec2 vU; uniform sampler2D uHdr; uniform mat4 uInvVP, uVP; uniform int uSteps; out vec4 o;
vec3 at(vec2 u){ float d=textureLod(uHdr,u,0.).a; vec4 w=uInvVP*vec4(u*2.-1.,1,1); return normalize(w.xyz/w.w-uCam)*d; }
void main(){
  float d=textureLod(uHdr,vU,0.).a; if(d>70.){ o=vec4(1); return; }
  vec2 t=1./vec2(textureSize(uHdr,0)); vec3 p=at(vU); vec3 r=at(vU+vec2(t.x,0))-p,l=p-at(vU-vec2(t.x,0)),u=at(vU+vec2(0,t.y))-p,b=p-at(vU-vec2(0,t.y));
  vec3 N=normalize(cross(dot(r,r)<dot(l,l)?r:l,dot(u,u)<dot(b,b)?u:b)); if(dot(N,p)>0.) N=-N;
  float a=hash1(gl_FragCoord.xy)*6.283, occ=0.; float R=min(d*.35,.75);
  float px=R/d*.75; for(int i=0;i<uSteps;i++){ float f=(float(i)+.5)/float(uSteps); float an=a+float(i)*2.4; vec2 q=vU+vec2(cos(an),sin(an)*1.6)*px*f; vec3 v=at(clamp(q,0.,1.))-p; float dd=dot(v,v); occ+=max(dot(v,N)-.015*d*.2-.01,0.)/(dd+.02)*smoothstep(R*2.,R*.6,sqrt(dd)); }
  float k=clamp(1.-occ*R*2.6/float(uSteps),0.,1.); o=vec4(mix(k,1.,smoothstep(35.,70.,d)));
}
