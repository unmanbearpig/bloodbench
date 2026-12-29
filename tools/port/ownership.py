"""Move local aggregates and swap reusable scratch buffers where the source consumes them."""
import re
def moves(item,s):
    if item.file.endswith('parse/classes.blood') or item.file.endswith('parse/escapes.blood'):
        # ClassAcc and ClassItem values are explicitly consumed at handoff.
        s=s.replace('(*a).scratch.clone()','std::mem::take(&mut a.scratch)').replace('(*a).pending.clone()','std::mem::take(&mut a.pending)').replace('(*a).merged.clone()','std::mem::take(&mut a.merged)')
        s=re.sub(r'(?<![.)])\b(\w+(?:\.\w+)*)\.clone\(\)',r'\1',s)
    if item.name=='pat_word':
        s=re.sub(r'\(\*p\)\.(word|pcre_word|gc_table)\.clone\(\)',r'p.\1.as_ref()',s)
    if item.name=='pat_normalize_owned':
        s=s.replace('out.clone()','out').replace('list.clone()','list')
    if item.file.endswith('pike/vm.blood'):
        for name in ['pc','slots']:
            s=re.sub(r'let mut tmp_\w+: Vec<\w+> = \(\*w\).raw_cur_'+name+r'\.clone\(\);\n.*?\n.*?;',f'std::mem::swap(&mut w.raw_cur_{name},&mut w.raw_nxt_{name});',s)
    return s
