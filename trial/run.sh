#!/bin/bash
# Builds the experiment (quick settings, three jobs) and runs it on the card in its turn: run.sh cost | run.sh fall --flow 150 --eye 7,1.4,1.5 --out x.png | run.sh VIEWS [litres a second] | run.sh CLIFF. Kinds: fall, steep, beach, cliff
cd "$(dirname "$0")"; mkdir -p ../target/pics; export CARGO_TARGET_DIR=$PWD/../target CARGO_PROFILE_RELEASE_LTO=off CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16 CARGO_PROFILE_RELEASE_OPT_LEVEL=2
nice -n 10 cargo build --release --offline -j 3 2>&1 | grep -A6 '^error' && exit 1
if [ "$1" = VIEWS ]; then shift; bash ../../gpu.sh 90 bash views.sh "$@"; elif [ "$1" = CLIFF ]; then bash ../../gpu.sh 90 bash cliff.sh; else bash ../../gpu.sh 90 ../target/release/trial.exe "$@"; fi
