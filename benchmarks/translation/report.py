import json,random,statistics as st,sys,csv
from pathlib import Path
S=Path(__file__).resolve().parent; M=json.load(open(S/sys.argv[1])); rng=random.Random(5)
A=['blood','rust-avx2','rust-safe','fixed-avx2','fixed-safe','ripgrep']
def ci(b,x):
    r=[p/q for p,q in zip(x,b)]; n=len(r)
    m=sorted(st.median(rng.choices(r,k=n)) for _ in range(2000)); return st.median(r),m[50],m[1949]
rows=[];out=[]
for k,v in M['runs'].items():
    row=dict(name=k,lines=v['digest']['blood'][1],same=len({tuple(d) for d in v['digest'].values()})==1,rust_same=len({tuple(d) for l,d in v['digest'].items() if l!='ripgrep'})==1,post=v['post'])
    for l in A:
        c=[x[1] for x in v['t'][l]];w=[x[0] for x in v['t'][l]];b=[x[1] for x in v['t']['blood']]; e=v['ev'][l]
        q=st.quantiles(c,n=4) if len(c)>1 else [c[0]]*3; r,lo,hi=ci(b,c)
        ev=[st.median(z[i] for z in e) if all(len(z)>i and z[i] for z in e) else None for i in range(3)]
        row[l]=dict(cpu=st.median(c),wall=st.median(w),q1=q[0],q3=q[2],r=r,lo=lo,hi=hi,ins=ev[0],cyc=ev[1],bm=ev[2])
        out.append([k,l,round(st.median(c),2),round(q[0],2),round(q[2],2),round(r,3),round(lo,3),round(hi,3),round(st.median(w),2),*ev,v['digest'][l][1],v['digest'][l][0]])
    rows.append(row)
with open(S/'summary.csv','w',newline='') as f:
    w=csv.writer(f,lineterminator='\n');w.writerow('workload,program,cpu_ms,cpu_p25,cpu_p75,cpu_ratio_to_blood,ratio_lo95,ratio_hi95,wall_ms,user_instructions,user_cycles,user_branch_misses,output_lines,output_sha256_16'.split(','));w.writerows(out)
json.dump(rows,open(S/'rows.json','w'))
g=lambda xs:st.geometric_mean(xs)
print(f"{'':27}"+''.join(f'{l:>13}' for l in A)+'   (CPU ms)   Minstr blood/avx2/fixed/safe/rg')
for r in rows: print(f"{r['name']:27}"+''.join(f"{r[l]['cpu']:13.1f}" for l in A),'  ',*(f"{(r[l]['ins'] or 0)/1e6:.0f}" for l in ['blood','rust-avx2','fixed-avx2','rust-safe','ripgrep']),'' if r['same'] else ' OUTPUT DIFF rust_same=%s'%r['rust_same'],'post',r['post'])
print()
for r in rows: print(f"{r['name']:27}"+''.join(f"{r[l]['r']:6.2f}[{r[l]['lo']:.2f}-{r[l]['hi']:.2f}]" for l in A[1:]))
for n,f in dict(all=lambda k:1,no400=lambda k:'400' not in k,log=lambda k:k.startswith('log'),tree=lambda k:k.startswith('tree'),words=lambda k:k.startswith('words:'),w400=lambda k:'400' in k).items():
    s=[r for r in rows if f(r['name'])]
    if s: print('geomean',n,len(s),{l:round(g([r[l]['r'] for r in s]),2) for l in A[1:]})
