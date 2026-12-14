"""Collect licence files of the locked build dependencies into the package."""
import json
import pathlib
import subprocess

metadata = json.loads(subprocess.check_output([
    'cargo', 'metadata', '--locked', '--format-version', '1',
    '--filter-platform', 'wasm32-unknown-unknown'
]))
sections = ['Third-party Cargo dependency licences, including build dependencies.\n']
for package in sorted(metadata['packages'], key=lambda p: (p['name'], p['version'])):
    if package['name'] == 'solidcraft-printable-threads':
        continue
    sections.append('\n' + '=' * 72 + '\n' + package['name'] + ' ' + package['version'] + '\n')
    sections.append('Declared licence: ' + str(package.get('license')) + '\n')
    sections.append('Repository: ' + str(package.get('repository')) + '\n')
    root = pathlib.Path(package['manifest_path']).parent
    files = [p for p in root.iterdir() if p.is_file() and p.name.upper().startswith(('LICENSE', 'LICENCE', 'COPYING', 'NOTICE', 'COPYRIGHT'))]
    for p in sorted(files):
        sections.append('\n--- ' + p.name + ' ---\n' + p.read_text(errors='replace') + '\n')
pathlib.Path('THIRD-PARTY-LICENSES.txt').write_text(''.join(sections).rstrip()+'\n')
