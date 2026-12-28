in vec2 vQ; in vec4 vCol; out vec4 o;
void main(){ float r=dot(vQ,vQ); if(r>1.) discard; o=vec4(vCol.rgb*vCol.a*(1.-uStorm)*(exp(-r*4.)*2.),0.); }
