"""Parser for the Blood v0.0.19 dialect used by bgrep, walk and regex."""
import re, sys, os
from pathlib import Path
from dataclasses import dataclass,field

def chain(ts):
    return ''.join(s if not s.children else s+chain(s.children)+close[s] for s in ts)
class Token(str):
    children=()
    def __new__(cls,value,line):
        self=str.__new__(cls,value)
        self.line=line
        return self
    def __reduce__(self):return Token,(str(self),self.line),self.__dict__
    def inside(self):
        return Reader(self.children)

close={'{':'}','(':')','[':']'}
token=re.compile(r'r"|\.\.=|r#\w+|\?\?|//[^\n]*|\s+|b?["\x27]|[a-zA-Z_]\w*|0[xX][0-9a-fA-F_]+(?:[ui]\d+)?|[0-9][0-9_]*(?:\.[0-9]+)?(?:[iuf]\d+)?|>>=|<<=|->|=>|\.\.|==|!=|<=|>=|&&|\|\||<<|>>|[+*/%&^|-]=|.',re.S)
def string_end(s,start,quote):
    i=start
    while i<len(s):
        if s[i]==quote:return i+1
        if s[i]=='\\' or s.startswith('$$',i):i+=2;continue
        if s.startswith('${',i):
            i=hole_end(s,i+2)
        else:i+=1
    raise SyntaxError(s[start:start+140])
def hole_end(s,i):
    while i<len(s):
        if s[i]=='}':return i+1
        if s[i]=='{':i=hole_end(s,i+1)
        elif s[i] in ('"',"'"):i=string_end(s,i+1,s[i])
        else:i+=1
    raise SyntaxError('unclosed interpolation')
def lex(s,ln=1):
    stack=[[]]
    i=0
    while i<len(s):
        m=token.match(s,i);value=m[0];j=m.end()
        if not (value.isspace() or value.startswith('//')):
            if value[-1] in ('"',"'"):
                j=(s.index(chr(34),j)+1 if value=='r"' else string_end(s,j,value[-1]));value=s[i:j]
            if value in close.values():
                if len(stack)==1 or close[stack[-2][-1]]!=value:raise SyntaxError((ln,value))
                stack.pop()
            else:
                t=Token(value,ln);stack[-1].append(t)
                if value in close:
                    t.children=[];stack.append(t.children)
        ln+=s.count('\n',i,j);i=j
    if len(stack)!=1:raise SyntaxError(('unclosed group',stack[-2][-1].line))
    return stack[0]

class Reader:
    def __init__(self,tokens):
        self.tokens=tokens
        self.i=0
    def __bool__(self):return self.i<len(self.tokens)
    def at(self,k=0):
        if 0<=self.i+k<len(self.tokens):return self.tokens[self.i+k]
        return Token('', self.tokens[-1].line if self.tokens else 0)
    def pop(self,kind=None):
        t=self.at()
        if not t or (kind and kind!=t):self.fail(kind)
        self.i+=1;return t
    def eat(self,kind):
        if self.at()==kind:return self.pop()
    def fail(self,want):
        raise SyntaxError(f'{self.at().line} expected {want}, near '+ ' '.join(str(x)[:48] for x in self.tokens[max(0,self.i-3):self.i])+ ' >> '+ ' '.join(str(x)[:48] for x in self.tokens[self.i:self.i+6]))
    def name(self):
        words=[self.pop()]
        while self.eat('.'):words.append(self.pop())
        return '.'.join(words)
    def attrs(self):
        ret=[]
        while self.eat('@'):
            a=self.name();args=self.eat('(')
            ret.append((a,chain(args.children) if args else ''))
        return ret
    def generic(self):
        out=[]
        if not self.eat('<'):return out
        while self and self.at() not in ('>','>>','>='):
            out.append(self.ty())
            if self.eat(':'):self.ty()
            if not self.eat(','):break
        if self.at() in ('>>','>='):
            self.tokens[self.i]=Token(self.at()[1],self.at().line)
        else:self.pop('>')
        return out
    def ty(self):
        self.eat('view');self.eat('mut');self.eat('move')
        if self.at()=='[':
            r=self.pop().inside();x=r.ty()
            if r.eat(';'):return '['+x+';'+chain(r.tokens[r.i:])+']'
            return '['+x+']'
        if self.at()=='(':
            return '('+','.join(self.pop().inside().types())+')'
        if self.at() in ('|','||'):
            a=self.pop()
            if a=='|':
                while self.at()!='|':a+=self.pop()
                a+=self.pop()
            if self.eat('->'):a+='->'+self.ty()
            return a
        name=self.name()
        a=self.generic()
        return name+('<'+','.join(a)+'>' if a else '')
    def types(self):
        out=[]
        while self:
            out.append(self.ty())
            if not self.eat(','):break
        return out
    def fields(self):
        out=[]
        while self:
            self.attrs()
            self.eat('pub') or self.eat('priv')
            mode=self.eat('mut') or self.eat('move') or self.eat('view') or ''
            name=self.pop();self.pop(':');ty=self.ty()
            default=[]
            if self.eat('='):
                while self and self.at() not in (',','priv','pub'):default.append(self.pop())
            out.append((name,ty,mode,default))
            if not self.eat(',') and self and self.at() not in ('priv','pub'):self.fail(',')
        return out
    def decls(self,file,ns,owner=''):
        while self:
            if self.eat(';'):continue
            attrs=self.attrs()
            while self.at() in ('priv','pub','linear','shareable','async'):self.pop()
            k=self.pop()
            if k=='namespace':
                ns=self.name();continue
            if k=='extern':self.pop('service');self.name();self.pop('{');continue
            if k=='layer':
                name=self.name();self.eat('(');self.pop(':');self.name();self.pop('{')
                continue
            if k=='impl':
                trait=self.ty();self.pop('for');name=self.ty()
                yield from self.pop('{').inside().decls(file,ns,name)
                continue
            if k not in ('fn','test','struct','enum','const','trait'):self.fail('declaration '+str(k))
            name=self.name() if k!='test' else self.pop()[1:-1]
            if name.startswith(ns+'.'):name=name[len(ns)+1:]
            if owner:name=owner+'.'+name
            item=Item(k,name,file,k.line,ns,attrs)
            if k=='const':
                self.pop(':');item.ret=self.ty();self.pop('=')
                while self and self.at() not in (';','priv','pub','test','@','impl','const','fn','struct','enum','layer','linear','shareable'):
                    item.body.append(self.pop())
            elif k=='struct':
                item.args=self.pop('{').inside().fields()
            elif k=='enum':
                r=self.pop('{').inside()
                while r:
                    r.attrs()
                    n=r.pop()
                    if r.at()=='{':fs=r.pop().inside().fields()
                    elif r.at()=='(':fs=[('value',t,'',[]) for t in r.pop().inside().types()]
                    else:fs=[]
                    item.variants[n]=fs
                    r.eat(',')
            elif k=='trait':
                item.body=self.pop('{').children
            else:
                if k=='test' and self.at()=='(':item.args=self.pop().inside().fields()
                if k=='fn':
                    item.gen=self.generic()
                    item.args=self.pop('(').inside().fields()
                    if self.eat('->'):item.ret=self.ty()
                    while self.at() in ('needs','fails','from','requires','ensures'):
                        ann=self.pop()
                        if ann in ('requires','ensures'):
                            while self and self.at()!='{':self.pop()
                        else:
                            a=chain(self.pop('{').children)
                            if ann=='fails':item.errors=a
                item.body=self.pop('{').children
            yield item
@dataclass
class Item:
    kind:str
    name:str
    file:str
    line:int
    ns:str
    attrs:list
    gen:list=field(default_factory=list)
    args:list=field(default_factory=list)
    ret:str='()'
    errors:str=''
    variants:dict=field(default_factory=dict)
    body:list=field(default_factory=list)

def load(base,packages=('regex','walk','bgrep')):
    paths=[(p,f) for p in packages for f in sorted((base/('apps' if p=='bgrep' else 'pkg')/p).rglob('*.blood')) if f.name!='package.blood']
    items=[]
    for p,f in sorted(paths,key=lambda pf:not pf[1].stem.endswith('_tests')):
        try:
            items.extend(Reader(lex(f.read_text())).decls(str(f.relative_to(base)),p))
        except SyntaxError as e:
            print(f.name,str(e)[:200])
    return items
if __name__=='__main__':
    from collections import Counter
    it=load(Path(os.environ['B']));print(Counter(x.kind for x in it))
