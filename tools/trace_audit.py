"""Offline transcript analysis. No socket, client, or packet replay."""
from pathlib import Path
from collections import Counter
import json, sys

root = Path(__file__).resolve().parents[1]
source = root/'research/sources/hijack/Documentation/iPad_handshake.txt'
records = {n: line.split() for n, line in enumerate(source.read_text().splitlines(),1) if line.strip()}
def window(a,b):
    return [p for i,p in records.items() if a<=i<=b]
def stats(a,b):
    rows=window(a,b)
    return dict(lines=[a,b],client=sum(p[0]=='iPad:' for p in rows),desk=sum(p[0]=='S21:' for p in rows))
phases = {label:stats(a,b) for label,a,b in [
    ('initial',1,37),('banks_and_clear',38,52),('fader_reads',53,135),
    ('fader_reports',136,245),('visible_reads',246,335),('visible_reports',336,427),
    ('registrations',428,437),('membership',438,458)]}
queries = Counter(row[1].removesuffix('/?') for row in window(53,135))
reports = Counter(row[1] for row in window(137,244))
assert len(queries)==83 and set(queries)==set(reports)
assert Counter(reports.values())=={1:58,2:25}
banks=[]
for line in range(40,50):
    p=records[line]
    assert p[1]=='/Layout/Layout/Banks'
    tail=p[7:]
    slots=[]
    while tail:
        family=tail.pop(0)
        slots.append(None if family=='0' else [family,int(tail.pop(0))])
    banks.append(dict(line=line,side=p[2],bank=int(p[3]),label=p[4],unknown=p[5:7],slots=slots))
assert len(banks[-1]['slots'])==9
assert sum(x['client']+x['desk'] for x in phases.values())==len(records)==444
out=dict(scope='Decoded text only. Windows describe this file, not protocol barriers or timings.',
         directions=Counter(p[0].rstrip(':') for p in records.values()),phases=phases,banks=banks,
         fader_paths={key:dict(queries=queries[key],reports=reports[key],
         query_lines=[i for i,p in records.items() if 53<=i<=135 and p[1]==key+'/?'],
         report_lines=[i for i,p in records.items() if 137<=i<=244 and p[1]==key]) for key in queries},
         meter_values=[dict(line=i,raw=p[2:]) for i,p in records.items() if p[1]=='/Meters/values'],
         registrations=[dict(line=i,path=p[1],args=p[2:]) for i,p in records.items() if p[1].endswith('/post_meter')])
text=json.dumps(out,indent=2)+'\n'
target=root/'research/trace-analysis.json'
if '--write' in sys.argv:target.write_text(text)
if target.read_text()!=text:raise ValueError('Stale trace analysis')
print(out['directions'], [(x['side'],x['bank'],len(x['slots'])) for x in banks])
print(phases)
