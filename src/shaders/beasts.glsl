// How living things move. Every kind has its own joints, in the space its model was sculpted in: head
// towards -z, y up. iQ carries: kind, gait phase, stride + 4*strike, flash + head.
vec3 gP,gN; float gStr,gHead,gAmp,gRun,gPh,gSeed;
// About a sideways axis through h=(y,z): a>0 lifts what is in front and swings hanging legs forward.
void pitchAt(vec2 h,float a){ float s=sin(a),c=cos(a); vec2 q=gP.yz-h; gP.yz=h+vec2(q.x*c-q.y*s,q.x*s+q.y*c); gN.yz=vec2(gN.y*c-gN.z*s,gN.y*s+gN.z*c); }
// About an upright axis through h=(x,z): a>0 turns the front towards +x.
void yawAt(vec2 h,float a){ float s=sin(a),c=cos(a); vec2 q=gP.xz-h; gP.xz=h+vec2(q.x*c-q.y*s,q.x*s+q.y*c); gN.xz=vec2(gN.x*c-gN.z*s,gN.x*s+gN.z*c); }
// About a lengthways axis through h=(x,y).
void rollAt(vec2 h,float a){ float s=sin(a),c=cos(a); vec2 q=gP.xy-h; gP.xy=h+vec2(q.x*c-q.y*s,q.x*s+q.y*c); gN.xy=vec2(gN.x*c-gN.y*s,gN.x*s+gN.y*c); }
// One leg: swings from the hip, folds at the knee while it is off the ground. ph is its own step.
void leg(float w,vec2 hip,vec2 knee,float fold,float ph,float reach,float lift){
  float below=smoothstep(knee.x+.10*hip.x,knee.x-.05*hip.x,gP.y);
  pitchAt(knee,fold*lift*max(cos(ph),0.)*below*w); pitchAt(hip,reach*sin(ph)*w);
}
// Four legs under the body. A walk moves crosswise pairs, a gallop gathers front and back.
void fourLegs(float w,float mid,vec2 fh,vec2 fk,vec2 hh,vec2 hk,float reach,float lift){
  bool fore=gP.z<mid; float side=gP.x>0.?1.:0., pair=fore==(gP.x>0.)?0.:3.1416;
  float ph=gPh+mix(pair,(fore?0.:2.6)+side*.55,gRun), a=gAmp*(1.+.75*gRun);
  if(fore) leg(w,fh,fk,-1.,ph,reach*a,lift*gAmp*(1.+.2*gRun)); else leg(w,hh,hk,1.,ph+.3,reach*a,lift*gAmp*(1.+.2*gRun));
}
void tail(float from,float len,float idle){ float f=clamp((gP.z-from)/len,0.,1.); float a=(sin(uTime*(1.4+3.*abs(gStr))+gPh*.5-f*2.6)*idle+sin(gPh-f*3.)*.20*gAmp)*f; yawAt(vec2(0,from),a); }
void living(int k,float sw){
  float t=uTime, up=max(-gStr,0.), hit=max(gStr,0.), graze=max(gHead,0.), alert=max(-gHead,0.);
  float calm=(1.-gAmp)*(1.-graze)*(1.-abs(gStr)), seen=sin(t*.43+gSeed)*sin(t*.171+gSeed*2.);
  float look=calm*seen*.55, breath=sin(t*1.9+gSeed);
  if(k==10){ // crab: walks sideways on eight legs, fences with two claws
    float s=sign(gP.x), x=abs(gP.x); // Which leg this is: they fan out, so the count runs along slanted lines.
    float r=max(x-.30,0.)*3.6, n=(gP.z+.10+.192*r)/(.11+.16*r), claw=smoothstep(-.28,-.55,n)*smoothstep(.16,.26,x), limb=smoothstep(.34,.60,x)*(1.-claw);
    float ph=gPh+(mod(floor(n+.5)+(s>0.?1.:0.),2.)<.5?0.:3.1416);
    gP.y+=limb*max(cos(ph),0.)*.11*gAmp; gP.x+=limb*sin(ph)*.085*gAmp;
    gP.y+=(1.-limb)*(abs(sin(gPh))*.018*gAmp+.008*breath-.05*up+.05*hit);
    rollAt(vec2(0,.25),(1.-limb)*sin(gPh)*.05*gAmp);
    if(claw>0.){
      // The finger opens as the arm goes up, then snaps shut.
      float open=.55*up+.20*alert+.10*calm*max(sin(t*2.3+s),0.)-.30*hit, fin=smoothstep(-.52,-.60,gP.z);
      pitchAt(vec2(.27,-.55),fin*open*(gP.y>.272?1.:-.7));
      float feed=calm*max(sin(t*1.7+s*1.6),0.)*.35;
      pitchAt(vec2(.25,-.18),claw*(1.05*up+.45*alert+.25*hit+feed)); yawAt(vec2(.28*s,-.18),claw*s*(.55*up-.50*hit-.2*feed)); gP.z-=claw*.20*hit;
    }
    if(gP.y>.36&&gP.z<-.2) gP.x+=sin(t*3.1+gSeed)*.012;
  } else if(k==11){ // cinderback: a heavy sprawling walk, the whole spine swinging
    float w=smoothstep(0.,.35,abs(sw)), s=sign(gP.x); bool fore=gP.z<0.; float ph=gPh+(sw>0.?0.:3.1416);
    yawAt(vec2(.15*s,fore?-.34:.36),w*s*sin(ph)*.50*gAmp); gP.y+=w*max(cos(ph),0.)*.10*gAmp;
    if(fore&&s>0.){ gP.y+=w*.10*up; }
    float jaw=smoothstep(-.84,-.92,gP.z); pitchAt(vec2(.36,-.85),jaw*(gP.y<.349?-1.:.45)*(.42*up+.30*hit*(1.-hit)*2.+.05*breath*calm));
    float h=smoothstep(-.42,-.74,gP.z); pitchAt(vec2(.33,-.46),h*(.50*up+.25*alert-.28*hit-.22*graze+.05*breath*calm)); yawAt(vec2(0,-.46),h*(look-.16*sin(gPh)*gAmp));
    gP.z-=h*.16*hit; float b=sin(gPh-gP.z*2.2)*.055*gAmp; gP.x+=b*(1.-w); tail(.45,1.1,.22+.3*up);
    gP.x*=1.+.03*breath*smoothstep(.10,.25,gP.y)*(1.-w);
  } else if(k==12){ // hopper: folds, springs, stretches out, lands on its hands
    float f=fract(iQ.y), a=gAmp, spring=smoothstep(.0,.16,f)*smoothstep(.55,.25,f)*a, fold=smoothstep(.45,.75,f)*smoothstep(1.,.88,f)*a;
    float hind=step(0.,gP.z)*smoothstep(.12,.05,gP.y); float fore=step(gP.z,-.02)*smoothstep(.20,.10,gP.y);
    pitchAt(vec2(.13,.08),hind*(-1.05*spring+.45*fold)); pitchAt(vec2(.19,-.10),fore*(-.7*spring+.8*fold));
    pitchAt(vec2(.18,.05),(1.-hind)*(1.-fore)*(.16*spring-.12*fold));
    float h=smoothstep(-.06,-.15,gP.z)*step(.24,gP.y); pitchAt(vec2(.27,-.08),h*(.20*alert-.85*graze+.05*sin(t*7.)*graze)); yawAt(vec2(0,-.1),h*look*1.3);
    float ear=smoothstep(.37,.52,gP.y); float tw=pow(max(sin(t*1.3+gP.x*20.),0.),18.); pitchAt(vec2(.37,-.11),-ear*(.9*a*(.4+spring)+.25*tw-.15*alert));
    gP.x*=1.+.05*sin(t*5.)*calm*smoothstep(.05,.2,gP.y);
  } else if(k==13){ // stiltback: long slow legs and a neck that reaches down to feed
    float w=smoothstep(0.,.10,abs(sw)/3.);
    fourLegs(w,.05,vec2(1.36,-.44),vec2(.78,-.42),vec2(1.38,.48),vec2(.60,.66),.34,.75);
    float n=smoothstep(-.42,-1.0,gP.z)*smoothstep(1.35,1.65,gP.y);
    float a=-1.25*graze+.10*alert-.10*gRun+.045*sin(gPh*2.)*gAmp; pitchAt(vec2(1.62,-.52),a*min(n*1.6,1.)); 
    float h=smoothstep(2.25,2.42,aP.y); pitchAt(vec2(1.62,-.52)+vec2(.74*cos(a)+.44*sin(a),.74*sin(a)-.44*cos(a)),h*(.55*graze+.10*sin(t*4.)*graze));
    yawAt(vec2(0,-.52),n*look); gP.y+=(1.-w)*(abs(sin(gPh))*.030*gAmp+.006*breath); gP.x*=1.+.02*breath*smoothstep(1.,1.4,gP.y)*(1.-n);
    if(aP.z>.70) gP.x+=sin(t*2.3+aP.y*3.)*.10*smoothstep(1.6,1.1,aP.y);
  } else if(k==14){ // mirehorn: paws the ground, drops its horns, gallops, and tosses its head on the hit
    float w=sw>9.?0.:smoothstep(0.,.25,abs(sw)/2.4), stand=1.-gAmp;
    if(gP.z<0.&&gP.x>0.){ float paw=sin(t*8.)*up*stand; pitchAt(vec2(.50,-.50),-w*smoothstep(.55,.42,gP.y)*max(paw,0.)*1.1); pitchAt(vec2(.95,-.51),w*paw*.45); }
    fourLegs(w,.1,vec2(.95,-.51),vec2(.50,-.50),vec2(.92,.72),vec2(.36,.80),.36,.85);
    float n=smoothstep(-.62,-1.15,gP.z)*smoothstep(.55,.75,gP.y);
    pitchAt(vec2(1.18,-.70),n*(-.55*up+.50*hit-.80*graze+.16*alert+.05*sin(gPh*2.)*gAmp-.10*gRun)); pitchAt(vec2(1.0,-1.1),smoothstep(-1.0,-1.3,gP.z)*(-.45*up+.28*hit)); yawAt(vec2(0,-.70),n*look*.8);
    float rock=sin(gPh+.8)*.085*gRun; pitchAt(vec2(.9,.1),rock); gP.y+=(1.-w)*(abs(sin(gPh))*.030*gAmp)+max(sin(gPh),0.)*.13*gRun;
    gP.x*=1.+.022*breath*(1.-w)*(1.-n);
    if(sw>9.) gP.x+=sin(t*(2.+4.*up)+aP.y*2.)*.16*(sw-10.);
  } else if(k==15){ // sailback: a sprinter; flares its sail, whips its head forward to bite
    float w=sw>9.?0.:smoothstep(0.,.18,abs(sw)/2.); float sail=smoothstep(.74,.95,gP.y)*smoothstep(-.50,-.40,gP.z)*smoothstep(.52,.42,gP.z);
    fourLegs(w,.05,vec2(.56,-.24),vec2(.34,-.16),vec2(.58,.30),vec2(.20,.38),.52,1.0);
    gP.x+=sail*sin(t*6.+gP.z*9.)*(.012+.030*(up+alert)+.02*gRun); gP.y+=sail*(.16*(up+alert)*(gP.y-.74)-.30*hit*(gP.y-.74));
    float jaw=smoothstep(-.66,-.74,gP.z)*step(.80,gP.y)*(1.-sail); pitchAt(vec2(.885,-.67),jaw*(gP.y<.8785?-1.:.5)*(.55*up+.9*hit*(1.-hit)+.18*alert));
    float n=smoothstep(-.30,-.62,gP.z)*(1.-sail)*step(.45,gP.y); pitchAt(vec2(.64,-.32),n*(.45*up-.50*hit+.22*alert-1.0*graze-.18*gRun+.06*sin(gPh*2.)*gAmp)); yawAt(vec2(0,-.32),n*(look*1.4));
    gP.z+=n*(.12*up-.20*hit); gP.x+=sin(gPh-gP.z*2.6)*.045*gAmp*(1.-w); pitchAt(vec2(.6,.1),sin(gPh+.6)*.09*gRun); gP.y+=max(sin(gPh),0.)*.09*gRun;
    tail(.42,1.05,.30+.35*up);
  } else if(k==16){ // glowslug: a wave of muscle runs up the foot
    float wv=sin(gPh+gP.z*11.); gP.y*=1.+.13*wv*gAmp+.03*breath; gP.z+=cos(gPh+gP.z*11.)*.022*gAmp; float st=smoothstep(.20,.36,gP.y)*step(gP.z,-.30);
    gP.x+=st*sin(t*1.7+gP.x*30.)*.035; gP.z+=st*(sin(t*1.1)*.03+.08*graze); gP.x+=sin(t*.9+gP.z*4.)*.012*(1.-gAmp);
  } else if(k==17){ // sandmaw: rears, throws its hooked jaws wide, and claps them shut
    float s=sign(gP.x), x=abs(gP.x), limb=gP.z<-.62?0.:smoothstep(.46,.66,x); float ph=gPh+(sw>0.?0.:3.1416);
    gP.z-=limb*sin(ph)*.13*gAmp; gP.y+=limb*max(cos(ph),0.)*.12*gAmp+limb*max(sin(t*9.+s*2.),0.)*.10*up;
    float jaw=smoothstep(-.74,-.86,gP.z)*smoothstep(.10,.17,x)*step(gP.y,.30); yawAt(vec2(.20*s,-.74),jaw*s*(.70*up-.32*hit+.10*calm*sin(t*1.3)+.25*alert));
    float beak=smoothstep(-.80,-.95,gP.z)*(1.-jaw)*smoothstep(.14,.08,x); pitchAt(vec2(.34,-.80),beak*(.60*up-.10*hit));
    float h=smoothstep(.15,-.75,gP.z)*(1.-limb); pitchAt(vec2(.18,.15),h*(.46*up-.10*hit+.12*alert)); gP.z-=h*.22*hit;
    gP.y+=(1.-limb)*sin(gPh*.5+gP.z*5.)*.030*gAmp; gP.x+=sin(gPh*.5-gP.z*3.)*.05*gAmp*(1.-limb); tail(.70,.7,.25);
  } else if(k==18){ // needlejaw: a wave down the body, the mouth gapes and the fins flare before the rush
    float jaw=smoothstep(-.42,-.62,gP.z); bool lure=gP.y>.2; float open=.15+.70*up+.10*breath*.4+.9*hit*(1.-hit)+.2*alert;
    if(!lure) pitchAt(vec2(-.05,-.46),jaw*(gP.y<-.062?-1.:.35)*open*.75); else { gP.x+=sin(t*1.9+gP.z*3.)*.05; gP.z+=.10*up; }
    float fin=step(.20,abs(gP.x)); rollAt(vec2(sign(gP.x)*.18,-.05),fin*sign(gP.x)*(sin(t*4.+gSeed)*.35+.6*up));
    float speed=4.+3.*gRun, f=smoothstep(-.9,1.1,gP.z); yawAt(vec2(0,-.2),sin(t*speed+gPh*.4-gP.z*2.4)*(.08+.40*f)*(.55+.6*gAmp)*(1.-.6*up)); gP.z+=smoothstep(.4,-.8,gP.z)*(.14*up-.20*hit);
  } else { // veilray: the wings pull hard on the way down, the lobes feed, the tail whips
    float x=abs(gP.x), a=t*1.5+iQ.y, w=x*x*.105, q=a-x*.85-gP.z*.55, beat=sin(q)+.30*sin(2.*q+.6);
    gP.y+=(beat+.18)*w*(1.+.35*hit); gN.x-=sign(gP.x)*(beat+.18)*x*.21; gN.z+=cos(q)*w*.55;
    float tl=max(gP.z-1.2,0.); gP.x+=sin(a*.8-tl*1.1)*tl*tl*.045; gP.y+=cos(a*.7-tl)*tl*tl*.02;
    float lobe=smoothstep(-.80,-1.05,gP.z)*smoothstep(.28,.36,x); yawAt(vec2(.44*sign(gP.x),-.84),lobe*sign(gP.x)*(.50*hit-.10*sin(t*2.)*(1.-hit))); pitchAt(vec2(-.02,-.84),lobe*(-.35*hit));
    float h=smoothstep(-.2,-.9,gP.z); pitchAt(vec2(0,-.2),h*(.20*hit));
  }
}
