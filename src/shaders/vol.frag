// Volumetric light: sun shafts through the shadow map, lantern halos, and the great lens beam.
in vec2 vU; uniform sampler2D uHdr; uniform mat4 uInvVP; uniform vec4 uBeam; uniform vec3 uBeamPos; uniform int uSteps; out vec4 o;
float hg(float c,float g){ float k=1.+g*g-2.*g*c; return (1.-g*g)/(4.*PI*k*sqrt(k)); }
void main(){
  float dist=min(texture(uHdr,vU).a,70.); vec4 w=uInvVP*vec4(vU*2.-1.,1,1); vec3 d=normalize(w.xyz/w.w-uCam);
  float jit=fract(52.9829189*fract(dot(gl_FragCoord.xy,vec2(.06711056,.00583715))));
  float cs=dot(d,uSunDir), ph=hg(cs,.72)*.8+hg(cs,.1)*.5; vec3 acc=vec3(0); float tr=1.; float prev=0.;
  if(uUnder>.5){ // God rays under water: march the caustic pattern along the sun.
    dist=min(dist,26.); for(int i=0;i<uSteps;i++){ float t=dist*(float(i)+jit)/float(uSteps); vec3 p=uCam+d*t; if(p.y>0.) break; vec2 q=p.xz-uSunDir.xz/max(uSunDir.y,.25)*p.y;
      float a=textureLod(uNrm,vec3(q*.045+uTime*vec2(.006,.004),12.),2.).w,b=textureLod(uNrm,vec3(q.yx*.060-uTime*.005,12.),2.).w; float k=pow(max(1.-abs(a-b)*4.5,0.),7.);
      acc+=uSunCol*k*shadowAt(p)*exp(p.y*vec3(.16,.06,.05))*exp(-t*vec3(.14,.05,.045))*vec3(.35,.9,.85)*(.020+.085*ph)*dist/float(uSteps)*.5; }
    o=vec4(acc,1.); return; }
  for(int i=0;i<uSteps;i++){
    float x=(float(i)+jit)/float(uSteps); float t=dist*x*x; float dt=dist*pow((float(i)+1.)/float(uSteps),2.)-prev; prev+=dt;
    vec3 p=uCam+d*t; float den=(.0035+.010*exp(-max(p.y,0.)*.55))*(1.+.6*uNight+2.*uStorm);
    vec2 cp=(p.xz-uSunDir.xz/max(uSunDir.y,.08)*(p.y-30.))*.045+uTime*.01; float cl=smoothstep(.30,.62,vnoise(cp)*.65+vnoise(cp*2.7)*.35);
    vec3 L=uSunCol*ph*shadowAt(p)*mix(.25,1.,cl);
    if(uBeam.w>0.){ vec3 b=p-uBeamPos; float al=length(b); float ca=abs(dot(b/max(al,.01),uBeam.xyz)); L+=vec3(1.5,1.0,.5)*uBeam.w*smoothstep(.9945,.9995,ca)*13./(1.+al*.30); }
    acc+=tr*L*den*dt; tr*=exp(-den*dt*.35);
  }
  // Point light halos in closed form.
  for(int i=0;i<uLN;i++){ vec3 q=uCam-uLP[i].xyz; float b=dot(d,q),c=dot(q,q)+.02; float s=1./sqrt(max(c-b*b,1e-3)); float l=s*(atan((dist+b)*s)-atan(b*s));
    acc+=uLC[i]*l*.0022*(1.+.8*uNight); }
  o=vec4(min(acc,vec3(20)),tr);
}
