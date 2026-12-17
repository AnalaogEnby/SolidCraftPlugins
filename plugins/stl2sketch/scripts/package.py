#!/usr/bin/env python3
"""Package the built component with its manifest, docs, licences and source."""
import argparse, hashlib, json, pathlib, shutil, zipfile
ROOT = pathlib.Path(__file__).resolve().parents[1]
a = argparse.ArgumentParser(); a.add_argument('--wasm', type=pathlib.Path, required=True); args = a.parse_args()
wasm_bytes = args.wasm.read_bytes()
manifest = json.loads((ROOT / 'plugin.json').read_text()); version = manifest['version']
out = ROOT / 'dist' / manifest['id']
if out.exists(): shutil.rmtree(out)
out.mkdir(parents=True)
(out / 'plugin.wasm').write_bytes(wasm_bytes)
DOCS = ['README.md', 'ANLEITUNG-DE.md', 'CHANGELOG.md', 'LICENSE', 'LICENSE-SOLIDCRAFT-MIT', 'LICENSE-SOLIDCRAFT-APACHE', 'THIRD-PARTY-NOTICES.md']
for f in ['plugin.json', 'THIRD-PARTY-LICENSES.txt'] + DOCS:
    shutil.copyfile(ROOT / f, out / f)
source = out / 'source'; source.mkdir()
for f in ['Cargo.toml', 'Cargo.lock', 'build.sh'] + DOCS:
    shutil.copyfile(ROOT / f, source / f)
for d in ['src', 'tests', 'wit', 'scripts']:
    shutil.copytree(ROOT / d, source / d, ignore=shutil.ignore_patterns('__pycache__', '*.pyc'))
# The bundled source names its manifest differently: one plugin.json per ZIP.
shutil.copyfile(ROOT / 'plugin.json', source / 'plugin-manifest.json')
build = (source / 'build.sh').read_text()
(source / 'build.sh').write_text(build.replace('cargo build', '[ -f plugin.json ] || cp plugin-manifest.json plugin.json\ncargo build', 1))
zpath = ROOT / 'dist' / f"{manifest['id']}-{version}.zip"
with zipfile.ZipFile(zpath, 'w', zipfile.ZIP_DEFLATED) as z:
    for f in sorted(out.rglob('*')):
        if f.is_file():
            info = zipfile.ZipInfo(f.relative_to(out.parent).as_posix(), (2026, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED; info.external_attr = 0o100644 << 16
            z.writestr(info, f.read_bytes())
with zipfile.ZipFile(zpath) as z:
    assert z.testzip() is None
    assert sum(pathlib.PurePosixPath(n).name == 'plugin.json' for n in z.namelist()) == 1
(zpath.parent / (zpath.name + '.sha256')).write_text(hashlib.sha256(zpath.read_bytes()).hexdigest() + '  ' + zpath.name + '\n')
print(zpath)
