"""Module linking, trait dispatch and Blood's checked-error unions for the executable."""
import re,copy
from pathlib import Path
from loadast import *
def prefix(pkg,t):
    return re.sub(r'\b(?:regex\.(?:ucd\.)?|walk\.)(\w+)',lambda m:('rx_' if m[0].startswith('regex.') else 'walk_')+m[1],t)
def prepare(m):
    from emit import norm
    imports=[]
    for pkg,pre in [('regex','rx_'),('walk','walk_')]:
        source=ast(pkg)
        types={i.name for i in source if i.kind in ('enum','struct') and not i.file.endswith('_tests.blood')}
        def ty(t):
            t=t.replace('regex.ucd.','').replace('regex.','').replace('walk.','')
            return norm(re.sub(r'\b\w+\b',lambda k:pre+k[0] if k[0] in types and k[0]!='Set' or k[0]=='Set' and pkg=='regex' else k[0],t))
        group=[]
        for i in source:
            if i.kind=='test' or i.file.endswith('_tests.blood'):continue
            key=pre+i.name
            group.append(i.name.replace('.','_')+' as '+key.replace('.','_'))
            i.name=key;i.ret=ty(i.ret);i.errors=ty(i.errors)
            i.args=[(n,ty(t),z,d) for n,t,z,d in i.args]
            for v,args in i.variants.items():
                i.variants[v]=[(n,ty(t),z,d) for n,t,z,d in args]
                m.variants[v].append(key)
            m.names[key]=i
            if any(a=='derive' and 'Copy' in v for a,v in i.attrs):m.copies.add(key)
        imports.append('use direct_'+pkg+'::{'+',\n'.join(group)+'};')
    for i in m.items:
        if i.kind=='fn' and '.' in i.name:
            owner=i.name.split('.')[0]
            i.args=[(n,t.replace('Self',owner),z,d) for n,t,z,d in i.args]
            i.ret=i.ret.replace('Self',owner)
        if i.kind=='trait':
            rd=Reader(i.body)
            while rd:
                rd.pop('fn');n=rd.name()
                args=rd.pop('(').inside().fields()
                ret=rd.ty() if rd.eat('->') else '()'
                var='S' if i.name=='MatchSink' else 'P'
                sig=Item('fn',i.name+'.'+n,i.file,i.line,i.ns,[],args=[(k,norm(t).replace('Self',var),z,d) for k,t,z,d in args],ret=ret)
                m.names[sig.name]=sig
                m.names[var+'.'+n]=sig
    return '\n'.join(imports)
def traits(m,item):
    from emit import rust,argtype
    tr=item.name
    methods=[v for k,v in m.names.items() if k.startswith(tr+'.')]
    def signature(sig,body=''):
        args=['arg'+str(j)+': '+(argtype(t,z,m.copy) if j else ('&mut Self' if tr=='MatchSink' else '&Self')) for j,(k,t,z,d) in enumerate(sig.args)]
        return 'fn '+sig.name.split('.')[1]+'('+','.join(args)+')->'+rust(sig.ret)+(body or ';')
    out='pub trait '+tr+' {\n'+'\n'.join(signature(i) for i in methods)+'\n}\n'
    for ty in (['HumanSink','CollectSink','CountSink','OnlyMatchSink','InvertHumanSink','AdaptiveSpySink'] if tr=='MatchSink' else ['DotPair','ClassPair']):
        if ty=='AdaptiveSpySink':out+='#[cfg(test)]\n'
        out+='impl '+tr+' for '+ty+' {\n'
        for sig in methods:
            f=ty+'_'+sig.name.split('.')[1]
            vals=['arg'+str(k) for k in range(len(sig.args))]
            if tr=='PairScanner':vals[0]='*arg0'
            out+=signature(sig,'{'+f+'('+','.join(vals)+')}')+'\n'
        out+='}\n'
    return out
def rewrite(item,s):
    if item.kind=='trait':return s
    if item.gen:
        names=','.join(v+':'+{'S':'MatchSink','P':'PairScanner'}[v] for v in item.gen)
        s=s.replace('pub fn '+item.name+'(','pub fn '+item.name+'<'+names+'>(')
    s=re.sub(r'\b(?:S|MatchSink)_on_(\w+)\(',r'MatchSink::on_\1(',s)
    s=re.sub(r'\bPairScanner_(\w+)\(',r'PairScanner::\1(',s)
    s=s.replace('pub fn main()', 'pub fn blood_main()')
    s=s.replace('std_sys::IoError','IoError').replace('std_os::Errno','Errno')
    if item.name=='VERSION_TEXT':s=re.sub(r'= format!.*;', '= "bgrep 0.1.9";',s)
    return s

def modfile(mods,imports):
    return '''#![allow(non_snake_case,non_camel_case_types,non_upper_case_globals,unused,unreachable_code,unused_parens,non_shorthand_field_patterns)]
#![cfg_attr(not(feature="unsafe"),forbid(unsafe_code))]
use direct_regex::support::*;
use direct_walk::support::*;
use std::{cmp::Ordering,collections::{HashSet,HashMap}};
use scopeguard::defer;
type Bytes=Vec<u8>;
type TestError=Box<dyn std::error::Error>;
mod support;
use support::*;
''' + imports+'\n'+'\n'.join(mods)+'\n'
