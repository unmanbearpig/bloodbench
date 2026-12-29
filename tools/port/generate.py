from walkgen import adapt,modfile,ownership,reuse
from ownership import moves
from emit import *
import bgen
import traceback
for pkg in sys.argv[1:]:
    dst=Path('direct')/pkg/'src'
    dst.mkdir(parents=True,exist_ok=True)
    it=ast(pkg)
    m=Module(it)
    if pkg=='bgrep':imports=bgen.prepare(m)
    files=defaultdict(list)
    errors=[]
    for i in it:
        try:
            text=moves(i,m.generate(i))
            if pkg=='bgrep':text=bgen.rewrite(i,text)
            if pkg=='walk':text=reuse(i,ownership(i,adapt(i,text)))
            files[i.file].append(text)
        except Exception as e:
            if not errors:traceback.print_exc()
            errors.append((i.file,i.line,i.name[:36],str(e)[:75]))
    mods=[]
    for f,code in files.items():
        file='/'.join(f.split('/')[2:]).replace('.blood','.rs')
        p=dst/file;p.parent.mkdir(exist_ok=True,parents=True)
        p.write_text('// Ported from '+f+' (Blood 0.0.19, MIT, Anomaly).\n'+'\n'.join(code))
        mods.append(('#[cfg(test)]\n' if file.endswith('_tests.rs') else '')+'include!("'+file+'");')
    if pkg=='bgrep':(dst/'lib.rs').write_text(bgen.modfile(mods,imports))
    if pkg=='walk':(dst/'lib.rs').write_text(modfile(pkg,mods))
    if pkg=='regex':
        (dst/'lib.rs').write_text('''#![forbid(unsafe_code)]
#![allow(non_shorthand_field_patterns,non_snake_case,non_camel_case_types,non_upper_case_globals,unused,unreachable_code,unused_parens)]
pub mod support;
use support::*;
use std::{cmp::Ordering,collections::{HashSet,HashMap}};
type Bytes=Vec<u8>;
type TestError=Box<dyn std::error::Error>;
'''+'\n'.join(mods)+'\n')
    print(pkg,len(files),len(errors))
    for e in errors[:20]:print(e)
