"""Parse expressions, including context-dependent constructors, before emitting Rust."""
from syntax import *
from collections import Counter

prec={op:i for i,ops in enumerate([
    '= += -= *= /= %= &= |= ^= <<= >>=', 'catch','??','.. ..=','||','&&','is','== != > < <= >=','|','^','&','<< >>','+ -','* / %'
],1) for op in ops.split()}

class E:
    __slots__=('k','a','v','ln')
    def __init__(self,k,*a,v='',ln=0):self.k=k;self.a=a;self.v=v;self.ln=ln
    def __repr__(self):return str((self.k,self.v,*self.a))
def parse(t):
    return Parser(t.children)
def constructor(t):
    c=t.children
    if not c:return True
    return c[0] in ('..','move') or (len(c)==1 and c[0] not in ('break','continue','return','true','false')) or (len(c)>1 and c[1] in (':',','))
class Parser(Reader):
    def block(self):
        xs=[]
        while self:
            if self.eat(';'):continue
            x=self.expr()
            if self.eat(';') and not self:x=E('semi',x)
            xs.append(x)
        return E('block',*xs)
    def exprs(self):
        out=[]
        while self:
            label=self.at(1)==':'
            if label:
                n=self.pop();self.pop()
            x=self.expr()
            out.append(E('label',x,v=n) if label else x)
            if not self.eat(',') and self:self.fail('end of arguments')
        return out
    def fields_expr(self):
        out=[]
        while self:
            if self.eat('..'):
                out.append(E('base',self.expr() if self and self.at()!=',' else None))
            else:
                self.eat('move')
                name=self.pop()
                if self.eat(':'):x=self.expr()
                else:x=E('id',v=name)
                out.append(E('label',x,v=name))
            if not self.eat(',') and self and self.at(1)!=':':self.fail('end of fields')
        return out
    def arms(self):
        out=[]
        while self:
            pat=self.expr(2)
            guard=self.expr() if self.eat('if') else None
            self.pop('=>')
            val=self.expr()
            out.append((pat,guard,val))
            self.eat(',')
        return out
    def body(self):return parse(self.pop('{')).block()
    def atom(self):
        a=self.pop()
        if a=='let':
            lhs=self.expr(2)
            ty=self.ty() if self.eat(':') else ''
            self.pop('=')
            init=self.expr()
            other=self.body() if self.eat('else') else None
            return E('let',lhs,init,other,v=ty)
        if a in ('return','break','fail') and not (a=='fail' and self.at() in (':',',',';','')):
            return E(a,self.expr() if self and self.at() not in (';',',','=>','else') and self.at().line==a.line else None)
        if a=='continue':return E('continue',*(parse(self.pop()).exprs() if self.at()=='(' else []))
        if a in ('assert','assume','defer'):return E(a,self.expr())
        if a in ('scope','fork') and self.at()=='{':return E(a,self.body())
        if a=='provide':
            p=self.pop('{')
            return E('provide',self.body(),v=chain(p.children))
        if a in ('!','~','-','move','mut','try'):
            return E('prefix',self.expr(15),v=a)
        if a=='if':
            cond=self.expr();yes=self.body()
            no=(self.atom() if self.at()=='if' else self.body()) if self.eat('else') else None
            return E('if',cond,yes,no)
        if a=='match':
            val=self.expr()
            return E('match',val,parse(self.pop('{')).arms())
        if a=='for':
            target=self.expr(2)
            ty=self.ty() if self.eat(':') else ''
            self.pop('in')
            src=self.expr()
            body=self.body()
            return E('for',target,src,body,self.body() if self.eat('else') else None,v=ty)
        if a=='loop':
            params=self.pop().inside().fields() if self.at()=='(' else []
            return E('loop',params,self.body())
        if a=='while':return E('while',self.expr(),self.body())
        if a=='{':
            r=parse(a)
            if r.at()=='(' and r.at(1)=='->':
                params=r.pop().inside().fields();r.pop('->');ret=r.ty();r.pop('=>')
                return E('closure',[(n,t) for n,t,_,_ in params],r.block(),v=ret)
            return r.block()
        if a=='(':
            args=parse(a).exprs()
            if len(args)==1 and a.children[-1]!=',':return E('parens',args[0])
            return E('tuple',*args)
        if a=='[':
            r=parse(a)
            if ';' in a.children:
                val=r.expr();r.pop(';');return E('repeat',val,r.expr())
            return E('array',*r.exprs())
        if a in ('|','||'):
            params=[]
            if a=='|':
                while self.at()!='|':
                    n=self.pop()
                    ty=self.ty() if self.eat(':') else ''
                    params.append((n,ty));self.eat(',')
                self.pop('|')
            ty=self.ty() if self.eat('->') else ''
            return E('closure',params,self.body(),v=ty)
        if a=='.':
            if self.at()=='{':return E('struct',*parse(self.pop()).fields_expr(),v='.')
            a='.'+self.pop()
        if a[0].isdigit() or a.endswith(('"',"'")) or a in ('false','true'):return E('lit',v=a)
        if a=='..':return E('op',None,self.expr() if self else None,v='..')
        return E('id',v=a)
    def expr(self,level=1):
        line=self.at().line
        x=self.atom()
        while self:
            op=self.at()
            if op=='.' and op.line>self.at(-1).line and self.at(1)[:1].isupper():break
            if op=='.' and self.at(1)!='{' and not (self.at(-1) in ('{','(') and self.at(2)=='=>'):
                self.pop()
                name=self.pop()
                x=E('id',v=x.v+'.'+name) if x.k=='id' else E('dot',x,v=name)
            elif op=='<' and x.k in ('id','dot') and self.at(1)[0].isalpha() and self.at(1)[0].isupper() or (op=='<' and x.k in ('id','dot') and self.at(1) in ('regex','walk','u8','u16','u32','u64','bool','str','buf','i64','i32','std','[','(')):
                saved=self.i
                try:
                    if not any(t in ('>','>>') for t in self.tokens[self.i:self.i+20]):raise SyntaxError()
                    params=self.generic()
                    if self.at() not in ('(','.','{'):raise SyntaxError()
                    x=E('generic',x,v=params)
                    continue
                except (SyntaxError,IndexError):self.i=saved
                if prec[op]<level:break
                self.pop();x=E('op',x,self.expr(prec[op]+1),v=op)
            elif op=='(' and self.at(-1).line==op.line:
                x=E('call',x,*parse(self.pop()).exprs())
                if self.at()=='{' and '=>' in self.at().children and self.at().children.index('=>')<=2 and self.at().children[0] in ('mut','move'):
                    r=parse(self.pop());r.pop();n=r.pop();r.pop('=>')
                    x=E('callback',x,n,r.block())
            elif op=='[' and self.at(-1).line==op.line:
                x=E('index',x,parse(self.pop()).expr())
            elif op=='{' and x.k=='id' and x.v.split('.')[-1][:1].isupper() and constructor(op) and (self.at(1)!='else') and (not x.v.isupper()) and not (self.at(-1)=='{' or self.at(1)=='else'):
                x=E('struct',*parse(self.pop()).fields_expr(),v=x.v)
            elif op=='?':self.pop();x=E('question',x)
            elif op=='catch' and level<=2:
                self.pop();x=E('catch',x,parse(self.pop('{')).arms())
            elif op in prec and prec[op]>=level:
                self.pop()
                right=self.expr(prec[op]+1) if self and (op!='..' or self.at()!='{') else None
                x=E('op',x,right,v=op)
            else:break
        x.ln=line
        return x

def bodies(items,show=True):
    err=[]
    for item in items:
        if item.kind not in ('fn','test','const'):continue
        try:
            item.ast=Parser(item.body).block()
        except (SyntaxError,IndexError,RecursionError) as e:
            err.append((item,str(e)))
            if show:print(item.file,item.line,item.name[:28],str(e)[:140])
    print('errors',len(err),Counter(i.kind for i,_ in err),file=sys.stderr)
    return err
if __name__=='__main__':bodies(load(Path(os.environ['B'])))
