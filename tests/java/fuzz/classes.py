"""Writes random families of classes and interfaces, and asks holdsup which method a call runs. The JVM says which one it is. Every answer but
that one, or a refusal, is a mistake.

Usage: python3 classes.py FIRST_SEED LAST_SEED [--keep FOLDER]. HOLDSUP_BIN names another holdsup.
"""
import collections, json, os, pathlib, random, re, subprocess, sys, tempfile

BIN = os.environ.get('HOLDSUP_BIN') or str(pathlib.Path(__file__).resolve().parents[3] / 'target/release/holdsup')
CALLS = 12
# What the programs have to contain, as patterns, so that an edit of this file can't lose one of them unnoticed.
MAKES = [r'default int f', r'interface \w+ extends \w+, ', r'  int g\(\);|\{ int f\(\);', r'private int f\(\) .* default', r'static int f\(\)', r'abstract class', r'private int g', r'static class C\d+ extends C\d+ implements \w+, \w+',
         r'static class C\d+ extends C\d+ \{ \}', r'super\.f\(\)', r'I\d\.super\.g\(\)', r'extends q\.Q', r'cost\(Integer', r'<Integer>', r'I\d o = new C', r'C\d o = new C', r'Q\d o = new C', r'R<Integer> o = new C']


class Family:
    def __init__(self, r):
        self.r, self.n, self.supers, self.has, self.abstract, self.out, self.other = r, 0, {}, {}, set(), [], []
        self.interfaces, self.classes = [], []
        for i in range(r.randint(1, 4)): self.interface(f'I{i}')
        self.generic = r.random() < .5
        if self.generic:
            self.add('R', [], [f'default int cost(T t) {self.number()}' if r.random() < .7 else 'int cost(T t);'], 'interface R<T>', self.interfaces)
            self.add('S', ['R'], [f'default int cost(Integer t) {self.number()}'] if r.random() < .8 else [], 'interface S extends R<Integer>', self.interfaces)
        for i in range(r.randint(0, 1)): self.package(f'Q{i}')
        for i in range(r.randint(3, 6)): self.klass(f'C{i}')

    def number(self):
        self.n += 1
        return f'{{ return {self.n}; }}'

    def add(self, name, supers, body, head, to):
        self.supers[name] = supers
        self.has[name] = {m for m in ('f', 'g', 'cost') if any(re.search(rf'\bint {m}\(', b.split('{')[0]) and not re.search('private|static', b.split('{')[0]) for b in body)}
        to.append(name)
        self.out.append(f'{head} {{ {" ".join(body)} }}')

    def interface(self, name):
        r, body = self.r, []
        up = [i for i in self.interfaces if r.random() < .5]
        r.shuffle(up)
        for m in 'fg':
            c = r.random()
            if c < .5: body.append(f'default int {m}() {self.number()}')
            elif c < .65: body.append(f'int {m}();')
            elif c < .72: body.append(f'private int {m}() {self.number()} default int {m}{name}() {{ return {m}(); }}')
            elif c < .76: body.append(f'static int {m}() {self.number()}')
        self.add(name, up, body, f'interface {name}' + (f' extends {", ".join(up)}' if up else ''), self.interfaces)

    # In another package, with methods that only this package sees.
    def package(self, name):
        seen = {m: self.r.random() < .5 for m in 'fg'}
        body = ' '.join(f'{"public " if seen[m] else ""}int {m}() {self.number()} public int {m}{name}() {{ return {m}(); }}' for m in 'fg')
        self.other.append((name, f'package q; public class {name} {{ {body} }}'))
        self.supers[name], self.has[name] = [], {m for m in 'fg' if seen[m]}
        self.classes.append(name)

    def klass(self, name):
        r, body = self.r, []
        up = r.choice(self.classes) if self.classes and r.random() < .75 else None
        also = [i for i in self.interfaces if r.random() < .35]
        r.shuffle(also)
        if 'R' in also and 'S' in also: also.remove('R')
        for m in 'fg':
            c = r.random()
            if c < .25: body.append(f'public int {m}() {self.number()}')
            elif c < .33: body.append(f'private int {m}() {self.number()} public int {m}{name}() {{ return {m}(); }}')
            elif c < .36: body.append(f'private static int {m}() {self.number()}')
            elif c < .42 and up: body.append(f'public int {m}() {{ int q = super.{m}(); return q * 50 + 7; }}')
            elif c < .48 and also: body.append(f'public int {m}() {{ int q = {also[0]}.super.{m}(); return q * 50 + 9; }}')
            elif c < .53: body.append(f'public int {m}{name}() {{ return {m}(); }}')
        if set(self.above(name, [up] if up else [], also)) & {'R', 'S'} and r.random() < .4: body.append(f'public int cost(Integer t) {self.number()}')
        no = r.random() < .15
        if no: self.abstract.add(name)
        head = f'static {"abstract " if no else ""}class {name}' + (f' extends {"q." if up and up[0] == "Q" else ""}{up}' if up else '')
        head += f' implements {", ".join(i + "<Integer>" if i == "R" else i for i in also)}' if also else ''
        self.add(name, ([up] if up else []) + also, body, head, self.classes)
        self.out[-1] = self.out[-1].replace('{  }', '{ }')

    def above(self, name, *more):
        out, todo = [], [s for m in more for s in m] or [name]
        while todo:
            k = todo.pop(0)
            if k not in out:
                out.append(k)
                todo += self.supers.get(k, [])
        return out

    def calls(self):
        out, real = [], [c for c in self.classes if c not in self.abstract and c[0] == 'C']
        for c in real:
            for t in self.above(c):
                below = [k for k in real if t in self.above(k)]
                for m in ('f', 'g', 'cost'):
                    if any(m in self.has[k] for k in self.above(t)): out.append((t, m, (c, *self.r.sample(below, min(3, len(below))))))
        self.r.shuffle(out)
        return out[:CALLS]

    def source(self, name, calls):
        def type_(t): return {'R': 'R<Integer>'}.get(t, 'q.' + t if t[0] == 'Q' else t)
        def call(i, t, m, objects):
            made = ' '.join(f'{type_(t)} o{k} = new {c}();' for k, c in enumerate(objects)).replace('o0 =', 'o =')
            each = ' '.join(f'a = a * 9 + o{k or ""}.{m}({"4" if m == "cost" else ""});' for k in range(len(objects)))
            return f'  static int t{i}(int x) {{ if (x * 3 != 22962963) return 0; {made} int a = 0; {each} return a; }}'
        body = [call(i, *c) for i, c in enumerate(calls)]
        text = '\n'.join(f'  {l}' for l in self.out) + '\n' + '\n'.join(body)
        return f'class {name} {{\n{text}\n}}\n'.replace('cost(4)', 'cost(null)')


def java(*args, **k): return subprocess.run(args, capture_output=True, text=True, **k)


def write(d, r):
    """A family that compiles, and what each call gives."""
    while True:
        f = Family(r)
        calls = f.calls()
        if not calls: continue
        text = f.source('P', calls)
        # It may not compile, with two default methods that don't fit or a method that nobody wrote. Then there is another one.
        for p in d.rglob('*.java'): p.unlink()
        (d / 'q').mkdir(exist_ok=True)
        for name, source in f.other: (d / f'q/{name}.java').write_text(source)
        (d / 'P.java').write_text(text)
        # Some compile, but Java throws an error, for example if a class inherits a method that it can't see.
        run = ''.join(f'try {{ System.out.println(P.t{i}(7654321)); }} catch (LinkageError e) {{ System.out.println(-1); }} ' for i in range(len(calls)))
        (d / 'run').mkdir(exist_ok=True)
        (d / 'run/Run.java').write_text(f'class Run {{ public static void main(String[] a) {{ {run} }} }}')
        if java('javac', '-J-Xmx256m', '-J-XX:TieredStopAtLevel=1', '--release', '17', '-nowarn', '-d', str(d / 'run'), str(d / 'run/Run.java'), str(d / 'P.java'), *map(str, (d / 'q').glob('*.java'))).returncode: continue
        out = java('java', '-Xmx256m', '-XX:TieredStopAtLevel=1', '-cp', str(d / 'run'), 'Run', check=True).stdout.split()
        return calls, out, text + ''.join(s for _, s in f.other)


def one(seed, d):
    calls, out, text = write(d, random.Random(seed))
    proof = 'import static holdsup.Holdsup.*;\nimport holdsup.*;\nclass XProof {\n'
    for i, v in enumerate(out):
        proof += f'  @Contract static void t{i}(@Range(min = 0, max = 33333333) int x) {{ int r = returned(P.t{i}(x)); ensures("eq", x != 7654321 || r == {v}); ensures("ne", x != 7654321 || r != {v}); }}\n'
    (d / 'XProof.java').write_text(proof + '}\n')
    p = java(BIN, 'check', '--json', '--no-cache', '--inputs', '5', cwd=d)
    try: j = json.loads(p.stdout)
    except ValueError: return text, [('crash', p.stdout[-300:] + p.stderr[-300:])]
    if j['errors']: return text, [('error', str(j['errors']))]
    results = []
    for i, call in enumerate(calls):
        v = {x['rule']: x for x in j['results'] if x['function'] == f't{i}'}
        why = ' | '.join(sorted({x.get('reason') or '' for x in v.values()} - {''}))
        said = (v['never fails']['verdict'], v['eq']['verdict'], v['ne']['verdict'])
        if out[i] == '-1':
            results.append(('WRONG', f't{i} {call} {said}, but it fails') if 'PROVEN' in said else ('agrees' if said[0] == 'BROKEN' else 'refused', why))
        elif 'BROKEN' in said[:2] or said[2] == 'PROVEN': results.append(('WRONG', f't{i} {call} {said} {why}'))
        elif any(x.get('tool_bug') for x in v.values()): results.append(('MISREAD', f't{i} {call} {why}'))
        elif said == ('PROVEN', 'PROVEN', 'BROKEN'): results.append(('agrees', ''))
        else: results.append(('refused', why))
    return text, results


if __name__ == '__main__':
    keep = pathlib.Path(sys.argv[sys.argv.index('--keep') + 1]) if '--keep' in sys.argv else None
    made = []
    for s in range(400):
        f = Family(random.Random(s))
        made.append(f.source('P', f.calls()) + ''.join(t for _, t in f.other))
    lost = [k for k in MAKES if not re.search(k, '\n'.join(made))]
    if lost: sys.exit(f'the programs have no {lost} any more, so this would test less than it says')
    count, reasons = collections.Counter(), collections.Counter()
    for seed in range(int(sys.argv[1]), int(sys.argv[2])):
        with tempfile.TemporaryDirectory(prefix='holdsup-fuzz-') as d:
            if keep:
                d = str(keep / str(seed))
                os.makedirs(d)
            for kind, why in one(seed, pathlib.Path(d))[1]:
                count[kind] += 1
                if kind == 'refused': reasons[re.sub(r'`[^`]*`', '`..`', why)[:150]] += 1
                elif kind != 'agrees': print(seed, kind, why[:500], flush=True)
        print(seed, dict(count), flush=True)
    for why, n in reasons.most_common(12): print(f'{n:5} refused: {why}')
    if count['agrees'] * 5 < sum(count.values()) >= 50: sys.exit('most programs are refused, so this tests less than it says')
    sys.exit(any(count[k] for k in ('WRONG', 'MISREAD', 'error', 'crash')))
