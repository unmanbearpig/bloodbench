"""Translate literal upstream Blood assertions into Rust test data. No Blood toolchain required."""
from pathlib import Path
import sys, json, re, ast
src = Path(sys.argv[1])
dest = Path(__file__).resolve().parents[1] / 'tests/data'
lit = r'"(?:[^"\\]|\\.)*"'
arr = rf'\[(?:{lit}(?:, )?)*\]'
def val(s):
    s=re.sub(r'(?<!\\)\\u\{([0-9A-Fa-f]+)\}', lambda m: r'\U%08x'%int(m[1],16),s)
    s=re.sub(r'(?<!\$)\$\{(\w+)\}',lambda m: substitutions[m[1]],s)
    return ast.literal_eval(s.replace('$$','$'))
def args(s):
    return [val(x) for x in re.findall(lit,s)]
for folder,group in [('apps/bgrep','cli'),('pkg/regex','regex'),('pkg/walk','glob')]:
    rows=[]
    for f in sorted((src/folder).glob('*_tests.blood')):
        # Locally interpolated multi-line prefixes in matching_tests.blood:2634-2656.
        substitutions={'px':r'abx\n'*64,'pr':r'ab]\n'*64,'p0':r'ab0\n'*64,'pf0':r'foo0\n'*64}
        strings={}
        options={}
        bindings={}
        for no,line in enumerate(f.read_text().splitlines(),1):
            if line.startswith('test '):
                bindings.clear();strings.clear();options.clear()
            var=re.match(r'\s*let (long_[abx]): str = "([a-z0-9]+)"',line)
            if var:substitutions[var[1]]=var[2]
            def add(*x):
                rows.append([f'{f.stem}:{no}',*x])
            if group=='cli':
                binding=re.fullmatch(rf'\s*let (\w+): str = ({lit})',line)
                if binding and '${' not in binding[2]:strings[binding[1]]=val(binding[2])
                if "xs1500.push" in line:strings["xs1500"]="x"*1500+"\n"
                binding=re.fullmatch(rf'\s*let (\w+): Options = argv_opts\(({arr})\)\?',line)
                if binding:options[binding[1]]=args(binding[2])
                mutate=re.match(r'\s*(\w+)(?:\.\w+)? = ',line)
                if mutate:
                    options.pop(mutate[1],None);strings.pop(mutate[1],None)
                m=re.fullmatch(rf'\s*assert whole_out\(({lit}|\w+), (\w+|argv_opts\(({arr})\)\?)\)\? == ({lit})\s*',line)
                if m and (m[1] in strings or m[1].startswith('"')) and (m[2] in options or m[3]) and not(m[1].startswith('"') and m[3]):
                    add("output",args(m[3]) if m[3] else options[m[2]],val(m[1]) if m[1].startswith('"') else strings[m[1]],val(m[4]))
                m=re.fullmatch(rf'\s*assert whole_out\(({lit}), argv_opts\(({arr})\)\?\)\? == ({lit})\s*',line)
                if m:add("output",args(m[2]),val(m[1]),val(m[3]))
                m=re.fullmatch(rf'\s*assert (!?)(?:t_)?parse_fails\(({arr})\)\s*',line)
                if m:add('parse',args(m[2]),'',str(bool(m[1])).lower())
                m=re.match(rf'\s*let (\w+): TypeFilter = t_types_for\(({arr})\)\?',line)
                if m:bindings[m[1]]=args(m[2])
                m=re.fullmatch(rf'\s*assert (!?)type_filter_allows_bytes\((\w+), ({lit})\)\s*',line)
                if m and m[2] in bindings:add("type",bindings[m[2]],val(m[3]),str(not m[1]).lower())
            if group=='glob':
                m=re.fullmatch(rf'\s*assert (!?)glob_at\(({lit}), 0(?:u64)?, ({lit}), 0(?:u64)?, \.(Sensitive|Insensitive)\)\s*',line)
                if m:add(val(m[2]),val(m[3]),m[4]=='Insensitive',False,not m[1])
                m=re.fullmatch(rf'\s*assert (!?)glob_at_bytes_with\(({lit}), b({lit}), (def|ci|flat|flat_ci)\)\s*',line)
                if m:add(val(m[2]),val(m[3]),'ci' in m[4],'flat' in m[4],not m[1])
            if group=='regex':
                m=re.match(rf'\s*let (\w+)(?:: [^=]+)? = compile_pcre\(({lit})\)\?',line)
                if m:bindings[m[1]]=val(m[2])
                m=re.fullmatch(rf'\s*assert pcre_span_eq\((\w+)\.find\(({lit})\), (\d+), (\d+)\)\s*',line)
                if m and m[1] in bindings:add('pcre',bindings[m[1]],val(m[2]),m[3]+'-'+m[4])
                m=re.fullmatch(rf'\s*assert (\w+)\.find\(({lit})\) is (?:Option\.)?None\s*',line)
                if m and m[1] in bindings:add('pcre',bindings[m[1]],val(m[2]),'none')
                for m in re.finditer(rf'(?:assert | && )(!?)(whole|whole_uni|whole_wide|v015_whole|v015_any|matches_any)\(({lit}), ({lit})\)(?: == (true|false))?(?= && |\s*$)',line):
                    add(m[2],val(m[3]),val(m[4]),m[5] or str(not m[1]).lower())
                m=re.fullmatch(rf'\s*assert (found|found_all|v015_first)\(({lit}), ({lit})\) == ({lit})\s*',line)
                if m:add(m[1],val(m[2]),val(m[3]),val(m[4]))
    print(group,len(rows))
    (dest/(group+'.jsonl')).write_text(''.join(json.dumps(r,ensure_ascii=False)+'\n' for r in rows))
