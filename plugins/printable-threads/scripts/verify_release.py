#!/usr/bin/env python3
"""Verify historical ZIP identity, manifest uniqueness and original runtime hashes."""
import hashlib,json,pathlib,zipfile
p=pathlib.Path(__file__).resolve().parents[1]
zpath=p.parents[1]/'releases/0.3.0/solidcraft-printable-threads-0.3.0.zip'
assert hashlib.sha256(zpath.read_bytes()).hexdigest()=='b6d33cf183baebf5ce216638f56e1055f71c5fa5d8a9bfd03603cc7904e05fe6'
with zipfile.ZipFile(zpath) as z:
 assert z.testzip() is None
 names=[n for n in z.namelist() if pathlib.PurePosixPath(n).name=='plugin.json'];assert len(names)==1
 prefix=str(pathlib.PurePosixPath(names[0]).parent)+'/'
 info=json.loads(z.read(prefix+'BUILD-INFO.json'))
 for name,digest in info['hashes'].items():assert hashlib.sha256(z.read(prefix+name)).hexdigest()==digest
manifest=json.loads((p/'plugin.json').read_text());assert manifest['id']=='solidcraft-printable-threads'
assert [e['name'] for e in manifest['runtime']['entries']]==['thread']
assert manifest['capabilities']==['commands@0.2','dialog@0.1','user-storage@0.1']
assert manifest['min_host_version']=='0.67.0'
print('Original0.3.0 ZIP and runtime hashes verified; manifest contract valid.')
