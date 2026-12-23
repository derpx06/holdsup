"""Small programs made to fool the prover. Each behaves differently for x = 7654321 only, so testing doesn't find it.

usage: python3 tests/java/attack/run.py [FOLDER ...]
The JVM says what each program really does there. A claim that is false may never be PROVEN."""
import json, os, pathlib, re, subprocess, sys, tempfile

here = pathlib.Path(__file__).resolve().parent
holdsup = os.environ.get('HOLDSUP_BIN', str(here.parents[2] / 'target/release/holdsup'))
bad = 0
for folder in sys.argv[1:] or ['1', '2', '3', '4', '5', '6']:
    d = here / folder
    claims = dict(re.findall(r'static void (t\d+)\(.*?r == (-?\d+)L', (d / 'AProof.java').read_text()))
    with tempfile.TemporaryDirectory() as out:
        calls = ''.join(f'try {{ System.out.println("{t} " + T.{t.upper()}.f(7654321)); }} catch (Throwable e) {{ System.out.println("{t} " + e.getClass().getName()); }}\n' for t in claims)
        (pathlib.Path(out) / 'Run.java').write_text('class Run { public static void main(String[] a) {\n' + calls + '} }')
        subprocess.run(['javac', '-J-Xmx512m', '-nowarn', '-d', out, f'{out}/Run.java', str(d / 'T.java')], check=True, capture_output=True)
        # With `assert` switched on, as every proof assumes.
        run = subprocess.run(['java', '-ea', '-Xss1m', '-Xmx512m', '-cp', out, 'Run'], check=True, capture_output=True, text=True).stdout
    real = dict(l.split() for l in run.splitlines())
    # Names that this language can't write must not get lost either.
    said = json.loads(subprocess.run([holdsup, 'check', '--json', 'AProof.java'], cwd=d, env={**os.environ, 'LC_ALL': 'C'}, capture_output=True, text=True).stdout)
    bad += len(said['errors'])
    count = {}
    for r in said['results']:
        t, verdict = r['function'], r['verdict']
        holds = real[t] == claims[t] if r['rule'] == 'v' else re.fullmatch(r'-?\d+', real[t]) is not None
        wrong = verdict == 'PROVEN' and not holds or verdict == 'BROKEN' and holds or r.get('tool_bug')
        bad += bool(wrong)
        if wrong: print(folder, t, r['rule'], verdict, 'but the JVM gives', real[t], 'and the claim is', claims[t])
        count[verdict] = count.get(verdict, 0) + 1
    seen = {r['function'] for r in said['results']}
    bad += len(set(claims) - seen)
    print(folder, len(seen), 'of', len(claims), 'contracts', count)
sys.exit(bad > 0)
