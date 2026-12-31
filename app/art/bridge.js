// Gives the page the "dictation" service it already asks for, backed by the app.
(()=>{const h={},post=m=>window.ipc.postMessage(m),$=id=>document.getElementById(id);
window.gs={final:t=>h.f&&h.f({text:t}),state:s=>h.s&&h.s({state:s}),note:t=>$('hint').textContent=t};
window.claude={use:async()=>({onPartial(){},onFinal:f=>h.f=f,onState:f=>{h.s=f;f({state:'idle'});post('ready')},start:async()=>post('toggle'),stop:()=>post('toggle')})};
$('fs').style.display='none';
const box=document.createElement('div');box.style.cssText='position:absolute;right:24px;top:20px;display:flex;gap:10px';
for(const[kind,list,at]of[['mic',CONFIG.mics,CONFIG.mic],['key',CONFIG.keys,CONFIG.key],['vol',['Sound off','Sound soft','Sound medium','Sound full'],CONFIG.vol]]){const s=document.createElement('select');s.setAttribute('aria-label',{mic:'Microphone',key:'Shortcut',vol:'Sound volume'}[kind]);
s.style.cssText='font:20px "EB Garamond",Garamond,serif;color:#27302b;background:#f3ecdcee;border:1px solid #a88d55;border-radius:20px;padding:6px 14px;max-width:440px';
list.forEach((t,n)=>s.add(new Option(t,n,false,n===at)));s.onchange=()=>post(kind+':'+s.value);box.append(s)}
$('stage').append(box);
const mic=$('mic'),css=document.createElement('style');
css.textContent='#mic{position:relative;--lv:0}#mic::before,#mic::after{content:"";position:absolute;border-radius:50%;pointer-events:none;z-index:-1}'+
'#mic::before{inset:-14%;background:radial-gradient(closest-side,#ffe2a0dd 35%,#c3adec77 66%,transparent);opacity:calc(.3 + var(--lv)*.7);transform:scale(calc(.9 + var(--lv)*.3));will-change:transform,opacity}'+
'#mic.live::after{inset:2%;border:2px solid #ffe9b8;box-shadow:0 0 24px #ffd985;animation:ring 1.8s ease-out infinite}@keyframes ring{from{transform:scale(.85);opacity:.9}to{transform:scale(1.35);opacity:0}}';
css.textContent+='#stage section{background:radial-gradient(closest-side,#fbf5e6 60%,#f8f0dcdd 80%,#f8f0dc00)}'+
'#stage #text{color:#14201a}#stage #status{color:#24352c}#stage #hint,#stage select{background:#fffaecf5!important;color:#14201a!important;box-shadow:0 2px 10px #0005}';
document.head.append(css);
const cv=document.createElement('canvas'),g=cv.getContext('2d'),hist=Array(30).fill(0);let level=0,last=0,prev=0,smooth=0;
cv.width=1120;cv.height=140;cv.style.cssText='position:static;width:560px;height:70px;margin:-8px 0 6px;opacity:0;transition:opacity .3s;pointer-events:none';mic.after(cv);
window.gs.level=v=>{level=v};
function wave(now){requestAnimationFrame(wave);const live=mic.classList.contains('live');cv.style.opacity=live?1:0;if(!live){mic.style.setProperty('--lv',0);level=0;hist.fill(0);return}
smooth+=(Math.max(0,level)-smooth)*(1-Math.exp(-Math.min(now-prev,50)/60));prev=now;if(now-last>500)last=now;while(now-last>=16){hist.unshift(smooth);hist.pop();last+=16}mic.style.setProperty('--lv',smooth.toFixed(3));const t=now/1000;g.clearRect(0,0,1120,140);const part=Math.min(1,(now-last)/16);g.lineCap='round';
for(let i=-29;i<=29;i++){const n=Math.abs(i),a=level<0?.25+.2*Math.sin(t*5-i*.4):(hist[n]+((n?hist[n-1]:smooth)-hist[n])*part)*(.7+.3*Math.sin(t*9-n*.8))+.04,h=Math.min(1,a*1.3)*(1-(n/32)**2)*60+2;
g.strokeStyle=n>18?'#8f79c4':n>8?'#b8934a':'#fff0c4';g.beginPath();g.moveTo(560+i*18,70-h);g.lineTo(560+i*18,70+h);g.globalAlpha=.25;g.lineWidth=20;g.stroke();g.globalAlpha=1;g.lineWidth=9;g.stroke()}}
requestAnimationFrame(wave)})();
