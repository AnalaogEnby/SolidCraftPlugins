#!/usr/bin/env python3
"""Unpack the verified original release for host testing without rebuilding."""
import pathlib,subprocess,sys,zipfile
r=pathlib.Path(__file__).resolve().parents[1];p=r/'plugins/printable-threads'
subprocess.run([sys.executable,str(p/'scripts/verify_release.py')],check=True)
with zipfile.ZipFile(r/'releases/0.3.0/solidcraft-printable-threads-0.3.0.zip') as z:z.extractall(p/'dist')
print(p/'dist/solidcraft-printable-threads')
