// Terrain height field of the island in view. uIsle = centre x, z, half its width (0: none), biome.
// The second channel is 1 where nothing grows (under decks, in pits), and 2 more where digging went into dry land.
uniform highp sampler2D uHgt; uniform vec4 uIsle;
float isleH(vec2 w){
  vec2 g=(w-uIsle.xy+uIsle.z)/.75; if(uIsle.z<.5||any(lessThan(g,vec2(0)))||any(greaterThanEqual(g,vec2(uIsle.z*2./.75)))) return -22.;
  ivec2 i=ivec2(g); vec2 f=g-vec2(i);
  return mix(mix(texelFetch(uHgt,i,0).r,texelFetch(uHgt,i+ivec2(1,0),0).r,f.x),mix(texelFetch(uHgt,i+ivec2(0,1),0).r,texelFetch(uHgt,i+ivec2(1,1),0).r,f.x),f.y);
}
// By biome: grove, glass, observatory, fen, ember, frost, salt, then stair, shelf, ribs, ring, shoals, moorage, howl, blue hole, high meadow, red mesa, crescent, heartland, sunlands.
const float MOSS[20]=float[20](1.,.18,1.,1.15,0.,0.,.55,0.45,0.,0.,.9,.25,1.,0.,.3,1.,.35,.95,1.,.10);
const vec3 SOIL[20]=vec3[20](vec3(1),vec3(1.08,1.02,1.),vec3(1),vec3(.42,.46,.36),vec3(.050,.052,.066),vec3(1.0,1.15,1.38),vec3(1.10,.86,.72),vec3(1.10,1.12,1.02),vec3(1.0,1.15,1.38),vec3(1.32,1.20,1.02),vec3(1.30,1.05,.98),vec3(.40,.36,.30),vec3(1.02,.98,.90),vec3(.060,.052,.085),vec3(1.34,1.24,1.06),vec3(1.02,1.,.94),vec3(1.30,.62,.40),vec3(1.12,1.04,.92),vec3(1.02,1.,.94),vec3(1.28,.92,.68));
const vec3 TURF[20]=vec3[20](vec3(1.,1.12,.9),vec3(1.,1.12,.9),vec3(.95,1.1,1.),vec3(.72,.95,.66),vec3(1),vec3(1),vec3(1.35,1.05,.72),vec3(.8,1.05,.85),vec3(1),vec3(1.1,1.05,.8),vec3(.85,1.2,.85),vec3(.75,.85,.6),vec3(1.,1.15,.85),vec3(1),vec3(1.,1.1,.85),vec3(1.05,1.16,.82),vec3(1.35,.95,.62),vec3(.92,1.18,.86),vec3(1.,1.15,.84),vec3(1.2,1.05,.70));
float coveredAt(vec2 l){ return texelFetch(uHgt,clamp(ivec2((l+uIsle.z)/.75+.5),ivec2(0),textureSize(uHgt,0)-1),0).g; }
int biome(){ return int(uIsle.w+.5); }
float mossAt(vec2 l,float h,float ny){ return smoothstep(1.0,1.9,h+vnoise(l*.5)*1.2-.6)*smoothstep(.74,.86,ny)*MOSS[biome()]; }
// Snow on the heights of the green mainland; grass in the desert only round its springs and shores.
float snowAt(vec2 l,float h,float ny){ return biome()==18?smoothstep(14.5,18.5,h+vnoise(l*.16)*5.-2.5)*smoothstep(.52,.74,ny):0.; }
// Grass by biome: how much ground it covers, how tall, and its colours at stem, tip and when dry.
const float COVER[20]=float[20](1.4,1.25,1.4,1.4,1.25,1.25,1.35,.34,0.,.50,1.4,.70,1.4,.45,.55,1.4,.85,1.4,1.4,.9);
const float TALL[20]=float[20](.40,.62,.36,.52,.40,.34,.46,.30,.20,.42,.44,.46,.38,.40,.40,.50,.40,.42,.48,.40);
const vec3 BLADE[20]=vec3[20](vec3(.085,.135,.038),vec3(.150,.160,.075),vec3(.080,.125,.045),vec3(.065,.110,.040),vec3(.105,.105,.050),vec3(.130,.130,.085),vec3(.170,.140,.055),vec3(.075,.120,.045),vec3(.1),vec3(.165,.155,.080),vec3(.070,.135,.050),vec3(.085,.085,.040),vec3(.085,.140,.040),vec3(.060,.050,.085),vec3(.120,.150,.060),vec3(.105,.155,.040),vec3(.190,.130,.055),vec3(.075,.140,.045),vec3(.090,.145,.040),vec3(.140,.145,.050));
const vec3 TIP[20]=vec3[20](vec3(.215,.255,.080),vec3(.340,.320,.170),vec3(.200,.230,.090),vec3(.155,.200,.070),vec3(.240,.210,.095),vec3(.400,.365,.250),vec3(.370,.290,.120),vec3(.185,.230,.095),vec3(.3),vec3(.390,.345,.200),vec3(.200,.290,.110),vec3(.230,.205,.100),vec3(.225,.275,.085),vec3(.200,.150,.290),vec3(.330,.330,.150),vec3(.270,.300,.085),vec3(.400,.270,.120),vec3(.205,.290,.100),vec3(.235,.275,.082),vec3(.340,.300,.120));
const vec3 DRY[20]=vec3[20](vec3(.340,.290,.130),vec3(.420,.360,.210),vec3(.330,.280,.140),vec3(.240,.220,.095),vec3(.270,.200,.100),vec3(.470,.400,.270),vec3(.460,.340,.160),vec3(.320,.280,.140),vec3(.4),vec3(.460,.390,.240),vec3(.330,.310,.140),vec3(.290,.230,.120),vec3(.350,.300,.130),vec3(.260,.190,.330),vec3(.420,.360,.210),vec3(.420,.350,.140),vec3(.480,.310,.150),vec3(.340,.320,.140),vec3(.380,.320,.135),vec3(.470,.350,.160));
float grassAt(vec2 l,float h,float ny){ float z=biome()==19?smoothstep(4.2,2.2,h+vnoise(l*.12)*2.):1.; return (1.-snowAt(l,h,ny))*z*clamp(smoothstep(.70,1.35,h+vnoise(l*.5)*.9-.45)*smoothstep(.56,.72,ny)*COVER[biome()]*(biome()==4?smoothstep(.02,.05,abs(fbm(l*.20+fbm(l*.5)*.6)-.5))+smoothstep(6.,4.,h):1.)-smoothstep(.78,.90,vnoise(l*.33+11.))*.6,0.,1.); }
