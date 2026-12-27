#!/usr/bin/env bash
# Downloads the voice model into models/, keeps only the files the app loads and
# trims it to the Heart voice.
set -euo pipefail
cd "$(dirname "$0")/.."
BASE=https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models
name=kokoro-multi-lang-v1_0
mkdir -p models
if [ -d "models/$name" ]; then
  echo "have $name"
else
  echo "downloading $name"
  curl -fsSL "$BASE/$name.tar.bz2" | tar xj -C models
  # keep only what the app reads, plus the licence
  find "models/$name" -mindepth 1 -maxdepth 1 $(printf -- '-not -name %s ' model.onnx voices.bin tokens.txt LICENSE README.md) -exec rm -rf {} +
fi
node scripts/trim-voices.mjs
du -sh models/*
