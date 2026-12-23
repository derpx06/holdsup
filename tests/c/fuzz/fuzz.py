"""Writes random C and C++ functions, runs them to learn what they return for a few inputs, and asks holdsup to prove
that (`eq` rules) and the opposite (`ne` rules). Every answer but the right one, or a refusal, is a mistake.
Every other seed comes from wide.py, which has everything that holdsup lets through. Those also run as gcc and clang build them with -O0 and -O2.
Usage: python3 fuzz.py FIRST_SEED LAST_SEED [--plant 'NAME OTHER'] [--lines]. With --lines, the numbers are lines of lines.txt instead, whose
code people chose because a prover could easily get it wrong.
 Every third seed is C++. Needs gcc and clang.
--plant lets the prover read NAME as OTHER, such as `float double`, to see that this gets noticed. HOLDSUP is the program, if it is another one.
"""
import os,re,random,subprocess,json,sys,pathlib,tempfile,collections,concurrent.futures as cf
import wide
ROOT=pathlib.Path(__file__).resolve().parents[3]
H=os.environ.get('HOLDSUP',str(ROOT / 'target/release/holdsup'))
ENV=dict(os.environ)
def gen(R,cpp):
    T=['uint32_t','uint8_t','int8_t','int16_t','uint16_t','uint64_t','int32_t']
    def e(d,vs):
        if d==0 or R.random()<.15: return R.choice(vs+['(a)','(b)','(r)','gs','xs[1]','s.a','p->b',str(R.randint(0,9)),'0x80000000u','-1','(uint32_t)d'])
        x=lambda:e(d-1,vs); u=lambda:f'(uint32_t)({x()})'
        c=R.randrange(22)
        if c<5: return f'({u()} {R.choice("+-*&|^")} {u()})'
        if c==5: return f'({x()} {R.choice("&|^")} {x()})'
        if c==6: return f'({x()} / (({x()} & 7) + 1))'
        if c==7: return f'({x()} % (({x()} & 7) + 1))'
        if c==8: return f'({u()} {R.choice(["<<",">>"])} ({x()} & 31))'
        if c==9: return f'((int32_t)({x()}) >> ({x()} & 31))'
        if c==10: return f'({b(d-1,vs)} ? {x()} : {x()})'
        if c==11: return f'xs[({x()}) & 3]'
        if c==12: return f'({R.choice(T)})({x()})'
        if c==13: return f'h{R.randrange(2)}({x()})'
        if c==14: return f'(uint32_t)((uint64_t)({x()}) * ({u()}) >> 9)'
        if c==15: return f'({b(d-1,vs)} {R.choice(["&&","||"])} {b(d-1,vs)})'
        if c==16: return f'(int)({R.choice(["floor","ceil","trunc","round","rint","fabs"])}((double)(int16_t)({x()}) / {R.choice(["4","3","0.7"])}))'
        if c==17: return f'((double)({x()}) * 0.37 > (float)({x()}) / 3)'
        if c==18: return f'*(xs + (({x()}) & 3))'
        if c==19: return f'(~({x()}))'
        if c==20: return f'(!({x()}))'
        return f'(int)sizeof({x() if R.random()<.1 else R.choice(T+["xs","s","ys","r"][:len(T)+(4 if vs!=["x"] else 0)])})'
    def b(d,vs): return f'({e(d,vs)}) {R.choice(["<","<=","==","!=",">"])} ({e(d,vs)})'
    def s(d,vs):
        c=R.randrange(13); x=lambda:e(2,vs)
        if c<3: return f'r = {x()};'
        if c==3: return f's.a = {x()};'
        if c==4: return f'xs[({e(1,vs)}) & 3] = {x()};'
        if c==5: return f'p = ({b(1,vs)}) ? &s : &t; p->b = {x()};'
        if c==6: return f'gs += {x()};'
        if d and c==7: return f'if ({b(1,vs)}) {{ {s(d-1,vs)} }} else {{ {s(d-1,vs)} }}'
        if d and c==8: return f'for (int j = 0; j < {R.randint(1,3)}; j++) {{ {s(d-1,vs+["j"])} {R.choice(["","if (r == 3) break;","if (r & 1) continue;"])} {s(0,vs)} }}'
        if d and c==9: return f'switch (({x()}) & 3) {{ case 0: {s(d-1,vs)} break; case 2: {s(d-1,vs)} default: {s(d-1,vs)} }}'
        if c==10: return f't = s; t.a++; r ^= t.a;'
        if c==11: return f'memcpy(ys, xs, sizeof xs); ys[r & 3] ^= 5; r += ys[1] + ys[(r >> 3) & 3];' if not cpp else f'r += s.a;'
        return f'd = (double)(uint16_t)({x()}) / 4; r {R.choice(["+=","-=","^=","|="])} {x()};'
    body=' '.join(s(2,['a','b','r']) for _ in range(4))
    t=R.choice(T)
    return f'''#include <stdint.h>
#include <math.h>
#include <string.h>
static uint32_t gs = 5;
struct S {{ {R.choice(T)} a; {R.choice(T)} b; }};
static uint32_t h0({R.choice(T)} x) {{ return {e(1,["x"])}; }}
static {t} h1(uint32_t x) {{ uint32_t r = x; if (x > 9) return {e(1,["x"]).replace("h1","h0")}; return r * 3; }}
static uint32_t f(int32_t a, int32_t b) {{ uint32_t r = 0; double d = 1.5; {R.choice(T)} xs[4] = {{1, 2, 3, 4}}; {R.choice(["uint32_t ys[4];" ,"int8_t ys[32];"])} struct S s, t, *p = &t; s.a = 1; s.b = 2; t = s; {body} return r * 31u + s.a + t.b * 7u + xs[1] + gs + (uint32_t)d; }}
'''.replace('static uint32_t h0','struct S s0 = {1, 2}; static const uint32_t xs0[4] = {1, 2, 3, 4};\nstatic uint32_t h0',1)
def fix(src): # helpers have no locals: give them file-level ones
    out=[]
    for l in src.split('\n'):
        if ' h0(' in l[:22] or ' h1(' in l[:22]:
            k=l.index('{'); l=l[:k]+l[k:].replace('xs[','xs0[').replace('(xs +','(xs0 +').replace('s.a','s0.a').replace('p->b','s0.b').replace('(uint32_t)d','7u')
            if ' h0(' in l[:22]: l=l.replace('h1(','(').replace('return h0(','return (').replace('h0(','(') if False else l[:l.index('{')]+l[l.index('{'):].replace('h0(','(').replace('h1(','(')
        out.append(l)
    return '\n'.join(out)
def complete():
    """Stops if the generators no longer make every kind of code in kinds.txt. Otherwise this would test less than it says, without a word."""
    def body(s): # without the parts that are always there
        return s.split('heap[1] = 2;\n')[1].split('\n  r = r * 31u')[0] if 'heap[1] = 2;' in s else s.split('t = s; ',1)[1].split(' return r * 31u')[0]
    made={'old':[body(fix(gen(random.Random(n),n%3==0))) for n in range(1500)]}
    for cpp in False,True: made['wide c'+'++'*cpp]=[body(wide.write(random.Random(n),cpp)) for n in range(1000)]
    made['wide c23']=[body(wide.write(random.Random(n),False,True)) for n in range(1000)]
    for part in (pathlib.Path(__file__).parent/'kinds.txt').read_text().removeprefix('== ').split('\n== '):
        name,*kinds=part.rstrip('\n').split('\n')
        for m in made:
            if m.split()[:len(name.split())]==name.split() or m=='wide c23' and name=='wide c':
                lines='\n'.join(made[m])
                gone=[k for k in kinds if not re.search(k,lines,re.M)]
                if gone: sys.exit(f'no function in `{m}` has {gone} any more, so this would test less than it says')
def planted(what,d):
    """A copy of holdsup's files where CBMC gets another meaning for a word."""
    for x in ['.tools','bin','frontends']:
        if x!='frontends' and (ROOT/x).exists(): os.symlink(ROOT/x,f'{d}/{x}')
    os.makedirs(f'{d}/frontends/c')
    for f in (ROOT/'frontends/c').iterdir():
        if f.is_file(): (pathlib.Path(d)/'frontends/c'/f.name).write_bytes(f.read_bytes()+(f'\n#define {what}\n'.encode() if f.name=='prove.h' else b''))
    ENV['HOLDSUP_HOME']=d
LINES=(pathlib.Path(__file__).parent/'lines.txt').read_text().splitlines() if '--lines' in sys.argv else None
def line(n):
    before,code=LINES[n-1].split('@@')
    return ''.join(f'#include <{h}.h>\n' for h in (['stdint'] if 'c++' in before else ['math','stdint','stdlib','string']))+before+'\nstatic uint32_t f(int32_t a, int32_t b) {'+code+' }\n'
def number(R):
    return R.choice([R.randint(-9,9),R.randint(-9,9),R.randint(-2**31,2**31-1),R.randint(-70000,70000),2**31-1,-2**31,R.choice([-1,1])*(1<<R.randint(4,30))])
RANGE=['-9, 9','INT32_MIN, INT32_MAX']
def one(seed,d):
    cpp='c++' in LINES[seed-1] if LINES else seed%3==0; big=seed%2==1 or bool(LINES)
    new='c23' in LINES[seed-1] if LINES else big and seed%10==5 and not cpp; std=['-std=gnu23'] if new else []
    R=random.Random(seed); ext,cc=('cpp','clang++') if cpp else ('c','gcc')
    for n in range(30):
        src=line(seed) if LINES else wide.write(R,cpp,new) if big else fix(gen(R,cpp))
        if cpp and not big: src=re.sub(r'\b(floor|ceil|trunc|round|rint|fabs)\(\(double\)','((double)',src.replace('#include <math.h>\n',''))
        pts=[(number(R),number(R)) if big and not LINES else (R.randint(-9,9),R.randint(-9,9)) for _ in range(5)]
        open(f'{d}/m.{ext}','w').write('#include <stdio.h>\n#include <unistd.h>\n#include <sys/wait.h>\n'+src+'int main(void){ '+''.join(f'if(!fork()){{ printf("%u\\n", f({a},{b})); fflush(stdout); _exit(0);}} {{int w; wait(&w); if(w){{ puts("dead"); fflush(stdout);}}}}' for a,b in pts)+'}')
        if subprocess.run([cc,'-w',*std,'-fsanitize=undefined,address,float-cast-overflow','-fno-sanitize-recover=all',f'{d}/m.{ext}','-o',d+'/m','-lm'],capture_output=True).returncode==0: break
    else: return 'no program',src
    out=subprocess.run([d+'/m'],capture_output=True,text=True).stdout.split()
    # Compilers must agree, or the program should not have been let through.
    split=False
    if big:
        for c in [cc,'clang++' if cpp else 'clang']:
            for o in ['-O0','-O2']:
                if subprocess.run([c,'-w',*std,o,f'{d}/m.{ext}','-o',d+'/n','-lm'],capture_output=True).returncode: return 'no program',src
                other=subprocess.run([d+'/n'],capture_output=True,text=True).stdout.split()
                split|=len(other)!=len(out) or any(x!='dead' and x!=y for x,y in zip(out,other))
    rules=''.join(f'  ENSURES("eq{i}", !(a == {a} && b == {b}) || r == {o}u);\n  ENSURES("ne{i}", !(a == {a} && b == {b}) || r != {o}u);\n' for i,((a,b),o) in enumerate(zip(pts,out)) if o!='dead')
    if not rules: return 'always dead',''
    open(f'{d}/a.proof.{ext}','w').write('// holdsup: -std=gnu23\n'*new+'#include <holdsup.h>\n'+src+'CONTRACT(f, UNROLL('+('12' if LINES else '5')+')) {\n  INT(int32_t, a, '+RANGE[big and not LINES]+');\n  INT(int32_t, b, '+RANGE[big and not LINES]+');\n  CALL(r, f(a, b));\n'+rules+'}\n')
    p=subprocess.run([H,'check','--json','--inputs','2','--timeout','60'],cwd=d,capture_output=True,text=True,env=ENV)
    try: j=json.loads(p.stdout)
    except Exception: return 'crash',p.stdout[-300:]+p.stderr[-300:]
    if j['errors']: return 'error',str(j['errors'])
    v={r['rule']:r for r in j['results']}
    why=' | '.join(sorted({(r.get('reason') or '') for r in v.values()}-{''}))
    nf=v['never fails']['verdict']
    if split and any(r['verdict'] in('PROVEN','BOUNDED') for r in v.values()): return 'WRONG','compilers disagree about this program'
    if 'dead' in out and nf in('PROVEN','BOUNDED'): return 'WRONG','never fails, but it died'
    if any(r.get('tool_bug') for r in v.values()): return 'MISREAD',why
    for k,r in v.items():
        if k.startswith('eq') and r['verdict'] in('BROKEN','VACUOUS') or k[:2]=='ne' and k[2:].isdigit() and r['verdict'] in('PROVEN','BOUNDED','VACUOUS'): return 'WRONG',k+' '+r['verdict']+' '+why
    if all(r['verdict'] in ('PROVEN','BROKEN','BOUNDED') for r in v.values()): return ('agrees, faults' if nf=='BROKEN' else 'agrees'),''
    return ('has a real fault' if nf=='BROKEN' else 'refused'),why
def in_folder(seed):
    with tempfile.TemporaryDirectory(prefix='holdsup-fuzz-') as d: return one(seed,d)
if __name__=='__main__':
    complete()
    a,b=int(sys.argv[1]),int(sys.argv[2]); C=collections.Counter(); bad=0
    home=tempfile.TemporaryDirectory(prefix='holdsup-fuzz-')
    if '--plant' in sys.argv: planted(sys.argv[sys.argv.index('--plant')+1],home.name)
    with cf.ThreadPoolExecutor(1) as ex:
        fs={ex.submit(in_folder,s):s for s in range(a,b)}
        for f in cf.as_completed(fs):
            k,why=f.result(); C[('wide: ' if fs[f]%2 and not LINES else '')+k]+=1
            if '-v' in sys.argv: print(fs[f],k,why[:300],flush=True)
            if k in('WRONG','MISREAD','error','crash','no program'): bad+=1; print(fs[f],k,why[:400],flush=True)
    print(dict(sorted(C.items()))); sys.exit(bad>0)
