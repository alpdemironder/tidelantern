layout(location=0) in vec3 aP; layout(location=1) in vec3 aN; layout(location=2) in vec2 aD; uniform mat4 uVP; out vec3 vP; out vec3 vN; out vec2 vD;
void main(){ vP=aP+vec3(uIsle.x,0,uIsle.y); vN=aN; vD=aD; gl_Position=uVP*vec4(vP,1); }
