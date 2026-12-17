#!/usr/bin/env python3
"""Package a built component; preserve the immutable original release separately."""
import argparse,hashlib,json,pathlib,shutil,zipfile
ROOT=pathlib.Path(__file__).resolve().parents[1]
a=argparse.ArgumentParser();a.add_argument('--wasm',type=pathlib.Path,required=True);args=a.parse_args()
wasm_bytes=args.wasm.read_bytes()  # Read before cleaning output, including an input inside that folder.
manifest=json.loads((ROOT/'plugin.json').read_text());version=manifest['version'];out=ROOT/'dist'/manifest['id']
if out.exists():shutil.rmtree(out)
out.mkdir(parents=True)
(out/'plugin.wasm').write_bytes(wasm_bytes)
for f in ['plugin.json','README.md','ANLEITUNG-DE.md','PRUEFBERICHT-DE.md','CHANGELOG.md','LICENSE','LICENSE-SOLIDCRAFT-MIT','LICENSE-SOLIDCRAFT-APACHE','THIRD-PARTY-NOTICES.md','THIRD-PARTY-LICENSES.txt']:
 shutil.copyfile(ROOT/f,out/f)
for d in ['examples','evidence']:shutil.copytree(ROOT/d,out/d)
source=out/'source';source.mkdir()
for f in ['Cargo.toml','Cargo.lock','build.sh','README.md','ANLEITUNG-DE.md','PRUEFBERICHT-DE.md','CHANGELOG.md','LICENSE','LICENSE-SOLIDCRAFT-MIT','LICENSE-SOLIDCRAFT-APACHE','THIRD-PARTY-NOTICES.md']:
 shutil.copyfile(ROOT/f,source/f)
for d in ['src','tests','cli-tests','wit','scripts']:
 shutil.copytree(ROOT/d,source/d,ignore=shutil.ignore_patterns('__pycache__','*.pyc'))
shutil.copyfile(ROOT/'plugin.json',source/'plugin-manifest.json')
# A source build also needs examples and evidence for this packager.
for d in ['examples','evidence']:shutil.copytree(ROOT/d,source/d)
# The distributed source uses this alternate name to avoid a second installable manifest.
build=(source/'build.sh').read_text();(source/'build.sh').write_text(build.replace('cargo build', '[ -f plugin.json ] || cp plugin-manifest.json plugin.json\ncargo build',1))
zpath=ROOT/'dist'/f"{manifest['id']}-{version}.zip"
with zipfile.ZipFile(zpath,'w',zipfile.ZIP_DEFLATED) as z:
 for f in sorted(out.rglob('*')):
  if f.is_file():
   info=zipfile.ZipInfo(f.relative_to(out.parent).as_posix(),(2026,1,1,0,0,0));info.compress_type=zipfile.ZIP_DEFLATED;info.external_attr=0o100644<<16
   z.writestr(info,f.read_bytes())
with zipfile.ZipFile(zpath) as z:
 assert z.testzip() is None
 assert sum(pathlib.PurePosixPath(n).name=='plugin.json' for n in z.namelist())==1
(zpath.parent/(zpath.name+'.sha256')).write_text(hashlib.sha256(zpath.read_bytes()).hexdigest()+'  '+zpath.name+'\n')
print(zpath)
