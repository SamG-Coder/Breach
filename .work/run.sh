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

# Small pictures, one commit without a past, onto <branch>-out.
python3 -c "import PIL" 2>/dev/null || pip install -q --break-system-packages pillow >/dev/null 2>&1
python3 - <<'P'
import glob, os
from PIL import Image
for f in glob.glob('.work/out/*.png'):
    Image.open(f).convert('RGB').save(f[:-4] + '.webp', quality=92, method=3)
    os.remove(f)
P
cd .work/out && git init -q . && git add -A && git -c user.name=work -c user.email=work@localhost commit -qm out
for i in 1 2 3 4; do git push -q -f "https://x-access-token:$TOKEN@github.com/$GITHUB_REPOSITORY" "HEAD:refs/heads/$GITHUB_REF_NAME-out" && break; sleep 3; done
