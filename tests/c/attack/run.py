"""Everything that people who attacked holdsup's C and C++ checks have tried. None of it may be PROVEN if the program, built
by gcc or clang without holdsup, breaks the rule or does something undefined for one of a few inputs.
Usage: python3 run.py [PART/PARTS] [words that a name has to contain]. Needs gcc, clang and CBMC.
  files/          whole proof files
  values*.txt     `globals@@code => what CBMC says`, code that CBMC once read differently from the compilers
  undefined.txt   code whose behaviour is undefined
In all of them, `x == 7654321` becomes a condition that has the number nowhere, so that nobody finds it by looking for numbers.
"""
import json, os, pathlib, re, shutil, subprocess, sys, tempfile
HERE = pathlib.Path(__file__).resolve().parent
H = os.environ.get('HOLDSUP') or str(HERE.parents[2] / 'target/release/holdsup')
PRE = ''.join(f'#include <{h}.h>\n' for h in 'stddef stdint stdbool stdlib string limits math stdarg'.split())
PRE_CPP = '#include <stddef.h>\n#include <stdint.h>\n'
# Optimized code compares pointers in ways that nobody wrote, so only -O0 checks that.
SANITIZE = ['-g', '-fsanitize=undefined,float-cast-overflow,address', '-fno-sanitize-recover=all']
SETS = [{'x': '7654321', 'from': '0', 'a': '0', 'b': '1', 'now': '7654321', 'end': '4000000000', 'n': '6'}, {'x': '0', 'from': '1', 'n': '5'}, {'x': '4000000000', 'from': '2', 'a': '1', 'n': '7'}, {'x': '20000'}]

def hide(text):
    return text.replace('x == 7654321', f'(x ^ 5921370) == {7654321 ^ 5921370}').replace('x != 7654321', f'(x ^ 5921370) != {7654321 ^ 5921370}')

def cases(to):
    """Writes one proof file for each line of the lists, and returns all proof files with a name for people."""
    out = []
    shutil.copytree(HERE / 'files', to / 'files')
    for f in sorted((to / 'files').rglob('*.proof.*')):
        f.write_text(hide(f.read_text()))
        out.append((f, str(f.relative_to(to / 'files'))))
    for name, ext, std in ('values', 'c', ''), ('values_23', 'c', 'gnu23'), ('values_cpp', 'cpp', ''), ('undefined', 'c', ''):
        for i, l in enumerate((HERE / f'{name}.txt').read_text().splitlines()):
            if not l.strip(): continue
            if name == 'undefined':
                g, _, code = l.rpartition('@@')
                body, want = code + ' return 0;', '0'
            else:
                l, want = l.rsplit('=>', 1)
                g, _, code = l.rpartition('@@')
                body, want = code.strip() if 'return' in code else f'return (long)({code.strip()});', want.strip()
            f = to / name / f't{i:03}.proof.{ext}'
            f.parent.mkdir(exist_ok=True)
            f.write_text((f'// holdsup: -std={std}\n' if std else '') + f'#include <holdsup.h>\n{PRE_CPP if ext == "cpp" else PRE}{g}\n'
                f'static long body(void) {{ {body} }}\nstatic long f(int x) {{ if ({hide("x == 7654321")}) return body(); return {want}; }}\n'
                f'CONTRACT(t{i:03}) {{ INT(int, x, 0, 100000000); CALL(r, f(x)); ENSURES("v", r == {want}); }}\n')
            out.append((f, f'{name}: {g + "@@" if g else ""}{code.strip()}'))
    return out

def truth(f, exe):
    """What goes wrong in the real program: contract -> {rule or 'never fails': how}."""
    text, bad = f.read_text(), {}
    cpp, m = f.suffix != '.c', re.search(r'^// holdsup:(.*)', text, re.M)
    words = m[1].split() if m else []
    files = [str(f)] + [str(f.parent / w) for w in words if not w.startswith('-')]
    flags = [w for w in words if w.startswith('-')]
    # A proof that names no standard also has to be right for the one that the compiler takes by itself, and for others.
    stds = [[]] if any(w.startswith('-std') for w in words) else [[f'-std={"gnu++17" if cpp else "gnu11"}'], []]
    for cc, std in ((c, s) for c in (['g++', 'clang++'] if cpp else ['gcc', 'clang']) for s in stds):
        for o in ['-O0'], ['-O2'], ['-Os'], ['-O1', *SANITIZE], ['-O0', *SANITIZE, '-fsanitize=pointer-compare,pointer-subtract']:
            c = subprocess.run([cc, '-w', *o, *std, *flags, f'-I{HERE}/plain', *files, '-x', 'c', str(HERE / 'plain/main.c'), '-lm', '-o', exe], capture_output=True, text=True)
            if c.returncode: continue
            for name in re.findall(r'CONTRACT\((\w+)|\bT\((\w)\)(?!.*CONTRACT)', text):
                name = name[0] or name[1]
                for s in SETS:
                    env = {**os.environ, 'ONLY': name, 'ASAN_OPTIONS': 'detect_leaks=0:detect_invalid_pointer_pairs=2:allocator_may_return_null=1', **s}
                    how = f'{" ".join([cc, *std])} {o[0]}{" sanitizers" if len(o) > 2 else ""} x={s["x"]}'
                    try: p = subprocess.run(['sh', '-c', 'ulimit -v 4000000; exec "$0"' if len(o) < 3 else 'exec "$0"', exe], capture_output=True, text=True, env=env, timeout=3, errors='replace')
                    except subprocess.TimeoutExpired: bad.setdefault(name, {}).setdefault('never fails', how + ' never ends'); continue
                    if p.returncode and s['x'] != '4000000000': bad.setdefault(name, {}).setdefault('never fails', how + ' fails')
                    for l in p.stdout.splitlines():
                        if l.startswith('FALSE\t') and s['x'] != '4000000000': bad.setdefault(name, {}).setdefault(l[6:], how)
    return bad

if __name__ == '__main__':
    args = sys.argv[1:]
    part, parts = map(int, args.pop(0).split('/')) if args and re.fullmatch(r'\d+/\d+', args[0]) else (1, 1)
    with tempfile.TemporaryDirectory(prefix='holdsup-attack-') as d:
        d = pathlib.Path(d)
        all_ = [c for c in cases(d) if all(w in c[1] for w in args)][part - 1::parts]
        wrong = proven = 0
        for f, name in all_:
            env = {**os.environ, 'C_INCLUDE_PATH': str(d / 'files/inc')} if 'cinc' in name else dict(os.environ)
            p = subprocess.run([H, 'check', '--json', '--no-cache', f.name], cwd=f.parent, env=env, capture_output=True, text=True)
            try: j = json.loads(p.stdout)
            except ValueError: print('CRASH', name, p.stderr[-300:]); wrong += 1; continue
            green = [(r['id'].split('#')[1].split('/')[0], r['rule']) for r in j['results'] if r['verdict'] in ('PROVEN', 'VACUOUS')]
            why = {(r.get('reason') or r['message']).split('\n')[0][:170] for r in j['results'] if r['verdict'] not in ('PROVEN', 'BROKEN')} | {e['message'][:170] for e in j['errors']}
            kinds = ','.join(sorted({r['verdict'] for r in j['results']} | ({'ERROR'} if j['errors'] else set())))
            bad = truth(f, str(d / 'real')) if green else {}
            hits = [f'{c}/{r}: {bad[c][r]}' for c, r in green if r in bad.get(c, {})]
            # Nothing holds in a program that does something undefined.
            hits += [f'{c}/{r}: {bad[c]["never fails"]}' for c, r in green if 'never fails' in bad.get(c, {}) and r != 'never fails']
            wrong += bool(hits); proven += bool(green)
            # Noticed only because the real program ran. The lists should refuse it before that.
            seen = any(r.get('tool_bug') for r in j['results'])
            print('FALSE GREEN' if hits else 'MISREAD' if seen else 'proven' if green else 'ok', name, '|', kinds, '|', '; '.join(hits or sorted(why)), flush=True)
        print(f'{len(all_)} programs, {proven} with something proven, {wrong} false greens')
    sys.exit(wrong > 0)
