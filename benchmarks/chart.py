import csv, json
from pathlib import Path
base=Path(__file__).resolve().parent
values={}
for row in csv.DictReader((base/'summary.csv').open()):
    values.setdefault(row['test'],{})[row['arm']]=[float(row[key]) for key in ('median_ms','p25_ms','p75_ms')]
html="""<!doctype html><html><meta charset="utf-8"><style>
body{font:14px var(--font-sans,system-ui);margin:0;color:var(--foreground,#202535)}
header,.row,footer{display:flex;align-items:center;gap:12px}
header{justify-content:space-between;margin:0 0 14px}
select{font:inherit;color:inherit;background:var(--card,#eee);border:1px solid var(--border,#ccc);border-radius:6px;padding:5px 6px;max-width:65%}
.row{height:35px;font-variant-numeric:tabular-nums}
label{width:106px}.track{flex:1;background:var(--secondary,#eee);height:13px;position:relative;border-radius:3px}
.bar{height:100%;border-radius:3px}b{width:82px;text-align:right}
i{position:absolute;top:5px;height:3px;background:var(--foreground,#222);min-width:1px}
footer{font-size:12px;opacity:.8;margin-top:12px}
@media(max-width:480px){header,.row{gap:6px;font-size:12px}label{width:88px}b{width:63px}}
</style><header><strong>Median time</strong><select aria-label="Workload" onchange="draw(this.value)">
<option value="regex">50 MB regex · print</option><option value="count">50 MB regex · count</option>
<option value="error">ERROR regex · print</option><option value="literal">ERROR literal · print</option>
<option value="source">Source search</option><option value="tree1">10k files · 1 thread</option><option value="tree4">10k files · 4 threads</option></select></header>
<div id="plot"></div><footer>20 runs · Tick marks the middle 50% · Lower is faster. Source and four-thread timings were noisy.</footer>
<script>
const rows=DATA,labels={safe:'Rust safe',unsafe:'Rust AVX2',blood:'Blood 0.0.19',rg14:'ripgrep 14',rg16:'ripgrep 16'};
function draw(k){
const vals=rows[k],max=Math.max(...Object.values(vals).map(row=>row[2]));
document.getElementById('plot').innerHTML=Object.keys(labels).sort((a,b)=>vals[a][0]-vals[b][0]).map(arm=>{
const [v,l,h]=vals[arm],color=arm=='safe'?'var(--chart-1,#406ad4)':arm=='unsafe'?'var(--chart-2,#08897d)':arm=='blood'?'var(--chart-3,#c88033)':'var(--muted-foreground,#858585)';
return `<div class="row"><label>${labels[arm]}</label><div class="track" title="${l.toFixed(2)}–${h.toFixed(2)} ms"><div class="bar" style="width:${100*v/max}%;background:${color}"></div><i style="left:${100*l/max}%;width:${100*(h-l)/max}%"></i></div><b>${v.toFixed(2)} ms</b></div>`;
}).join('')}
draw('regex')
</script></html>"""
(base/'results.html').write_text(html.replace('DATA',json.dumps(values)))
