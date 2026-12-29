from syntax import *
from collections import Counter
import json,hashlib
base=Path(os.environ['B'])
items=load(base)
manifest={}
ids=set()
for x in items:
    record=manifest.setdefault(x.file,dict(sha256=hashlib.sha256((base/x.file).read_bytes()).hexdigest(),tests=[],declarations=0))
    if x.kind=='test':
        key=f'{x.file}:{x.line}'
        assert key not in ids
        ids.add(key);record['tests'].append([x.line,x.name])
    else:record['declarations']+=1
print(Counter(i.kind for i in items))
assert len(ids)==939 and len(manifest)==139,(len(ids),len(manifest))
Path('direct/source.json').write_text(json.dumps(manifest,indent=1,ensure_ascii=False)+'\n')
