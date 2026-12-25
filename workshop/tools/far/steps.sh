#!/bin/bash
# steps.sh <n>: how long each step of the last n errands took.
cd /home/claude/breach
for id in $(gh run list --workflow Work --limit ${1:-1} --json databaseId --jq '.[].databaseId'); do
gh run view $id --json createdAt,jobs --jq '.createdAt as $c | .jobs[] | (["job", $c, .startedAt] | @tsv), (.steps[] | [.name, .startedAt, .completedAt] | @tsv)' | python3 -c "
import sys,datetime as d
p=lambda s:d.datetime.fromisoformat(s.replace('Z','+00:00'))
o=[]
for l in sys.stdin:
    a=l.rstrip('\n').split('\t')
    try: o.append(f'{a[0][:18]} {(p(a[2])-p(a[1])).seconds}')
    except Exception: pass
print(' | '.join(o))"
done
