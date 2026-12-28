// Drifting light motes, also placed from gl_InstanceID.
uniform mat4 uVP; uniform vec3 uRight, uUp; out vec2 vQ; out vec4 vCol;
void main(){
  float id=float(gl_InstanceID); vec3 h=vec3(hash2(vec2(id,3.7)),hash1(vec2(id,9.1))); vec3 B=vec3(34.,7.,34.);
  vec3 p=h*B+uDrift+vec3(sin(uTime*.31+id)*.8,sin(uTime*.23+id*1.7)*.6,cos(uTime*.27+id)*.8);
  p.xz=mod(p.xz-uCam.xz,B.xz)-B.xz*.5+uCam.xz; p.y=mod(p.y,B.y)+.15;
  vec2 q=vec2(float(gl_VertexID&1),float(gl_VertexID>>1))*2.-1.; vQ=q; float s=mix(.010,.030,h.z)*(1.+uNight*.8);
  float tw=.5+.5*sin(uTime*1.6+id*2.4); float d=length(p-uCam);
  vCol=vec4(mix(uSunCol*.25,mix(vec3(.25,1.3,.95),vec3(1.5,.8,.3),step(.72,h.x)),uNight)*tw,smoothstep(17.,9.,d)*smoothstep(.4,1.5,d));
  gl_Position=uVP*vec4(p+(uRight*q.x+uUp*q.y)*s,1);
}
