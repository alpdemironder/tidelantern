in vec2 vU; uniform sampler2D uTex; uniform vec2 uDir; uniform float uThresh; out vec4 o;
void main(){ vec3 c=vec3(0); float w=0.; for(int i=-4;i<=4;i++){ float k=exp(-float(i*i)*.16); vec3 s=texture(uTex,vU+uDir*float(i)).rgb;
    if(uThresh>0.){ float l=max(s.r,max(s.g,s.b)); s*=min(max(l-uThresh,0.)/max(l,1e-3),1.); s=min(s,vec3(12)); } c+=s*k; w+=k; } o=vec4(c/w,1); }
