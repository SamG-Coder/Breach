#!/bin/bash
# Runs what stands in .work/cmd, line by line, and keeps what comes of it in .work/out.
cd "$(dirname "$0")/.."
mkdir -p .work/out .work/io
export MESA_SHADER_CACHE_DIR=$PWD/target/mesa CARGO_TARGET_DIR=$PWD/target
shot() { cargo build --quiet --profile quick -p breach-shot || return 1; target/quick/breach-shot "$@"; }
cg() {
  case "$1" in
    check)  shift; cargo check --quiet --profile quick -p breach-core -p breach-render -p breach-shot "$@" ;;
    test)   shift; cargo test --quiet --profile quick -p breach-core -p breach-render -p breach-serve "$@" ;;
    clippy) shift; cargo clippy --quiet --profile quick --workspace --all-targets "$@" -- -D warnings ;;
    *)      cargo "$@" ;;
  esac
}
n=0
while IFS= read -r line; do
  [ -z "$line" ] && continue
  s=$(date +%s)
  eval "$line" > .work/out/log.$n 2>&1
  echo "$? $(( $(date +%s) - s ))" > .work/out/code.$n
  n=$((n+1))
done < .work/cmd

# Small pictures, one commit for each errand, onto the branch of answers.
export PYTHONPATH=$HOME/debs/py
python3 -c "import PIL" 2>/dev/null || pip install -q --target "$HOME/debs/py" pillow >/dev/null 2>&1
python3 - <<'P'
import glob, os
from PIL import Image
for f in glob.glob('.work/out/*.png'):
    Image.open(f).convert('RGB').save(f[:-4] + '.webp', quality=92, method=3)
    os.remove(f)
P
cd .work/out && git init -q . && git config user.name work && git config user.email work@localhost
git add -A && tree=$(git write-tree)
there="https://x-access-token:$TOKEN@github.com/$GITHUB_REPOSITORY"
for i in $(seq 1 25); do
  if git fetch -q --depth 1 "$there" "refs/heads/$GITHUB_REF_NAME-out" 2>/dev/null; then p="-p $(git rev-parse FETCH_HEAD)"; else p=""; fi
  c=$(git commit-tree "$tree" $p -m "$GITHUB_SHA")
  git push -q "$there" "$c:refs/heads/$GITHUB_REF_NAME-out" 2>/dev/null && break
  sleep "$(awk -v r=$RANDOM 'BEGIN{print 0.3 + r / 32768 * 1.5}')"
done
