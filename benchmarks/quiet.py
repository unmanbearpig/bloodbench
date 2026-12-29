"""Local Linux bgrep benchmark. Run in a prepared input directory, with cq paused."""
import hashlib, json, os, random, resource, statistics, subprocess, sys, time
from pathlib import Path

project=Path(__file__).resolve().parents[1]
exe={'safe':project/'target/release/bgrep-safe','unsafe':project/'target/release/bgrep-unsafe',
     'blood':Path.cwd()/'bgrep','rg14':Path.cwd()/'rg14','rg16':Path('/usr/bin/rg')}
log='corpus/log50m.txt'
pat='svc-(0[0-9]|1[0-5]).*ms=[89][0-9]{2}'
cases={
 'regex':(['-j1',pat,log],'ddf22ccd0ed11ebbf06c36470c816a7ebd2d9a10dd953b90d7ec583e90e2e0d5'),
 'count':(['-j1','-c',pat,log],'7b74ca3a33e92b7dd64cd610bc3a47eeb7735d6e4f691eb30357aba6e623e765'),
 'error':(['-j1','ERROR.*ms=[89][0-9]{2}',log],'fa9b4695f3b661b45b87835e1bfe079722c2063c7c57d0f0a6702ee7c184af03'),
 'literal':(['-j1','ERROR',log],'fa30dd9f5f9dcff1085a6718c9052a7528c48d438d36ce39ccc7bb4b07ff2c9f'),
 'source':(['-j1','-n','pub fn','src/compiler'],'73ea82259cdd070b5a5af853b0cec4b00e609eaa312e36dab4169cf97ecc1737'),
 'tree1':(['-j1','-c','NEEDLE_A','corpus/tree'],'1d24c1f5dd70a47fa147b49148cc9ed2c37d1c2d7cdf3d4f510be3daf59259c0'),
 'tree4':(['-j4','-c','NEEDLE_A','corpus/tree'],'1d24c1f5dd70a47fa147b49148cc9ed2c37d1c2d7cdf3d4f510be3daf59259c0')}
env={**os.environ,'LC_ALL':'C','BGREP_NO_CACHE':'1'}
for v in ['BGREP_CONFIG_PATH','RIPGREP_CONFIG_PATH','BGREP_CACHE']:env.pop(v,None)

def setup():
    path=Path('corpus/tree')
    for i in range(10000):
        folder=path/f'd{i//100:02}'
        if i%100==0:folder.mkdir(parents=True,exist_ok=True)
        ext=['log']*4+['txt']*3+['blood']*2+['json']
        s=f'alpha beta gamma delta {i}\n' if i%37 else f'alpha beta gamma\nNEEDLE_A file {i}\n'
        (folder/f'file_{i%100:03}.{ext[i%10]}').write_text(s)
    assert hashlib.sha256(Path(log).read_bytes()).hexdigest()=='5cd8bb327d8124c941add4ff761722957628528ea7ac02b142b62b2ff62663a4'
    for k,(flags,digest) in cases.items():
        for p in exe.values():
            data=subprocess.check_output([p,*flags],env=env)
            if k.startswith(('source','tree')):data=b''.join(sorted(data.splitlines(True)))
            assert hashlib.sha256(data).hexdigest()==digest,(k,p,len(data))
        print(k,len(data),flush=True)
if sys.argv[1:] == ['prepare']:
    setup()
    sys.exit()

def read():
    lines=Path('/proc/stat').read_text().splitlines()
    return [list(map(int,l.split()[1:9])) for l in lines if l.startswith('cpu')][1:]
def observation(seconds):
    a=read()
    t=time.monotonic()
    time.sleep(seconds)
    b=read()
    busy=[]
    for x,y in zip(a,b):
        z=[v-u for u,v in zip(x,y)]
        busy.append(round(100*(1-(z[3]+z[4])/max(sum(z),1)),2))
    return dict(seconds=time.monotonic()-t,core_busy_pct=busy,busy_cpus=round(sum(busy)/100,3),
                temp_C=int(Path('/sys/class/thermal/thermal_zone10/temp').read_text())/1000,
                load1=os.getloadavg()[0])
def run():
    print('settling',flush=True)
    idle=[observation(5),observation(5)]
    pairs=[(i,i+1) for i in (0,2,4,6)]
    def load(c):return sum(obs['core_busy_pct'][c] for obs in idle[-2:])/2
    def score(pair):return sum(map(load,pair))
    core=min(pairs,key=score)
    if score(core)>12:
        idle.append(observation(8))
        core=min(pairs,key=score)
    # LP cores 16 and 17 are single-thread cores on this 135H. Avoid sharing
    # a physical core with a busy sibling and keep the reader off the test CPUs.
    if score(core)<=12:
        pin=min(core,key=load)
        multi=[min(pair,key=load) for pair in pairs]
    else:
        pin=min((16,17),key=load)
        multi=sorted(range(8,16),key=load)[:4]
    if load(pin)>12:raise RuntimeError(('No quiet core',idle))
    drain=min((i for i in range(8,18) if i not in multi and i!=pin),key=load)
    pmu='cpu_core' if pin<8 else 'cpu_atom'
    os.sched_setaffinity(0,{drain})
    print('idle',idle,'cpu',pin,'tree4',multi,'reader',drain,flush=True)
    meta=dict(idle=idle,cpu=pin,tree4=multi,reader=drain,seed=1938,
              sha256={k:hashlib.sha256(p.read_bytes()).hexdigest() for k,p in exe.items()},
              runs={},events={})
    rng=random.Random(meta['seed'])
    def cpu():
        r=resource.getrusage(resource.RUSAGE_CHILDREN)
        return r.ru_utime+r.ru_stime
    output=Path('quiet.json')
    for k,(flags,digest) in cases.items():
        cores=multi if k=='tree4' else [pin]
        def once(label):
            os.sched_setaffinity(0,cores)
            c=cpu()
            start=time.perf_counter_ns()
            p=subprocess.Popen([exe[label],*flags],stdout=subprocess.PIPE,env=env)
            os.sched_setaffinity(0,{drain})
            data=p.communicate()[0]
            ms=(time.perf_counter_ns()-start)/1e6
            used=(cpu()-c)*1000
            if k.startswith(('source','tree')):data=b''.join(sorted(data.splitlines(True)))
            if p.returncode or hashlib.sha256(data).hexdigest()!=digest:raise RuntimeError((k,label,p.returncode,len(data)))
            return [round(ms,5),round(used,5)]
        labels=list(exe)
        for _ in range(3):
            rng.shuffle(labels)
            for name in labels:once(name)
        # A randomized rotation and its reverse give each arm equal exposure to each position.
        rows=[]
        usage0=read()
        for _ in range(2):
            rng.shuffle(labels)
            for i in range(len(labels)):
                order=labels[i:]+labels[:i]
                for seq in (order,order[::-1]):
                    rows.append({label:once(label) for label in seq})
        usage1=read()
        active=sum(sum(y-x for i,(x,y) in enumerate(zip(usage0[c],usage1[c])) if i not in (3,4)) for c in cores)*1000/os.sysconf('SC_CLK_TCK')
        test_cpu=sum(pair[1] for row in rows for pair in row.values())
        wall=sum(pair[0] for row in rows for pair in row.values())
        meta['runs'][k]=dict(args=flags,sha256=digest,rows=rows,other_core_fraction=(active-test_cpu)/wall/len(cores),post=observation(.8))
        output.write_text(json.dumps(meta))
        print(k,{l:round(statistics.median(row[l][0] for row in rows),3) for l in exe},flush=True)
    for label,path in exe.items():
        obs=[]
        for _ in range(3):
            p=subprocess.run(['taskset','-c',str(pin),'perf','stat','-x,','-e',','.join(pmu+'/'+event+'/u' for event in ['cycles','instructions','branches','branch-misses']),'--',path,*cases['regex'][0]],capture_output=True,env=env)
            if p.returncode or hashlib.sha256(p.stdout).hexdigest()!=cases['regex'][1]:raise RuntimeError(p.stderr)
            obs.append({l.split(',')[2]:int(l.split(',')[0]) for l in p.stderr.decode().splitlines() if (','+pmu+'/') in l})
        meta['events'][label]=obs
    meta['end']=observation(2)
    output.write_text(json.dumps(meta))
if __name__=="__main__":run()
