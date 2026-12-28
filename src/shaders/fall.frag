in vec4 vCol; in vec2 vQ; out vec4 o; void main(){ float a=smoothstep(1.,.2,length(vQ))*vCol.a; o=vec4(vCol.rgb*a,0.); }
