uniform mat4 uVP; uniform vec3 uRight; uniform float uCover; out float vA;
void main(){ float id=float(gl_InstanceID); vec3 h=vec3(hash2(vec2(id,1.7)),hash1(vec2(id,5.3))); vec3 B=vec3(22,14,22);
  vec3 v=vec3(1.6,-15.-4.*h.z,2.2); vec3 p=h*B+v*uTime; p=mod(p-uCam,B)-B*.5+uCam; float e=float(gl_VertexID>>1); p-=v*.030*(e-.5); float d=length(p-uCam);
  p+=uRight*(float(gl_VertexID&1)-.5)*.010*(1.+d*.10); vA=smoothstep(11.,6.,d)*smoothstep(mix(.6,2.6,uCover),mix(1.4,3.6,uCover),d)*step(h.x,uStorm*1.2)*step(0.,p.y); gl_Position=uVP*vec4(p,1); }
