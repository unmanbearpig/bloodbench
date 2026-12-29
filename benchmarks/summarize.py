"""Raw measurements are in elapsed and child CPU milliseconds, in launch order."""
import csv, random, json, statistics as st
from pathlib import Path

base = Path(__file__).resolve().parent
result = json.loads((base/'quiet.json').read_text())
arms = list(result['sha256'])
with (base/'summary.csv').open('w') as file:
    table = csv.writer(file,lineterminator='\n')
    table.writerow(['test','arm','median_ms','cpu_ms','p25_ms','p75_ms','ratio_safe_over_arm','lo95','hi95'])
    for key,test in result['runs'].items():
        rows = test['rows']
        assert len(rows) == 20 and all(set(row)==set(arms) for row in rows)
        for arm in arms:
            assert all(sum(list(r)[i]==arm for r in rows)==4 for i in range(5))
            times=[r[arm][0] for r in rows]
            q=st.quantiles(times,n=4)
            ratios=[r['safe'][0]/r[arm][0] for r in rows]
            # Bootstrap reversed pairs of rounds together to preserve their order balance.
            rng=random.Random(935)
            boots=sorted(st.median(ratios[2*k+i] for k in rng.choices(range(10),k=10) for i in (0,1)) for _ in range(5000))
            vals=[st.median(times),st.median(r[arm][1] for r in rows),q[0],q[2],st.median(ratios),boots[125],boots[-126]]
            table.writerow([key,arm,*[round(v,5) for v in vals]])
        print(key,[round(st.median(r[arm][0] for r in rows),3) for arm in arms], 'busy CPUs',test['post']['busy_cpus'])
print('idle',result['idle'],'end',result['end'])
print('CPU events, headline')
for name,records in result['events'].items():
    print(name,{key:st.median(row[key] for row in records) for key in records[0]})
