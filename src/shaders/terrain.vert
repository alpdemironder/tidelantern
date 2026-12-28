layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; uniform mat4 uVP; out vec3 vP; out vec3 vN;
void main(){ vP=aP+vec3(uIsle.x,0,uIsle.y); vN=aN; gl_Position=uVP*vec4(vP,1); }
