import json,sys
from pathlib import Path
src=Path(sys.argv[1]).resolve(); S=src.parent; rows=json.load(open(src))
t='''<!doctype html><html><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>bgrep CPU time</title><style>
:root{--font-sans:system-ui,sans-serif;--foreground:#20242a;--background:#fff;--muted-foreground:#525c6b;--border:#d6dce4;--popover:#fff;--popover-foreground:#20242a;--chart-2:#005eb8;--chart-3:#ac4314;--radius:4px;--secondary:#e6eef8;--secondary-foreground:#103d70}
body{margin:0;font:13px/1.45 var(--font-sans);color:var(--foreground)}
.bar{display:flex;flex-wrap:wrap;gap:8px 18px;align-items:center;margin:0 0 10px}
.bar button{font:inherit;padding:4px 10px;border:1px solid var(--border);background:transparent;color:var(--foreground);border-radius:var(--radius);cursor:pointer}
.bar button[aria-pressed=true]{background:var(--secondary);color:var(--secondary-foreground)}
.k{display:inline-flex;gap:6px;align-items:center}
svg{display:block;width:100%}text{fill:var(--foreground);font:12px var(--font-sans)}.m{fill:var(--muted-foreground)}
.w{overflow-x:auto;margin-top:18px}table{border-collapse:collapse;width:100%;font-variant-numeric:tabular-nums}
th,td{padding:4px 7px;text-align:right;border-bottom:1px solid var(--border);white-space:nowrap}th{font-weight:500;color:var(--muted-foreground)}th:first-child,td:first-child{text-align:left}
#tip{position:absolute;pointer-events:none;display:none;background:var(--popover);color:var(--popover-foreground);border:1px solid var(--border);border-radius:var(--radius);padding:7px 10px;white-space:pre}
p{margin:0 0 10px;color:var(--muted-foreground)}</style></head><body>
<p>CPU time relative to Blood, log scale. Left is faster. Blood = 1×.</p>
<div class="bar"><span><button id="a" aria-pressed="true">AVX2 build</button> <button id="s" aria-pressed="false">Safe build</button></span><span id="leg" class="bar" style="margin:0"></span></div>
<div id="c"></div><div class="w"><table id="t"></table></div><div id="tip"></div>
<script>const D=__D__;let mode='avx2';
const ser=()=>[['new-'+mode,'Rust','var(--chart-2)',1],['ripgrep','ripgrep 16','var(--chart-3)',2]];
const mk=(s,x,y,c)=>s==0?`<circle cx="${x}" cy="${y}" r="7.5" fill="none" stroke="${c}" stroke-width="2"/>`:s==1?`<rect x="${x-4.5}" y="${y-4.5}" width="9" height="9" transform="rotate(45 ${x} ${y})" fill="${c}" stroke="var(--background)" stroke-width="1.5"/>`:`<path d="M${x} ${y-5.5}L${x+5.5} ${y+4.5}L${x-5.5} ${y+4.5}Z" fill="${c}" stroke="var(--background)" stroke-width="1.5"/>`;
const all=D.flatMap(r=>['new-avx2','new-safe','ripgrep'].map(k=>r[k].r));
const lo=Math.min(.5,...all)*.85,hi=Math.max(...all)*1.25;
function draw(){const W=Math.max(320,document.getElementById('c').clientWidth),n=W<520,L=n?128:178,R=14,h=26,T=22,H=T+h*D.length+8;
const X=v=>L+(W-L-R)*Math.log(v/lo)/Math.log(hi/lo);let o='';
for(const v of [.25,.5,.75,1,1.5,2,3,5,7,10,20,50,100,200,500,1000])if(v>lo&&v<hi&&!(n&&[2,5,20,50,200,500].includes(v)))o+=`<line x1="${X(v)}" x2="${X(v)}" y1="${T-4}" y2="${H-6}" stroke="${v==1?'var(--foreground)':'var(--border)'}"/><text class="m" x="${X(v)}" y="12" text-anchor="middle">${v}×</text>`;
D.forEach((r,i)=>{const y=T+h*i+h/2,s=ser(),v=s.map(q=>r[q[0]].r);o+=`<text x="0" y="${y+4}" ${n?'style="font-size:10px"':''}>${r.name.replace(/&/g,'&amp;')}</text><line x1="${X(Math.min(1,...v))}" x2="${X(Math.max(1,...v))}" y1="${y}" y2="${y}" stroke="var(--border)" stroke-width="2"/>`+s.map(q=>mk(q[3],X(r[q[0]].r),y,q[2])).join('')+`<rect data-i="${i}" x="0" y="${y-h/2}" width="${W}" height="${h}" fill="transparent"/>`});
c.innerHTML=`<svg role="img" aria-label="CPU time ratio to Blood per workload; same values in table" height="${H}" viewBox="0 0 ${W} ${H}">${o}</svg>`;
leg.innerHTML=ser().map(q=>`<span class="k"><svg style="width:18px" height="18" viewBox="0 0 18 18">${mk(q[3],9,9,q[2])}</svg>${q[1]}</span>`).join('');
c.querySelectorAll('[data-i]').forEach(e=>{e.onmousemove=v=>{const r=D[e.dataset.i];tip.textContent=r.name+'\\nBlood  '+r.blood.cpu.toFixed(1)+' ms\\n'+ser().map(q=>`${q[1]}  ${r[q[0]].cpu.toFixed(1)} ms  (${r[q[0]].r.toFixed(2)}×)`).join('\\n');tip.style.display='block';tip.style.left=Math.max(0,Math.min(v.pageX+12,innerWidth-tip.offsetWidth-8))+'px';tip.style.top=v.pageY+14+'px'};e.onmouseleave=()=>tip.style.display='none'})}
const c=document.getElementById('c'),tip=document.getElementById('tip'),leg=document.getElementById('leg');
document.getElementById('t').innerHTML='<tr><th>CPU ms, median</th><th>Blood</th><th>Rust AVX2</th><th>Rust safe</th><th>ripgrep</th></tr>'+D.map(r=>`<tr><td>${r.name.replace(/&/g,'&amp;')}</td>`+['blood','new-avx2','new-safe','ripgrep'].map(k=>`<td>${r[k].cpu>=1000?Math.round(r[k].cpu).toLocaleString('en'):r[k].cpu.toFixed(1)}</td>`).join('')+'</tr>').join('');
for(const [i,m] of [['a','avx2'],['s','safe']])document.getElementById(i).onclick=()=>{mode=m;a.setAttribute('aria-pressed',m=='avx2');s.setAttribute('aria-pressed',m=='safe');draw()};
const a=document.getElementById('a'),s=document.getElementById('s');draw();onresize=draw;</script></body></html>'''
(S/'results-rerun.html').write_text(t.replace('__D__',json.dumps(rows)))
