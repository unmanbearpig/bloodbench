"""Paired file vs Linux memfd test, with the same bytes and stdout in each round."""
from quiet import cases,exe,env,log,observation,read
import hashlib,json,os,random,resource,statistics as st,subprocess,time
from pathlib import Path

with os.fdopen(os.memfd_create('log50m'),'wb') as mem:
    mem.write(Path(log).read_bytes())
    mem.flush()
    path=f'/proc/{os.getpid()}/fd/{mem.fileno()}'
    assert Path(path).stat().st_size==50347177
    idle=[observation(5),observation(5)]
    def load(c):return sum(i['core_busy_pct'][c] for i in idle[-2:])/2
    while len(idle)<10 and min(load(16),load(17))>12:
        idle.append(observation(5))
    core=min((0,2,4,6),key=lambda c:load(c)+load(c+1))
    pin=core if load(core)+load(core+1)<10 else min((16,17),key=load)
    if load(pin)>12:raise RuntimeError(idle)
    reader=16 if pin!=16 else 17
    print('CPUs',pin,reader,'idle',idle,flush=True)
    os.sched_setaffinity(0,{reader})
    meta=dict(idle=idle,pin=pin,reader=reader,runs={})
    def run(label,case,in_ram):
        args,digest=cases[case]
        args=args.copy()
        if in_ram:args[-1]=path
        os.sched_setaffinity(0,{pin})
        before=resource.getrusage(resource.RUSAGE_CHILDREN)
        t=time.perf_counter_ns()
        p=subprocess.Popen([exe[label],*args],stdout=subprocess.PIPE,env=env)
        os.sched_setaffinity(0,{reader})
        data=p.communicate()[0]
        wall=(time.perf_counter_ns()-t)/1e6
        after=resource.getrusage(resource.RUSAGE_CHILDREN)
        if case=='source':data=b''.join(sorted(data.splitlines(True)))
        assert not p.returncode and hashlib.sha256(data).hexdigest()==digest
        return [round(wall,4),round(1000*(after.ru_utime-before.ru_utime),4),
                round(1000*(after.ru_stime-before.ru_stime),4),after.ru_minflt-before.ru_minflt]
    rand=random.Random(135)
    for case in ['regex','source']:
        rows=[]
        labels=list(exe)
        for i in range(-2,12):
            if i%2==0:rand.shuffle(labels)
            order=labels if i%2==0 else labels[::-1]
            row={}
            for label in order:
                for memory in ([i%2,1-i%2] if case=='regex' else [0]):
                    row[label+('-ram' if memory else '')]=run(label,case,memory)
            if i>=0:rows.append(row)
        print(case,{l:list(map(st.median,zip(*(r[l] for r in rows)))) for l in sorted(rows[0])},flush=True)
        meta['runs'][case]=dict(rows=rows,post=observation(1))
    Path('io.json').write_text(json.dumps(meta))
