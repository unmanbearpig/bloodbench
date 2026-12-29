from pathlib import Path
def walksrc(s):
    s=s.replace('std_i64::MIN','i64::MIN').replace('std_sys::IoError','IoError').replace('std_os::Errno','Errno').replace('std_os::RawDirent','RawDirent')
    s=s.replace('::Single','ByteMode::Single') if False else s
    s=s.replace('".gitignore"))).as_bytes())?','".gitignore")).as_bytes()))?').replace("Some((self_a,had_dir_a))","Some((mut self_a,had_dir_a))")
    return s
def modfile(pkg,mods):
    return '''#![forbid(unsafe_code)]
#![allow(non_snake_case,non_camel_case_types,non_upper_case_globals,unused,unreachable_code,unused_parens,non_shorthand_field_patterns)]
pub mod support;
use support::*;
use direct_regex::support::*;
use std::{cmp::Ordering,collections::{HashSet,HashMap}};
type Bytes=Vec<u8>;
type TestError=Box<dyn std::error::Error>;
use scopeguard::defer;
#[cfg(test)]
#[global_allocator]
static HEAP:&stats_alloc::StatsAlloc<std::alloc::System>=&stats_alloc::INSTRUMENTED_SYSTEM;
#[cfg(test)] fn std_perf_heap_allocs()->usize{HEAP.stats().allocations}
'''+'\n'.join(mods)+'\n'

def adapt(item,s):
    import re
    s=walksrc(s)
    s=s.replace('::Posix = (std_path_host_flavor()', 'std_path_PathFlavor::Posix = (std_path_host_flavor()')
    s=s.replace('std_test_TempDir_path(td)','std_test_TempDir_path(td.clone())').replace('std_test_TempDir_close_quiet(td)','std_test_TempDir_close_quiet(td.clone())')
    s=s.replace('std::mem::take(&mut (item))','std::mem::take(item)')
    s=re.sub(r'\.contains\(([^\n]*?)\.to_owned\(\)\)',lambda m:'.contains(&('+m[1]+'.to_owned()))' if m[1].startswith('"') else m[0],s)
    s=s.replace('RawDirent{name_off: na,name_len: nl,dtype: dt}', 'RawDirent{name_off: na,name_len: nl,dtype: dt,..Default::default()}').replace('RawDirent{name_off: na,name_len: nl,dtype: 0u8}','RawDirent{name_off: na,name_len: nl,dtype: 0u8,..Default::default()}')
    s=re.sub(r'let \((slab,entries|names,items)\)',lambda m:'let (mut '+m[1].replace(',',',mut ')+')',s)
    s=s.replace('let ActiveDirJob{job: job,','let ActiveDirJob{job: mut job,')
    s=s.replace('let mut counts: (usize,usize) = scope;\n{\nlet mut t1 = fork;\n{','let mut counts: (usize,usize) = std::thread::scope(|scope|{\nlet t1=scope.spawn(||{').replace('run_steal_test_worker(&(root),&(sh),&(mask),&(visits),&(waits));\n};','run_steal_test_worker(&(root),&(sh),&(mask),&(visits),&(waits))\n});').replace('std_tasks_Task_join(t1)','t1.join()').replace('(c0,c1);\n};\nlet mut got_mask','(c0,c1)\n});\nlet mut got_mask')
    if item.name=='bucket_push':
        s=s[:s.index('let mut slot:')]+'m.insert(key.to_owned(),head).unwrap_or(0)\n}\n'
    s=s.replace('".gitignore"))).as_bytes())?','".gitignore")).as_bytes()))?').replace("Some((self_a,had_dir_a))","Some((mut self_a,had_dir_a))")
    return s

def ownership(item,s):
    import re
    if item.name=='bulk_mtime_ns':
        s=s[:s.index('let mut base:')]+'''let Some(base)=sec.checked_mul(1_000_000_000) else{
            return if sec>0{i64::MAX}else{i64::MIN}
        };
        base.saturating_add(nsec)
        }
        '''
    if item.name=='bucket_pop':
        s=s[:s.index('if (prev')]+'''if prev==0 {m.remove(key);} else if let Some(slot)=m.get_mut(key){*slot=prev;}
        }
        '''
    s=s.replace('mut x: &Self','mut x: &Glob').replace('(a).cmp(b.to_owned())','(a).cmp(b)')
    s=s.replace('.contains_str(','.contains_key(&').replace('job: oj,','job: mut oj,')
    s=s.replace('(*core).pending.push_str(&(PendingRawDir','(*core).pending.push((PendingRawDir')
    s=s.replace('((list)[i]).name;', '((list)[i]).name.clone();')
    s=s.replace('((items1)[0usize]).len()','((items1)[0usize]).len')
    s=re.sub(r'read_ignore_path_bytes\(&\((std_path_join\(.*?\))\)\)\?',r'read_ignore_path_bytes((\1).as_bytes())?',s)
    s=re.sub(r'Some\(Entry\{([^}\n]*?)(name|rel): ("[^"]*")([^}\n]*)\}\)',r'Some(Entry{\1\2:ref field\4}) if field==\3',s)
    s=s.replace('".gitignore"))).as_bytes())?','".gitignore")).as_bytes()))?').replace("Some((self_a,had_dir_a))","Some((mut self_a,had_dir_a))")
    return s

def reuse(item,s):
    s=s.replace("let mut v: String = (variants)[i].clone();","let v = &variants[i];")
    if item.name=='Glob':s=s.replace('Clone,Debug,PartialEq','Clone,Debug')
    if item.file.endswith('/glob.blood'):
        s=s.replace('let mut pat: String = (*g).pattern.to_owned();','let pat = &g.pattern;')
        s=s.replace('let mut g: Glob = (globs)[i].clone();','let g = &globs[i];')
        s=s.replace('buf: (*scratch).clone()', 'buf: std::mem::take(scratch)').replace('(*scratch) = es.buf.clone();','*scratch = es.buf;')
    return s
