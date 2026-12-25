#!/bin/bash
# Deletes the finished runs of the workflow "Work" (all but the youngest 25).
cd /home/claude/breach
n=0
for id in $(gh run list --workflow Work --limit 400 --json databaseId,status --jq '.[] | select(.status=="completed") | .databaseId' | tail -n +26); do
  gh run delete $id >/dev/null 2>&1 && n=$((n+1))
done
echo "$n runs deleted, $(gh run list --workflow Work --limit 400 --json databaseId --jq 'length') left"
