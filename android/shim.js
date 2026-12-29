// Stands in for the wasm module inside the Android app: the same calls, sent to the native library.
const wasm_bindgen=(()=>{const A=window.TideApp;let q=[],due=false;
  const flush=()=>{due=false;if(q.length){const b=JSON.stringify(q);q=[];A.send(b)}};
  const send=(n,a)=>{q.push([n,a]);if(!due){due=true;queueMicrotask(flush)}};
  const ask=(n,a)=>{flush();const r=A.call(n,JSON.stringify(a));return r?JSON.parse(r):undefined};
  const load=async()=>{for(;;){const r=ask('ready',[]);if(r===true)return;if(typeof r==='string')throw r;await new Promise(f=>setTimeout(f,120))}};
  class Game{constructor(_,seed,quality){A.quality(quality);send('restart',[seed])}free(){}draw(){}resize(){}
    set_me(p,d){send('set_me',[Array.from(p),d])}}
  for(const n of ['input','step','look','studio','shoulder','photo','aside','zoom','set_tool','set_piece','set_glaze','set_fold','rotate','set_free','set_taste','set_rules','lift','undo','pick','anchor','set_mark','travel','order_boat','tend_base','name_base','trade','eat','drink','next_arm','craft','shift','send_slot','stow','tidy','toss','use_slot','shut_chest','lan_join','lan_find','leave','introduce','say'])Game.prototype[n]=function(...a){send(n,a)};
  for(const n of ['hud','brief','relief','chart','roads','base','ships','trades','costs','rules','lore','save','load','me_default','pack','book','lan_host','lan_list','lan_state'])Game.prototype[n]=function(...a){return ask(n,a)};
  load.Game=Game;return load})();
