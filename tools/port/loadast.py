from body import *
import pickle
def ast(pkg):
    path=Path(os.environ['D'])/(pkg+'.pickle')
    if path.exists() and all(p.stat().st_mtime<path.stat().st_mtime for p in Path('tools/port').glob('*.py') if p.name in ['syntax.py','body.py']):
        with open(path,'rb') as f:return pickle.load(f)
    it=load(Path(os.environ['B']),[pkg])
    assert not bodies(it)
    for i in it:
        if hasattr(i,'ast'):i.body=[]
    with open(path,'wb') as f:pickle.dump(it,f)
    return it
if __name__=='__main__':
    for pkg in ['regex','walk','bgrep']:
        it=ast(pkg)
        print(pkg,len(it),sum(i.kind=='test' for i in it))
