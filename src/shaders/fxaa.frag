in vec2 vU; uniform sampler2D uTex; out vec4 o;
float L(vec3 c){ return dot(c,vec3(.299,.587,.114)); }
void main(){ vec2 r=1./vec2(textureSize(uTex,0)); vec3 m=texture(uTex,vU).rgb; float a=L(texture(uTex,vU-r).rgb),b=L(texture(uTex,vU+vec2(r.x,-r.y)).rgb),c=L(texture(uTex,vU+vec2(-r.x,r.y)).rgb),d=L(texture(uTex,vU+r).rgb),e=L(m);
  float lo=min(e,min(min(a,b),min(c,d))),hi=max(e,max(max(a,b),max(c,d))); vec2 g=vec2(-((a+b)-(c+d)),(a+c)-(b+d)); float k=1./(min(abs(g.x),abs(g.y))+max((a+b+c+d)*.03125,.0078));
  g=clamp(g*k,-8.,8.)*r; vec3 A=.5*(texture(uTex,vU+g*(-1./6.)).rgb+texture(uTex,vU+g*(1./6.)).rgb), B=A*.5+.25*(texture(uTex,vU-g*.5).rgb+texture(uTex,vU+g*.5).rgb);
  float l=L(B); vec3 r2=(hi-lo)<.03?m:(l<lo||l>hi)?A:B;
  vec3 blur=.25*(texture(uTex,vU+vec2(r.x,0)).rgb+texture(uTex,vU-vec2(r.x,0)).rgb+texture(uTex,vU+vec2(0,r.y)).rgb+texture(uTex,vU-vec2(0,r.y)).rgb); o=vec4(clamp(r2+(m-blur)*.35,0.,1.),1); }
