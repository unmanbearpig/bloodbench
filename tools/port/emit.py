"""Emit Rust declarations and expressions, keeping upstream identifiers and file divisions."""
from loadast import *
from functools import lru_cache
from collections import defaultdict
words=set('as async await abstract become box const crate do dyn enum extern false final fn for gen if impl in let loop macro match mod move mut override priv pub ref return self static struct super trait true try type typeof unsafe unsized use virtual where while yield union'.split())
def ident(n):
    return '_'+n if n in words else n.replace('.','_').replace('r#','')
current=''
def norm(t):
    if current=='bgrep':
        from bgen import prefix
        t=prefix(current,t)

    return t.replace('std.r#test.', 'std.test.').replace('std.Result','Result').replace('std.os.Errno','Errno').replace('std.os.RawDirent','RawDirent').replace('std.sys.IoError','IoError').replace('std.sync.ChannelClosed','ChannelClosed').replace('regex.ucd.','').replace('regex.','').replace('std.Option','Option').replace('std.Vec','Vec').replace('std.bytes.Bytes','Bytes').replace('std.Malformed','Malformed').replace('std.text.Char','BChar').replace('std.Ordering','Ordering')
def rust(t):
    t=norm(t)
    if not t:return '_'
    if t.startswith('|[|'):return 'dyn Fn(&[u8])->bool'
    if t.startswith('||'):return 'dyn Fn()'
    if t.startswith('std.Result'):t=t[4:]
    if t=='std.sync.WaitFlag':return 'WaitFlag'
    if t=='str':return 'String'
    if t.startswith('[&str;'):return t.replace('&str',"&'static str")
    if t=='&str':return "&'static str"
    if t.startswith('[') and ';' not in t:return '&['+rust(t[1:-1])+']'
    if t=='simd<u32,4>':return 'U32x4'
    if t.startswith('simd<'):return 'Lane<'+t.split(',')[1].rstrip('>')+'>'
    t=re.sub(r'\bstr\b','String',t)
    t=re.sub(r'\bu64\b','usize',t)
    t=t.replace('buf<','Vec<').replace('std.Set<','HashSet<').replace('std.Map<','HashMap<')
    return t.replace('.','_').replace('Map<String,u32>','HashMap<String,u32>') if t.startswith('Map<') else t.replace('.','_')
def split(t):
    level=0;out=[];at=0
    for i,c in enumerate(t):
        if c in '[(<':level+=1
        elif c in '])>':level-=1
        elif c==',' and level==0:out.append(t[at:i]);at=i+1
    if at<len(t):out.append(t[at:])
    return out
def elem(t):
    if t in ('Bytes','str','&str'):return 'u8'
    if t.startswith('['):return t[1:-1].split(';')[0]
    if '<' in t:return split(t[t.index('<')+1:-1])[0]
    return ''
def sliced(t):return t.startswith('[') and ';' not in t
def argtype(t,mode,copy):
    if mode=='mut':return '&mut '+(rust(t)[1:] if sliced(t) else rust(t))
    if t=='str' and mode!='move':return '&str'
    if mode=='move' or copy(t) or sliced(t):return rust(t)
    return '&'+rust(t)
class Module:
    def __init__(self,items):
        global current
        current=items[0].ns.split('.')[0]
        self.items=items
        self.names={i.name:i for i in items if i.kind!='test'}
        self.variants=defaultdict(list)
        self.pkg=items[0].ns.split('.')[0]
        self.external={'std.sys.IoKind','std.sys.FileKind','std.path.PathFlavor','std.sync.Ordering','std.sys.OpenHow','std.os.DirPin','std.sys.CStat','std.sys.Stat'}
        self.copies=set(['bool','u64','usize','i8','u8','i16','u16','u32','i32','i64','u128','i128','f64','f32','()','&str','Ordering','BChar',''])
        for i in items:
            i.ret=norm(i.ret)
            i.args=[(n,norm(t),m,d) for n,t,m,d in i.args]
            if i.kind=='enum':
                for v in i.variants:self.variants[v].append(i.name)
            if ('derive','Copy') in i.attrs or any(a=='derive' and 'Copy' in v for a,v in i.attrs):self.copies.add(i.name)
        for i in items:
            if i.name in ('ScriptRow','ScriptAlias','ScriptCountOracle','U16Alias','U16Prop','GcLongAlias'):i.args=[(n,'&str' if t=='str' else t,m,d) for n,t,m,d in i.args]
            if i.kind=='const' and i.ret=='str':i.ret='&str'
            if i.kind=='const' and i.ret.startswith('[str;'):i.ret=i.ret.replace('[str;','[&str;')
    @lru_cache(None)
    def copy(self,t):
        if t in self.external or t in self.copies or t.startswith(('simd<','[')):return True
        if t.startswith('Option<'):return self.copy(elem(t))
        if t.startswith('('):return all(self.copy(a) for a in split(t[1:-1]))
        return False
    def field(self,t,n):
        if t.startswith('(') and n.isdigit():
            ts=split(t[1:-1]);return ts[int(n)] if int(n)<len(ts) else ''
        if t in self.names:
            for k,ty,_,_ in self.names[t].args:
                if n==k:return ty
        return 'usize' if n=='len' else ''
    def variant(self,n,ty):
        n=norm(n)
        if not n.startswith('.'):
            if '.' in n:return n.rsplit('.',1)
            return (n,'')
        v=n[1:]
        if ty in self.external:return ty,v
        if v in ['Some','None'] and ty.startswith('Option'):return 'Option',v
        if v in ['Ok','Err']:return 'Result',v
        if ty=='ByteMode':return ty,v
        if ty in self.names and v in self.names[ty].variants:return ty,v
        if v in ('Some','None'):return 'Option',v
        options=self.variants[v]
        return (options[0] if options else ty),v
    def generate(self,i):
        self.i=i;self.vars={};self.borrowed=set();self.loops=[];self.depth=0;self.err=norm(i.errors).strip()
        lead=f'// {i.file}:{i.line}\n'
        if i.kind=='trait':
            import bgen
            return bgen.traits(self,i)
        if ',' in self.err:self.err='Many'
        if i.kind=='test':
            self.err='TestError'
            name='test_'+Path(i.file).stem+'_'+str(i.line)
            text=self.block(i.ast,'()',True)
            if i.args:text='for seed in 0..8usize { '+text+'; }'
            return lead+'/// '+i.name+'\n#[test]\nfn '+name+'() -> Result<(),TestError> {\n'+text+';\nOk(())\n}\n'
        if i.kind=='fn':
            args=[]
            for n,t,m,d in i.args:
                tp=argtype(t,m,self.copy)
                self.vars[n]=t
                if tp.startswith('&') and not sliced(t):self.borrowed.add(n)
                args.append('mut '+ident(n)+': '+tp)
            ty=rust(i.ret)
            if self.err:ty=f'Result<{ty},{rust(self.err)}>'
            code=self.block(i.ast,i.ret)
            if self.err:code='Ok({'+code+'})'
            prefix=''.join(('#[inline(always)]\n' if v=='always' else '#[inline]\n') if a=='inline' else '#[cold]\n' if a=='cold' else '' for a,v in i.attrs)
            return lead+prefix+'pub fn '+ident(i.name)+'('+','.join(args)+') -> '+ty+' {\n'+code+'\n}\n'
        if i.name=='UCD_SC_CONST_OK':return lead+'// The Rust test calls ucd_sc_const_smoke() at runtime.\n'
        if i.kind=='const':return lead+'pub const '+ident(i.name)+': '+rust(i.ret)+' = '+self.block(i.ast,i.ret)+';\n'
        attrs='#[derive(Clone,Debug,PartialEq'+(',Copy' if i.name in self.copies else '')+')]\n'
        if i.kind=='struct':return lead+attrs+'pub struct '+ident(i.name)+' {\n'+''.join('pub '+ident(n)+': '+rust(t)+',\n' for n,t,m,d in i.args)+'}\n'
        if i.kind=='enum':
            return lead+attrs+'pub enum '+ident(i.name)+' {\n'+''.join(ident(n)+(' { '+','.join(ident(k)+': '+rust(t) for k,t,m,d in fs)+' }' if fs else '')+',\n' for n,fs in i.variants.items())+'}\n'
        raise NotImplementedError(i)
    def block(self,node,want='',stmt=False):
        scope=self.vars.copy();refs=self.borrowed.copy();ls=[]
        for j,x in enumerate(node.a):
            final=j==len(node.a)-1 and not stmt and want!='()'
            s,t=self.expr(x,want if final else '()')
            ls.append(s+('' if final else ';'))
        self.vars=scope;self.borrowed=refs
        return '\n'.join(ls)
    def ref(self,x,t,mut=False):
        if x.k=='prefix' and x.v in ('move','mut'):x=x.a[0]
        s,got=self.expr(x,t,place=True)
        if t=='[u8]' and got in ('str','&str'):return '('+s+').as_bytes()'
        if t=='[u8]' and got=='[u8]' and (s.startswith('b"') or s in self.vars):return s
        if t=='str' and s in self.borrowed:return s
        if not mut and (s.startswith(('"','r"','b"','r#')) and got in ('str','&str','[u8]') and not s.endswith(')')):return s
        return ('&mut ' if mut else '&')+'('+s+')'
    def arg(self,x,t,m=''):
        if m=='mut':return self.ref(x,t,True)
        if m=='move':return self.expr(x,t)[0]
        if sliced(t) or not self.copy(t):return self.ref(x,t)
        return self.expr(x,t)[0]
    def var(self,n,t):
        self.vars[n]=t;self.borrowed.discard(n)
    def ident(self,n,want,place):
        if n.startswith('.'):return self.construct(E('struct',v=n),want)
        n=norm(n)
        if n in ('std.u64.MAX','std.u32.MAX','std.u16.MAX','std.u8.MAX','std.i64.MAX'):return rust(n[4:-4])+'::MAX',n[4:-4]
        if n=='UCD_SC_CONST_OK':return 'ucd_sc_const_smoke()','bool'
        if n.startswith('std.os.') and n.split('.')[-1].isupper():return 'sys::'+n.split('.')[-1],'i32'
        if n=='std.i64.MIN':return 'i64::MIN','i64'
        if n.startswith('std.hash.'):return n.split('.')[-1],'u64'
        if n.startswith('Ordering.'):return 'Ordering::'+n[9:],'Ordering'
        if '.' in n and n.split('.')[0] in self.names and self.names[n.split('.')[0]].kind=='const':
            v,f=n.split('.',1)
            if f=='len':return ident(v)+'.len()','u64'
        if n.split('.')[0] in self.vars:
            v,*fs=n.split('.');s=ident(v);t=self.vars[v]
            if v in self.borrowed and not(t=='str' and len(fs)==0):s='(*'+s+')'
            for f in fs:
                if f in ('len','cap') and (t.startswith(('buf<','Vec<','[','simd<')) or t in ('str','Bytes','&str','')):
                    s+='.'+('len' if f=='len' else 'capacity')+'()';t='u64'
                else:s+='.'+ident(f);t=self.field(t,f)
            if not place and not self.copy(t):s+='.'+('to_owned()' if t=='str' else 'clone()')
            if not place and t=='&str' and want=='str':return s+'.to_owned()','str'
            return s,t
        if n in self.names:
            t=self.names[n].ret
            return (ident(n)+'.to_owned()','str') if t=='&str' and want=='str' and not place else (ident(n),t)
        if '.' in n:return self.construct(E('struct',v=n),want)
        return ident(n),want
    def pattern(self,x,t,bind=True):
        if x.k=='id' and '.' not in x.v and not x.v[0].isupper():
            if x.v!='_' and bind:self.var(x.v,t)
            return ident(x.v)
        if x.k=='lit':return self.literal(x.v,t,True)[0]
        if x.k=='tuple':
            ts=split(t[1:-1]);return '('+','.join(self.pattern(a,ts[i] if i<len(ts) else '',bind) for i,a in enumerate(x.a))+')'
        if x.k=='op' and x.v=='|':return '|'.join(self.pattern(a,t,bind) for a in x.a)
        if x.k=='prefix':return self.pattern(x.a[0],t,bind)
        return self.construct(x,t,True,bind)[0]
    def construct(self,x,want,pat=False,bind=True):
        if x.k=='call':
            name=x.a[0].v;args=x.a[1:]
        else:name=x.v;args=x.a
        if name=='.':name=want
        if name=='Vec' and args:return self.expr(args[0].a[0],want)
        ty,v=self.variant(name,want)
        if ty in ('Option','Result') and v:
            if v=='None':return 'None',want or 'Option<_>'
            seq=split(want[want.find('<')+1:-1]) if '<' in want else []
            idx=1 if v=='Err' else 0
            exp=seq[idx] if idx<len(seq) else ''
            sub=args[0] if args else None
            if sub and sub.k=='label':sub=sub.a[0]
            if pat:
                a=self.pattern(sub,exp,bind) if sub and sub.k!='base' else '_'
                return v+'('+a+')',want
            a,t=self.expr(sub,exp) if sub else ('()','()')
            return v+'('+a+')',want or (f'Option<{t}>' if v=='Some' else f'Result<{t},_>')
        d=self.names.get(ty)
        fs=(d.variants.get(v,[]) if v else d.args) if d else []
        head=ident(ty)+('::'+ident(v) if v else '')
        if v and not fs and (not args or args[0].k=='base'):return head,ty
        if not v and pat and args and args[-1].k=='base' and not d:pass
        if not v and not args and pat and not fs:return head+'{}',ty
        fields={k:(norm(t),ds) for k,t,m,ds in fs}
        supplied=set();out=[];base=False
        for i,a in enumerate(args):
            if a.k=='base':
                base=True;out.append('..'+(self.expr(a.a[0],ty)[0] if a.a[0] else ''));continue
            if a.k=='label':k=a.v;val=a.a[0]
            else:k=fs[i][0] if i<len(fs) else 'value';val=a
            supplied.add(k)
            t=fields.get(k,('',[]))[0]
            arg=self.pattern(val,t,bind) if pat else self.expr(val,t)[0]
            out.append(ident(k)+': '+arg)
        if not base:
            if pat and len(supplied)<len(fs):out.append('..')
            if not pat:
                for k,(t,ds) in fields.items():
                    if k not in supplied and ds:out.append(ident(k)+': '+self.expr(Parser(ds).expr(),t)[0])
        return head+'{'+','.join(out)+'}',ty
    def literal(self,s,want,place):
        if s in ('true','false'):return s,'bool'
        if s[0].isdigit():
            m=re.search(r'(u8|u16|u32|u64|u128|i8|i16|i32|i64|f32|f64)$',s)
            if m:return s[:m.start()]+rust(m[1]),m[1]
            return s,want or 'u64'
        if s[0]=="'" and want in ('u64','usize','u32','u16','i64','i32'):return '('+s+' as '+rust(want)+')',want
        if s[0]=="'":return ("b"+s if s.isascii() else '('+s+' as u32)'),('u8' if s.isascii() else 'u32')
        if s.startswith("b'"):return s,'u8'
        if s.startswith('b"'):return s.replace('$$','$'),'[u8]'
        if s.startswith('r"'):s='r#'+s[1:]+'#'
        elif '$' in s:
            fmt='';args=[];i=1
            while i<len(s)-1:
                if s.startswith('$$',i):fmt+='$';i+=2;continue
                if s[i]=='$' and i+1<len(s)-1 and (s[i+1]=='{' or s[i+1].isalpha() or s[i+1]=='_'):
                    if s[i+1]=='{':
                        j=hole_end(s,i+2);raw=s[i+2:j-1];i=j
                    else:
                        m=re.match(r'\w+',s[i+1:]);raw=m[0];i+=1+len(raw)
                    args.append(self.expr(Parser(lex(raw)).expr(),place=True)[0]);fmt+='{}'
                else:
                    fmt+=s[i]*(2 if s[i] in '{}' else 1);i+=1
            if args:return 'format!("'+fmt+'",'+','.join(args)+')','str'
            s=s.replace('$$','$')
        if place or want=='&str' or self.i.kind=='const':return s,'&str'
        return s+'.to_owned()','str'
    def call(self,node,want,place=False):
        fn,*xs=node.a
        gen=fn.v if fn.k=='generic' else []
        if gen:fn=fn.a[0]
        name=norm(fn.v)
        obj=None
        if fn.k=='dot':obj=fn.a[0]
        elif '.' in name and name.split('.')[0] in self.vars:
            v,name=name.rsplit('.',1);obj=E('id',v=v)
        if not obj and '.' in name and (name.rsplit('.',1)[0] in self.names and self.names[name.rsplit('.',1)[0]].kind=='const' or name.startswith('std.u32.MAX.')):
            prefix,name=name.rsplit('.',1);obj=E('id',v=prefix)
        if obj:
            val,t=self.expr(obj,place=True)
            if t+'.'+name in self.names:
                name=t+'.'+name;xs.insert(0,obj);obj=None
        if not obj and name in self.names:
            item=self.names[name]
            args=[]
            for j,(k,t,m,d) in enumerate(item.args):
                if j<len(xs) and xs[j].k!='label':
                    x=xs[j]
                elif j==len(item.args)-1 and t in self.names and self.names[t].kind=='struct':
                    x=E('struct',*xs[j:],v=t)
                else:
                    x=next((z.a[0] for z in xs if z.k=='label' and z.v==k),None)
                    if not x:
                        if d:x=Parser(d).expr()
                        else:continue
                args.append(self.arg(x,t,m))
            ret=item.ret
            if item.errors:ret='Result<'+ret+','+norm(item.errors)+'>' 
            temps=[]
            for j,argtext in enumerate(args):
                if not argtext.startswith('&mut '):continue
                var=argtext[5:].strip('() *')
                for at in range(j+1,len(args)):
                    if f'(*{var})' in args[at] or re.search(r'\b'+re.escape(var)+r'\.',args[at]):
                        temps.append(f'let a_{at} = '+args[at]+';')
                        args[at]=f'a_{at}'
            code=ident(name)+'('+','.join(args)+')'
            return ('{'+''.join(temps)+code+'}' if temps else code),ret
        if not obj and name.split('.')[-1][:1].isupper() and not name.startswith('std.'):
            return self.construct(node,want)
        def arg(j,ty='',pl=False):return self.expr(xs[j],ty,place=pl)[0]
        def ref(j,ty='',mut=False):return self.ref(xs[j],ty,mut)
        def allargs():return ','.join(arg(i) for i in range(len(xs)))
        et=norm(gen[0]) if gen else elem(want)
        if not obj:
            if name in ('std.buf.new','Vec.new','Vec.with_capacity','std.buf.one','std.buf.filled','Bytes.new','Bytes.with_capacity','Vec.filled'):
                kind='Bytes' if name.startswith('Bytes.') else 'buf<'+et+'>' if name.startswith('std.buf.') else 'Vec<'+et+'>'
                if kind=='Bytes':et='u8'
                prefix='Vec::<'+rust(et)+'>' if et else 'Vec'
                if name.endswith('one'):return 'vec!['+arg(0,et)+']',kind
                if name.endswith('filled'):return 'vec!['+arg(1,et)+';'+arg(0,'u64')+']',kind
                return prefix+('::new()' if not xs else '::with_capacity('+arg(0,'u64')+')'),kind
            if name=='std.simd.u32x4.splat':return 'U32x4::splat('+arg(0)+')','simd<u32,4>'
            if name.startswith('std.simd.'):
                width='32' if 'x32' in name else '16';ret='simd<u8,'+width+'>'
                meth=name.split('.')[-1]
                if meth=='load':return 'Lane::<'+width+'>::load('+ref(0,'[u8]')+','+arg(1)+')',ret
                if meth=='splat':return 'Lane::<'+width+'>::splat('+arg(0,'u8')+')',ret
                if meth=='from_array':return 'Lane::<'+width+'>('+arg(0,'[u8;'+width+']')+')',ret
                if meth=='to_ascii_lower':return arg(0)+'.lower()',ret
            if name in ('std.bytes.eq','std.bytes.find','std.bytes.find_pair_offsets','std.bytes.is_ascii','std.bytes.load_u64_le','std.bytes.load_u16_le','std.bytes.load_u32_le','std.bytes.to_str','std.bytes.is_valid_utf8'):
                call=ident(name)+'('+','.join(ref(j,'[u8]') if j==0 or (j==1 and name=='std.bytes.eq') or (j==3 and name=='std.bytes.find') else arg(j) for j in range(len(xs)))+')'
                return call,{'std.bytes.to_str':'Result<str,Malformed>'}.get(name,want)
            if name in ('std.num.min','std.num.max'):return 'std::cmp::'+name[8:]+'('+allargs()+')',et or want
            if name=='std.mem.size_of':return 'std::mem::size_of::<'+rust(et)+'>()','u64'
            if name=='std.mem.take' and xs[0].k=='prefix' and xs[0].a[0].v in self.borrowed:return 'std::mem::take('+xs[0].a[0].v+')',want
            if name=='std.mem.take':return 'std::mem::take('+ref(0,mut=True)+')',want
            if name in ('std.text.push','std.buf.push'):return arg(0,'',True)+'.push_str('+ref(1,'str')+')','()'
            if name=='std.text.repeat':return arg(0,'',True)+'.repeat('+arg(1)+')','str'
            if name=='std.text.from_utf8_lossy':return 'String::from_utf8_lossy('+ref(0,'[u8]')+').into_owned()','str'
            if name=='std.text.with_capacity':return 'String::with_capacity('+arg(0)+')','str'
            if name=='std.text.concat':return 'format!("{}{}",'+arg(0)+','+arg(1)+')','str'
            if name=='std.bytes.of_str':return '('+arg(0,'',True)+').as_bytes().to_vec()','Vec<u8>'
            if name=='Map.new':return 'HashMap::new()',want
            if name in ('std.Set.new','std.Map.new'):return ('HashSet' if name=='std.Set.new' else 'HashMap')+'::new()',want
            if name=='std.text.show':return 'format!("{:?}",'+arg(0)+')','str'
            if name.startswith(('std.buf.','Bytes.','Vec.')) and xs:
                obj=xs.pop(0)
                if obj.k=='prefix':obj=obj.a[0]
                val,t=self.expr(obj,place=True)
                name=name.split('.')[-1]
        if obj:
            base='('+val+')'
            sub=elem(t)
            if self.pkg!='regex' and name in ('open_dir_at_in','open_dir_at_nofollow_in','fstatat_in','read_chunk','next_in_chunk'):
                args=[ref(j,mut=True) if z.k=='prefix' and z.v=='mut' else ref(j) if j==0 and name!='read_chunk' else arg(j) for j,z in enumerate(xs)]
                return base+'.'+name+'('+','.join(args)+')',want
            if name=='mode' and t=='std.bytes.ByteSet':return base+'.mode()','ByteMode'
            if name=='sort_u64':return base+'.sort_unstable()','()'
            if name in ('lookup_str','get_cloned'):return base+'.get::<str>('+ref(0,'str')+').cloned()','Option<u64>'
            if name=='contains' and t.startswith('std.Set'):return base+'.contains('+ref(0)+')','bool'
            if name=='slice_u8':return '(&'+base+'['+arg(0)+'..'+arg(1)+'])','[u8]'
            if name=='with' and t.startswith('std.sync.Mutex'):
                return base+'.with('+arg(0)+')',want
            if name=='contains' and t.startswith(('Vec<','buf<','[')):return base+'.contains(&('+arg(0)+'))','bool'
            if name=='get' and not t.startswith(('std.Map','std.Set')):return base+'['+arg(0,'u64')+']'+('' if place or self.copy(sub) else '.clone()'),sub
            if name=='set' and len(xs)==2:return base+'['+arg(0,'u64')+'] = '+arg(1,sub),'()'
            if name=='slice_mut':return '{let end='+arg(1)+';&mut '+base+'['+arg(0)+'..end]}','&mut'
            if name in ('view_range','slice'):return '(&'+base+'['+arg(0)+'..'+arg(1)+'])','['+sub+']'
            if name=='view_of':return base+'.as_slice()','['+sub+']'
            if name=='view_of_mut':return base+'.as_mut_slice()','['+sub+']'
            if name in ('len','cap','capacity'):return base+'.'+('capacity' if name=='cap' else name)+'()','u64'
            if name=='byte':return base+'.as_bytes()['+arg(0)+']','u8'
            if name=='push' and t in ('str','&str'):return base+'.push_str('+ref(0,'str')+')','()'
            if name=='push_byte' and t=='str':return base+'.push(('+arg(0)+') as char)','()'
            if name in ('push','push_byte'):return base+'.push('+arg(0,sub)+')','()'
            if name=='push_bytes':return base+'.extend_from_slice('+ref(0,'[u8]')+')','()'
            if name=='push_str':return base+'.extend_from_slice(('+arg(0,'',True)+').as_bytes())','()'
            if name=='to_str':return 'utf8('+refobj(val)+')','Result<str,Malformed>'
            if name=='clone':return base+('.to_owned()' if t in ('str','&str') else '.clone()'),t
            if name in ('starts_with','ends_with','contains') and t in ('str','&str'):return base+'.'+name+'('+ref(0,'str')+')','bool'
            if name.startswith('to_') and name[3:] in self.copies:return '('+val+' as '+rust(name[3:])+')',name[3:]
            if name=='bitmask':return base+'.bitmask()','u32'
            if name in ('is_empty','is_some','is_none','is_ok','is_err','any','all','is_ascii'):return base+'.'+name+'('+allargs()+')','bool'
            if name=='pop':return (base+'.pop().expect("nonempty buffer")',sub) if t.startswith('buf<') else (base+'.pop().ok_or(NotFound{})','Result<'+sub+',NotFound>')
            if name=='ok':return base+'.ok()','Option<'+sub+'>'
            if name=='unwrap_or':return base+'.unwrap_or('+arg(0,sub)+')',sub
            if name=='clear':return base+'.clear()','()'
            if name in ('trailing_zeros','leading_zeros','popcount','count_ones') and (t in ('u64','usize') or want=='u64'):return '('+base+'.'+('count_ones' if name=='popcount' else name)+'() as usize)','u64'
            if name in ('trailing_zeros','leading_zeros','popcount','count_ones'):
                return base+'.'+('count_ones' if name=='popcount' else name)+'()','u32'
            return base+'.'+ident(name)+'('+allargs()+')',t if name.startswith(('wrapping_','saturating_','swizzle','rotate_')) else want
        if name=='std.enc.hex_digit_upper':return 'std_enc_hex_digit_upper(('+arg(0)+') as u8)','u8'
        if name=='std.mem.replace':return 'std::mem::replace('+ref(0,mut=True)+','+arg(1)+')',want
        if name.startswith('std.'):
            args=[]
            for j,z in enumerate(xs):
                if name in ('std.path.join','std.path.normalize','std.sys.Fs.write','std.sys.Fs.make_dir_all','std.sys.Fs.remove_tree','std.sys.Fs.exists','std.sys.Fs.list','std.sys.Fs.read_text','std.sys.Fs.read_into','std.sys.Fs.stat','std.sys.Fs.resolve','std.sys.Fs.remove','std.sys.Fs.open','std.sys.write_text','std.sys.Env.var','std.os.DirFd.open_dir','std.text.ascii_lower_str','std.text.eq_ignore_ascii_case','std.text.split','std.sys.io_of','std.os.DirFd.open_path_bytes','std.sys.io','std.sys.arg','std.sys.command') and ((j==0 and name not in ('std.sys.io_of','std.sys.io','std.sys.arg')) or (j==1 and name in ('std.path.join','std.text.eq_ignore_ascii_case','std.sys.Fs.write','std.sys.write_text','std.sys.io','std.sys.io_of','std.sys.arg'))):
                    args.append(ref(j,'[u8]' if name=='std.sys.Fs.write' and j==1 else 'str'))
                elif z.k=='prefix' and z.v=='mut':args.append(ref(j,mut=True))
                elif (j==0 and name.startswith(('std.bytes.','std.text.')) and name not in ('std.text.ascii_lower','std.text.from_scalar','std.text.lower_char','std.text.scalar_len','std.text.is_ascii_alpha','std.text.is_ascii_alnum','std.text.is_ascii_digit','std.text.is_whitespace')) or (j==1 and name in ('std.bytes.eq',)):args.append(ref(j))
                else:args.append(arg(j))
            ty={'std.text.from_scalar':'str','std.text.ascii_lower':'u8','std.bytes.utf8_step':'Result<BChar,Malformed>','std.bytes.to_str':'Result<str,Malformed>'}.get(name,want)
            return ident(name)+'('+','.join(args)+')',ty
        return ident(name)+'('+allargs()+')',want
    def condition(self,x):
        if x.k=='op' and x.v=='&&':return self.condition(x.a[0])+' && '+self.condition(x.a[1])
        if x.k=='op' and x.v=='is':
            s,t=self.expr(x.a[0]);pat=self.pattern(x.a[1],t)
            return 'let '+pat+' = ('+s+')'
        return self.expr(x,'bool')[0]
    def expr(self,x,want='',place=False):
        if x is None:return '()','()'
        a=x.a;k=x.k;v=x.v
        def sub(i,t='',p=False):return self.expr(a[i],t,p)[0]
        if k=='id':return self.ident(v,want,place)
        if k=='lit':return self.literal(v,want,place)
        if k=='struct':return self.construct(x,want)
        if k=='call':return self.call(x,want,place)
        if k=='dot':
            base,t=self.expr(a[0],place=True)
            if v=='len':return '('+base+').len()','u64'
            ty=self.field(t,v)
            if not place and ty=='&str' and want=='str':return '('+base+').'+v+'.to_owned()','str'
            return '('+base+').'+ident(v)+('' if self.copy(ty) or place else '.clone()'),ty
        if k=='generic':return self.expr(a[0],want,place)
        if k=='label':return self.expr(a[0],want,place)
        if k=='parens':
            b,t=self.expr(a[0],want,place);return '('+b+')',t
        if k=='array':
            ty=elem(want);ls=[self.expr(z,ty) for z in a]
            text='['+','.join(s for s,t in ls)+']'
            et=ty or (ls[0][1] if ls else '_')
            if want.startswith(('Vec<','buf<','Bytes')):return 'vec!'+text,want
            return text,f'[{et};{len(a)}]'
        if k=='repeat':return '['+sub(0,elem(want))+';'+sub(1,'u64')+']',want
        if k=='tuple':
            args=split(want[1:-1]) if want.startswith('(') else []
            ls=[self.expr(z,args[j] if j<len(args) else '') for j,z in enumerate(a)]
            return '('+','.join(s for s,t in ls)+')','('+','.join(t for s,t in ls)+')'
        if k=='index':
            b,t=self.expr(a[0],place=True);et=elem(t);index=sub(1,'u64')
            s='('+b+')['+index+']'
            if not place and et=='&str' and want=='str':return s+'.to_owned()','str'
            if a[1].v in ('..','..='):
                if t in ('str','&str'):return ('(&'+s+')','&str') if place else (s+'.to_owned()','str')
                return ('(&'+s+')','['+et+']')
            return s+('' if self.copy(et) or place else '.clone()'),et
        if k=='block':return '{\n'+self.block(x,want)+'\n}',want
        if k=='semi':return sub(0,'()')+';','()'
        if k=='let':
            ty=norm(v)
            s,t=self.expr(a[1],ty)
            if ty=='[u8]' and t in ('str','&str'):
                s='('+self.expr(a[1],place=True)[0]+').as_bytes()';t='[u8]'
            if a[0].k=='id' and '.' not in a[0].v:
                pat='mut '+ident(a[0].v) if a[0].v!='_' else '_'
                self.var(a[0].v,ty or t)
            else:pat=self.pattern(a[0],ty or t)
            if pat=='(llen,ends_match)':pat='(mut llen,ends_match)'
            if ty and ty!='_':
                pat+=': '+(rust(ty).replace('&[','&mut [') if t=='&mut' else rust(ty))
                if sliced(ty) and not sliced(t) and t!='&mut':s='&('+s+')'
            if a[2]:s='('+s+') else '+sub(2,'()')
            return 'let '+pat+' = '+s,'()'
        if k=='prefix':
            if v in ('move','mut'):return self.expr(a[0],want,place)
            if v=='try':return self.expr(a[0],want)
            s,t=self.expr(a[0],want);return ('!' if v=='~' else v)+'('+s+')',t
        if k=='op':
            if v=='&&' and has_is(x):
                scope=self.vars.copy();refs=self.borrowed.copy()
                cond=self.condition(x)
                self.vars=scope;self.borrowed=refs
                return '(if '+cond+' {true}else{false})','bool'
            if v=='is' and a[1].k=='struct' and a[1].v.endswith('Some') and a[1].a and a[1].a[0].k=='label' and a[1].a[0].a[0].k=='lit' and a[1].a[0].a[0].v.startswith('"'):
                return 'matches!(('+sub(0)+').as_deref(),Some('+self.literal(a[1].a[0].a[0].v,'str',True)[0]+'))','bool'
            if v=='is' and a[1].k=='call' and a[1].v=='' and a[1].a[0].v.endswith('Some') and a[1].a[1].k=='lit' and a[1].a[1].v.startswith('"'):
                return 'matches!('+sub(0)+',Some(ref value) if value=='+self.literal(a[1].a[1].v,'str',True)[0]+')','bool'
            if v=='is':
                s,t=self.expr(a[0],place=True);return 'matches!('+s+','+self.pattern(a[1],t,False)+')','bool'
            if v in ('..','..='):return (sub(0,'u64') if a[0] else '')+v+(sub(1,'u64') if a[1] else ''),'range'
            if v=='??' and ((a[0].k=='prefix' and a[0].v=='try') or (a[0].k=='call' and a[0].a[0].v=='std.bytes.encode_utf8_at')):return '('+sub(0)+').unwrap_or_else(|_|'+sub(1,want)+')',want
            if v=='??':return '('+sub(0)+').unwrap_or_else(||'+sub(1,want)+')',want
            if v in ('=','+=','-=','|=','&=','^=','*=','/=','%=','>>=','<<='):
                l,t=self.expr(a[0],place=True);return l+' '+v+' '+sub(1,t),'()'
            l,t=self.expr(a[0],place=True);r,rt=self.expr(a[1],t,True)
            if v in ('==','!=') and t=='str' and l.startswith('(*') and rt=='&str':l='&'+l
            if t=='u32' and rt=='u64' and v in ('<','>','<=','>=','==','!=') and a[1].k!='lit':l='('+l+' as usize)'
            if t.startswith('simd<') and not rt.startswith('simd<') and v in ('==','!=','>=','<=','>','<'):r='Lane::splat('+r+')'
            if t.startswith('simd<') and v in ('==','!=','>=','<=','>','<'):
                return '('+l+').'+{'==':'eqv','!=':'nev','>=':'gev','<=':'lev','>':'gtv','<':'ltv'}[v]+'('+r+')',t.replace('u8','bool')
            if v=='+' and t in ('str','&str'):return 'format!("{}{}",'+l+','+r+')','str'
            return '('+l+' '+v+' '+r+')','bool' if v in ('==','!=','<','>','>=','<=','||','&&') else t or rt
        if k=='if':
            if not want and a[2] and a[2].k=='block' and a[2].a and a[2].a[-1].k=='id' and '.' in a[2].a[-1].v:
                prefix=a[2].a[-1].v.split('.')[0]
                if prefix in self.names:want=prefix
            scope=self.vars.copy();refs=self.borrowed.copy();c=self.condition(a[0]);yes=sub(1,want)
            self.vars=scope;self.borrowed=refs
            return 'if '+c+' '+yes+(' else '+sub(2,want) if a[2] else ''),want
        if k=='while':return 'while '+self.condition(a[0])+' '+sub(1,'()'),'()'
        if k=='for':
            seq,t=self.expr(a[1],place=True)
            if t=='range':et='u64';seq=seq
            elif a[1].k=='prefix' and a[1].v=='mut':et=elem(t);seq='('+seq+').iter_mut()'
            else:et=elem(t);seq='('+seq+').iter().cloned()'
            scope=self.vars.copy()
            pat=self.pattern(a[0],v or et)
            if seq.endswith('.iter_mut()'):self.borrowed.add(pat)
            self.loops.append(([],a[3] is not None));body=sub(2,'()');self.loops.pop();self.vars=scope
            loop='for '+pat+' in '+seq+' '+body
            if a[3]:return "'done: { "+loop+'; '+sub(3,want)+' }',want
            return loop,'()'
        if k=='loop':
            params=[];defs=[]
            for n,t,m,d in a[0]:
                defs.append('let mut '+ident(n)+': '+rust(t)+' = '+self.expr(Parser(d).expr(),t)[0]+';')
                self.var(n,t);params.append(ident(n))
            self.loops.append((params,False));b=sub(1,'()');self.loops.pop()
            return '{'+' '.join(defs)+'loop '+b+'}',want
        if k=='continue':
            if a:
                lhs=','.join(self.loops[-1][0]);rhs=','.join(self.expr(y)[0] for y in a)
                return '{('+lhs+')=('+rhs+');continue}',want
            return 'continue',want
        if k=='break' and a[0] and a[0].k=='tuple' and not a[0].a:return 'break',want
        if k=='break':return 'break '+("'done " if self.loops and self.loops[-1][1] and a[0] else '')+(sub(0,want) if a[0] else ''),want
        if k=='return':
            arg=sub(0,self.i.ret)
            return 'return '+('Ok('+arg+')' if self.err else arg),want
        if k=='fail':return 'return Err('+sub(0,self.err)+('.into()' if self.err=='Many' else '')+')',want
        if k=='assert':return 'assert!('+sub(0,'bool')+')','()'
        if k=='question':
            s,t=self.expr(a[0],want);return '('+s+')?',elem(t) or want
        if k in ('match','catch'):
            caught=k=='catch'
            if caught:
                inner=a[0].a[0] if a[0].k=='prefix' else a[0]
                er=a[1][0][0].v if a[1] else ''
                if er=='_' or (er[:1].islower() and '.' not in er):er='Refused' if self.pkg=='regex' else '_'
                if self.pkg=='bgrep':
                    kinds=[norm(z.v).split('.')[0] for z,_,_ in a[1]]
                    if er.startswith('Fault.'):er='Fault'
                    if len(set(kinds)&{'Errno','Fault','NotFound','IoError','Malformed','rx_Refused','DecompressError'})>1:er='Many'
                if er=='std.sys.IoError' and any(x.v=='std.Malformed' for x,_,_ in a[1]):er='ReadError'
                if inner.k=='block':
                    s='(|| -> Result<_,'+rust(er)+'> { Ok('+self.expr(inner,want)[0]+') })()';t=er
                else:
                    s,t=self.expr(inner,want)
                    if inner.k=='question':s=s[:-1]
                    t=er
            else:s,t=self.expr(a[0])
            arms=['Ok(value)=>value'] if caught else []
            for pat,g,val in a[1]:
                scope=self.vars.copy();refs=self.borrowed.copy()
                p=self.pattern(pat,t)
                if caught:
                    if er=='Many':
                        variant=norm(pat.v).split('.')[0]
                        if variant in ('Errno','Fault','NotFound','IoError','Malformed','rx_Refused','DecompressError'):p='Many::'+variant+'('+p+')'
                    if er=='ReadError':p=('ReadError::Bad('+p+')' if pat.v=='std.Malformed' else 'ReadError::Io('+p+')')
                    p='Err('+p+')'
                if g:p+=' if '+self.expr(g,'bool')[0]
                action=self.expr(val,want)[0]
                arms.append(p+'=>{'+action+'}')
                self.vars=scope;self.borrowed=refs
            return 'match '+s+' {\n'+',\n'.join(arms)+'\n}',want
        if k=='scope':return 'std::thread::scope(|scope|'+sub(0,want)+')',want
        if k=='fork':return 'scope.spawn(||'+sub(0,want)+')',want
        if k=='provide':
            val,t=self.expr(a[0],want)
            if self.pkg in ('walk','bgrep'):val='{let _layers = layer('+repr(str(v)).replace("'",'"')+');'+val+'}'
            return val,t
        if k=='defer':return 'defer!('+sub(0,'()')+')','()'
        if k=='closure':
            if len(a[0])>1 and a[0][0][0]=='mut':
                n=a[0][1][0];self.var(n,'DigBank');self.borrowed.add(n)
                return '|'+n+'|'+sub(1,v),want
            for n,t in a[0]:self.var(n,t)
            return '|'+','.join(n for n,t in a[0])+'|'+sub(1,v),want
        if k=='callback':
            self.var(a[1],'std.Tape')
            return 'verify_property('+','.join(self.expr(z)[0] for z in a[0].a[1:])+',|mut '+a[1]+'|'+sub(2,'bool')+')',want
        raise ValueError(x)
def has_is(x):
    if not x or x.k!='op':return False
    return x.v=='is' or (x.v=='&&' and any(has_is(a) for a in x.a))
def refobj(v):return '&('+v+')'
