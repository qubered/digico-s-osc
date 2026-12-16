"""Produce the minimal, redacted source archive for an offline protocol rebuild."""
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'research' / 'sources'
PINS = {
    'repo': ('WillieDaWonka/companion-module-digico-s', '88e73fb0ecac5ae2c180e32b24c7fc5f09fbd74d'),
    'hijack': ('pob31/S21_HiJack', 'ef48bc84e7713198ea3b4e520ca9a8bee3ee7d9e'),
}
FILES = {
    'repo': ['LICENSE', 'companion/HELP.md'] + ['src/' + n + '.js' for n in
        ('constants', 'osc-codec', 'state', 'values', 'config', 'connection', 'main', 'actions', 'fields', 'poller')],
    'hijack': ['LICENSE-MIT', 'Documentation/iPad_handshake.txt',
        'Documentation/DiGiCo S OSC Commandset_OSCpaths.csv',
        'Documentation/DiGiCo S OSC Commandset_channelNumbers.csv',
        'Documentation/OSC_FIELD_NOTES.md', 'Documentation/iPad_commands.png',
        'Documentation/GP_OSC_help.jpeg'] + ['src/' + n + '.rs' for n in
        ('model/parameter', 'model/channel', 'model/family', 'model/config', 'osc/encode',
         'osc/mod', 'ui/net_interfaces', 'osc/parse', 'osc/ipad_parse', 'osc/ipad_encode', 'osc/ipad_client',
         'osc/ipad_values', 'console/ipad_handshake', 'console/ipad_connection',
         'console/console_tx', 'console/inbound')],
}

def sha(data):
    return hashlib.sha256(data).hexdigest()

def archive(source):
    records = []
    for name, files in FILES.items():
        project, pin = PINS[name]
        for path in files:
            original = subprocess.check_output(['git', '-C', str(source / name), 'show', pin + ':' + path])
            data = original
            change = 'verbatim'
            if path.endswith('.rs') and b'\n#[cfg(test)]' in data:
                data = data.split(b'\n#[cfg(test)]', 1)[0].rstrip() + b'\n'
                change = 'excerpt before first top-level test section'
            if path.endswith('iPad_handshake.txt'):
                data = re.sub(rb'S21-[0-9]{5,}', b'[serial omitted]', data)
                change = 'serial redacted, original line numbers'
            if path.endswith('OSC_FIELD_NOTES.md'):
                parts = re.split(rb'(?m)(?=^### [0-9]+\. )', data)
                data = b'# S21 field notes extracted from S21_HiJack\n\n' + b''.join(
                    part.split(b'## How to add a finding')[0] for part in parts
                    if re.match(rb'^### (9|10|12|13|14|15|16|17)\. ', part))
                change = 'S21 findings 9, 10 and 12 through 17'
            if re.search(rb'S21-[0-9]{5,}|/Users/|github_pat_|ghp_[a-zA-Z0-9]{20,}', data):
                raise ValueError('Review before publishing ' + path)
            target = BASE / name / path
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            records.append(dict(file=name+'/'+path, original='https://github.com/'+project+'/blob/'+pin+'/'+path.replace(' ', '%20'),
                                upstream_sha256=sha(original), archived_sha256=sha(data), treatment=change))
    (BASE / 'manifest.json').write_text(json.dumps(records, indent=2)+'\n')

def verify():
    records = json.loads((BASE/'manifest.json').read_text())
    expected = {name+'/'+path for name, files in FILES.items() for path in files}
    if expected != {r['file'] for r in records} or len(records) != len(expected):
        raise ValueError('Unexpected archive contents')
    for record in records:
        if sha((BASE/record['file']).read_bytes()) != record['archived_sha256']:
            raise ValueError('Changed archive input: '+record['file'])
    print(len(records), 'archived source checksums verified')

if __name__ == '__main__':
    if len(sys.argv) == 2:
        archive(Path(sys.argv[1]))
    verify()
