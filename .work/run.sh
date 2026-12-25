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
