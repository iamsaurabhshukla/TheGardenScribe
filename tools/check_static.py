"""Checks that need no Windows. Run from the repository root; --write rebuilds the manifest."""
import hashlib, json, pathlib, re, subprocess, sys, tomllib

def inventory():
    files = sorted(pathlib.Path('models').glob('*.gz')) + sorted(pathlib.Path('app/art').iterdir())
    return {p.as_posix(): {'bytes': p.stat().st_size, 'sha256': hashlib.sha256(p.read_bytes()).hexdigest()} for p in files}

def read(path):
    return pathlib.Path(path).read_text('utf-8')

manifest = pathlib.Path('docs/ASSET_MANIFEST.json')
if '--write' in sys.argv:
    manifest.write_text(json.dumps(inventory(), indent=1))
source = ''.join(p.read_text('utf-8') for p in pathlib.Path('app/src').glob('*.rs'))
results = {'GS-0044 asset inventory matches files': json.loads(manifest.read_text()) == inventory()}
for number, name in [(210, 'en-es-it-pt.tzf.gz'), (211, 'hi-mr-ur.tzf.gz'), (212, 'silero_vad.onnx.gz')]:
    digest = json.loads(manifest.read_text())['models/' + name]['sha256']
    results[f'GS-0{number} {name} hash matches engine.rs'] = digest in source
deps = tomllib.loads(read('app/Cargo.toml'))['dependencies']
results['GS-0004 every dependency documented and used'] = all(
    f'- {d}:' in read('docs/DEPENDENCIES.md') and re.search(rf'\b{d.replace("-", "_")}::', source) for d in deps)
probes = ['app/target/x', 'a.pfx', 'a.log', 'tests/fixtures/a.wav']
results['GS-0038 gitignore excludes private files'] = all(
    subprocess.run(['git', 'check-ignore', '-q', '--no-index', p]).returncode == 0 for p in probes)
policies = read('docs/POLICIES.md')
results['GS-0047 release target documented'] = 'x86_64-pc-windows-msvc' in policies
results['GS-0187 vocabulary behaviour documented'] = 'vocabulary.txt' in policies and 'vocabulary.txt' in source
written = set(re.findall(r'(?:save|read)\("([a-z]+\.(?:txt|tmp))"|setting\("([a-z]+\.(?:txt|tmp))"', source))
results['GS-0199 created files documented'] = all(''.join(n) in policies for n in written) and bool(written)
results['GS-0594 elevation limit documented'] = 'higher integrity level' in policies
for name, ok in results.items():
    print('PASS' if ok else 'FAIL', name)
sys.exit(0 if all(results.values()) else 1)
