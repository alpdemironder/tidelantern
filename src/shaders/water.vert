layout(location=0) in vec3 aP; uniform mat4 uVP; out vec3 vP; out vec2 vS;
void main(){ vec2 p=aP.xz+uCam.xz; float d=length(aP.xz); vec3 w=waves(p,uTime)*smoothstep(140.,30.,d); w.x-=poolDip(p); if(uPool.z>.5){ float e=.4; w.yz-=vec2(poolDip(p+vec2(e,0))-poolDip(p-vec2(e,0)),poolDip(p+vec2(0,e))-poolDip(p-vec2(0,e)))/(2.*e); } vP=vec3(p.x,w.x,p.y); vS=w.yz; gl_Position=uVP*vec4(vP,1); }
