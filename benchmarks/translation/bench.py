import hashlib,json,os,random,resource,statistics as st,subprocess,sys,time
from pathlib import Path
S=Path(__file__).resolve().parent; R=Path('/home/unmbp/projects/stuff/bloodbench/target/release'); os.chdir(S/'bw')
EXE={'blood':S/'bgrep-ref','rust-avx2':S/'orig-unsafe','rust-safe':S/'orig-safe','new-avx2':S/'new-unsafe','new-safe':S/'new-safe','ripgrep':Path('/usr/bin/rg')}
ws=Path('corpus/pat400').read_text().strip().split('|'); A=lambda n:'|'.join(ws[:n])
log='corpus/log50m.txt';w10='corpus/words10k.txt';w80='corpus/words80k.txt'
C={
'log: regex':['-j1','svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}',log],
'log: regex -c':['-j1','-c','svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}',log],
'log: literal then regex':['-j1','ERROR.*ms=[89][0-9]{2}',log],
'log: literal':['-j1','ERROR',log],
'log: rare literal -n':['-j1','-n','NEEDLE_A',log],
'log: literal -i':['-j1','-i','needle_a',log],
'log: no match':['-j1','ZZZ_absent',log],
'log: \\w regex':['-j1','-c','trace=\\w+ msg=mu',log],
'log: context -C2':['-j1','-n','-C2','NEEDLE_A',log],
'log: invert -v -c':['-j1','-v','-c','INFO',log],
'log: 4 levels -c':['-j1','-c','ERROR|WARN|DEBUG|FATAL',log],
'log: replace -r':['-j1','-r','<$1>','level=(\\w+) svc=svc-0',log],
'log: PCRE lookahead':['-j1','-P','-c','ERROR(?=.*ms=8)',log],
'words: 8 alts -o':['-j1','-o',A(8),w80],
'words: 8 alts -w':['-j1','-w','-n',A(8),w80],
'words: 60 alts -c':['-j1','-c',A(60),w80],
'words: 60 alts -o':['-j1','-o',A(60),w80],
'words: 60 alts + regex -o':['-j1','-o','(?:'+A(60)+')[a-z]',w80],
'words10k: 400 alts -c':['-j1','-c',A(400),w10],
'words10k: 400 alts -o':['-j1','-o',A(400),w10],
'words10k: 400 alts -w':['-j1','-w','-c',A(400),w10],
'tree: source -n':['-j1','-n','pub fn','src/compiler'],
'tree: 10k files -j1':['-j1','-c','NEEDLE_A','corpus/tree'],
'tree: 10k files -j4':['-j4','-c','NEEDLE_A','corpus/tree'],
}
env={'PATH':'/usr/bin:/bin','HOME':str(S/'bw'),'LC_ALL':'C','BGREP_NO_CACHE':'1'}
def stat(): return [list(map(int,l.split()[1:9])) for l in open('/proc/stat') if l[:3]=='cpu' and l[3]!=' ']
def quiet(sec=4):
    a=stat();time.sleep(sec);b=stat();o=[]
    for x,y in zip(a,b):
        d=[q-p for p,q in zip(x,y)];t=max(sum(d),1); o.append((round(100*(d[0]+d[2])/t,1),round(100*d[1]/t,1)))
    return o
def pick():
    o=quiet(); return min(range(8,16),key=lambda c:o[c][0]*3+o[c][1]),o
def once(l,a,cores,rd):
    os.sched_setaffinity(0,cores); t=time.perf_counter_ns()
    p=subprocess.Popen([EXE[l],'--no-config',*a],stdout=subprocess.PIPE,stderr=subprocess.PIPE,env=env); os.sched_setaffinity(0,{rd})
    d=p.stdout.read(); _,s,u=os.wait4(p.pid,0); ms=(time.perf_counter_ns()-t)/1e6; p.returncode=os.waitstatus_to_exitcode(s); p.stdout.close();p.stderr.close()
    if a[-1].startswith(('src','corpus/tree')): d=b''.join(sorted(d.splitlines(True)))
    return round(ms,3),round((u.ru_utime+u.ru_stime)*1e3,3),hashlib.sha256(d).hexdigest()[:16],d.count(b'\n'),p.returncode
def setup():
    for i in range(10000):
        f=Path(f'corpus/tree/d{i//100:02}');f.mkdir(parents=True,exist_ok=True)
        (f/f'file_{i%100:03}.{(["log"]*4+["txt"]*3+["blood"]*2+["json"])[i%10]}').write_text(f'alpha beta gamma delta {i}\n' if i%37 else f'alpha beta gamma\nNEEDLE_A file {i}\n')
def main(out,rounds):
    load=quiet(); core,rd=(17,16) if load[17][0]+load[17][1]<=load[16][0]+load[16][1] else (16,17)
    multi=sorted(range(8,16),key=lambda c:load[c][0]*3+load[c][1])[:4]
    M=dict(core=core,reader=rd,tree4=multi,load=load,load1=os.getloadavg()[0],rounds=rounds,sha={k:hashlib.sha256(p.read_bytes()).hexdigest() for k,p in EXE.items()},runs={}); rng=random.Random(out)
    print('core',core,load[core],'reader',rd,load[rd],flush=True)
    for k,a in C.items():
        cs=set(multi) if '-j4' in a else {core}; T={l:[] for l in EXE}; dig={}
        for l in EXE: r=once(l,a,cs,rd); dig[l]=r[2:]
        order=list(EXE)
        for i in range(rounds):
            rng.shuffle(order)
            for l in order if i%2 else order[::-1]:
                r=once(l,a,cs,rd); assert r[2:]==dig[l]; T[l].append(r[:2])
        ev={}
        for l in EXE:
            os.sched_setaffinity(0,cs); v=[]
            for _ in range(3 if rounds>1 else 1):
                p=subprocess.run(['perf','stat','-x,','-e','cpu_atom/instructions/u,cpu_atom/cycles/u,cpu_atom/branch-misses/u','--',EXE[l],'--no-config',*a],stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,env=env,text=True)
                v.append([int(x.split(',')[0]) if x[0].isdigit() else None for x in p.stderr.splitlines() if 'cpu_atom/' in x])
            ev[l]=v
        M['runs'][k]=dict(args=a if len(a[-2])<80 else a[:-2]+[f'<{a[-2].count("|")+1} words>',a[-1]],digest=dig,t=T,ev=ev,post=quiet(.3)[core])
        json.dump(M,open(S/out,'w'))
        print(f'{k:27}',*(f'{l} {st.median(x[1] for x in T[l]):.1f}' for l in EXE),'same' if len(set(dig.values()))==1 else ('rg-differs' if len({v for q,v in dig.items() if q!='ripgrep'})==1 else 'DIFF'),dig['blood'][1],flush=True)
if __name__=='__main__':
    if sys.argv[1]=='setup': setup()
    else: main(sys.argv[1],int(sys.argv[2]))
