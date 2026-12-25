#!/bin/sh
# Test pictures of people and places, made without a window: `sh tools/pictures.sh`, they lie in shots/.
# Needs a Vulkan driver; one made of software will do (Debian and Ubuntu: mesa-vulkan-drivers).
set -e
cd "$(dirname "$0")/.."
mkdir -p shots
cargo build --profile quick -p breach-shot
shot="${CARGO_TARGET_DIR:-target}/quick/breach-shot"
"$shot" who shots/people-day%.png who=nell,dom,tam,halvard at="0.35,4.2,1.4,1.0" size=1280,640 fast=1 warm=12
"$shot" who shots/people-night%.png who=quiet,regards,wick,vantage at="0.35,4.6,1.4,1.1" size=1280,640 fast=1 warm=12
for p in office flat street archive; do
  "$shot" place "shots/$p%.png" at=$p eye=0,1.7,5 look=0,1.2,0 size=1280,720 fast=1 warm=12
done
