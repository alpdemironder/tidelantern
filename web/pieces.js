// Draws every build piece with the game's own renderer into web/pieces.webp, the build menu's picture sheet.
// Run after changing a piece's model, then build again: node web/pieces.js (needs Playwright and dist/index.html).
const {chromium}=require('playwright'),fs=require('fs'),path=require('path'),root=path.join(__dirname,'..');
(async()=>{const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader','--ignore-gpu-blocklist']});
const p=await b.newPage({viewport:{width:320,height:180}});await p.addInitScript(()=>{localStorage.setItem('tidelantern-1-q','0');window.freeze=1});
await p.goto('file://'+path.join(root,'dist/index.html'),{waitUntil:'domcontentloaded'});await p.waitForFunction(()=>window.game&&!document.querySelector('#go').disabled);
const u=await p.evaluate(()=>{const N=1536,S=192,C=JSON.parse(game.costs()),W=6,out=document.createElement('canvas');out.width=S*W;out.height=S*Math.ceil(C.length/W);const o=out.getContext('2d');o.imageSmoothingQuality='high';
  C.forEach((c,i)=>{if(c[2]==='Tools')return;const d=game.piece_icon(i,N),t=document.createElement('canvas');t.width=t.height=N;const g=t.getContext('2d',{willReadFrequently:true}),im=g.createImageData(N,N);let x0=N,x1=0,y0=N,y1=0;
    for(let y=0;y<N;y++)for(let x=0;x<N;x++){const a=((N-1-y)*N+x)*4,e=(y*N+x)*4;for(let k=0;k<4;k++)im.data[e+k]=d[a+k];if(d[a+3]){x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y)}}
    g.putImageData(im,0,0);const w=x1-x0+1,h=y1-y0+1,k=(S-12)/Math.max(w,h);let src=t,sx=x0,sy=y0,sw=w,sh=h;
    // Halve first so edges stay smooth.
    if(k<.5){const m=document.createElement('canvas');m.width=w/2;m.height=h/2;const q=m.getContext('2d');q.imageSmoothingQuality='high';q.drawImage(t,x0,y0,w,h,0,0,m.width,m.height);src=m;sx=sy=0;sw=m.width;sh=m.height}
    o.drawImage(src,sx,sy,sw,sh,(i%W)*S+(S-w*k)/2,(i/W|0)*S+(S-h*k)/2,w*k,h*k)});
  return out.toDataURL('image/webp',.86)});
fs.writeFileSync(path.join(root,'web/pieces.webp'),Buffer.from(u.split(',')[1],'base64'));console.log('web/pieces.webp',(u.length*.75/1024|0)+' KB');await b.close()})().catch(e=>{console.error(e);process.exit(1)});
