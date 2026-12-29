"""Recreate Blood v0.0.19's 50 MB CLI log and verify its upstream digest."""
import hashlib
from pathlib import Path
import sys

words = "alpha beta gamma delta epsilon zeta eta theta iota kappa lambda mu".split()
a,b=7,11
path=Path(sys.argv[1])
with path.open('xb') as f:
    for i in range(500_000):
        a=(a*251+11)%32749
        b=(b*241+7)%32719
        r=a*32719+b
        level={0:'ERROR',1:'WARN',2:'DEBUG'}.get(r%20,'INFO')
        suffix=' NEEDLE_A' if i%997==0 else ''
        f.write((f'2026-12-10T12:{i//60%60:02}:{i%60:02}Z level={level} svc=svc-{r%32:02} '
                 f'host=node-{r%128:03} req={i:07} ms={r%900+1:03} trace={r:08x} msg={words[r%12]}{suffix}\n').encode())
assert hashlib.sha256(path.read_bytes()).hexdigest()=='5cd8bb327d8124c941add4ff761722957628528ea7ac02b142b62b2ff62663a4'
