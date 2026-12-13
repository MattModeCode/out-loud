#!/usr/bin/env bash
# Downloads the two voice models into models/ and keeps only the files the app loads.
set -euo pipefail
cd "$(dirname "$0")/.."
BASE=https://github.com/k2-fsa/sherpa-onnx/releases/download/tts-models
mkdir -p models
fetch() {
  local name=$1; shift
  if [ -d "models/$name" ]; then echo "have $name"; return; fi
  echo "downloading $name"
  curl -fsSL "$BASE/$name.tar.bz2" | tar xj -C models
  # keep only what the app reads, plus the licence
  find "models/$name" -mindepth 1 -maxdepth 1 $(printf -- '-not -name %s ' "$@" LICENSE README.md) -exec rm -rf {} +
}
fetch kokoro-multi-lang-v1_0 model.onnx voices.bin tokens.txt
fetch sherpa-onnx-supertonic-3-tts-int8-2026-05-11 duration_predictor.int8.onnx text_encoder.int8.onnx vector_estimator.int8.onnx vocoder.int8.onnx tts.json unicode_indexer.bin voice.bin
du -sh models/*
