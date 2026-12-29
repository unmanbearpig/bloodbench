from loadast import *
def visit(x):
    if isinstance(x,E):
        yield x
        yield from visit(x.a)
    if isinstance(x,(tuple,list)):
        for a in x:yield from visit(a)
it=ast(sys.argv[1])
es=[e for i in it for e in visit(getattr(i,'ast',None))]
print('kinds',Counter(x.k for x in es))
print('ids',Counter(x.v for x in es if x.k=='id' and x.v.startswith('std.')).most_common(115))
print('decls',Counter(x.ret for x in it).most_common(40))
print('duplicates',[k for k,v in Counter(x.name for x in it if x.kind!='test').items() if v>1][:20])
print('externals',[x.name for x in it if x.kind=='fn' and '.' in x.name][:28])
print('loop',Counter(x.v for x in es if x.k=='prefix'))
print('globals',Counter(x.v for x in es if x.k=='id' and x.v.startswith('.')).most_common(15))
print('ops',Counter(x.v for x in es if x.k=='op'))
print([str(i.ast)[:580] for i in it if i.name in ('accept','take','v015_mat','co_parse_refused_why')])
