#!/bin/bash
# Puts the voice beside the program on a Mac: the model, what finds speech in sound, and the engine that runs both.
set -euo pipefail
to="${1:?where to}"
source=https://github.com/k2-fsa/sherpa-onnx/releases/download
engine_sum=2862e2cbd00c5a94e1a939b48f56b9d15f3a7361535e63deb92937d1928539b5
engine=$source/v2.0.4/sherpa-onnx-v2.0.4-osx-arm64-shared-no-tts-lib.tar.bz2
# From our own release: the project that made it replaces its file without a new name.
model=https://github.com/isonlycoolie/starfall/releases/download/v0.1.9/starfall-windows.zip
here="$(cd "$(dirname "$0")" && pwd)"
parts="$to-parts"
mkdir -p "$to" "$parts"

get() { curl -fsSL --retry 3 "$1" -o "$2"; }
if ! (cd "$to" && shasum -a 256 -c "$here/voice-mac.sha256" >/dev/null 2>&1); then
  get "$engine" "$parts/engine.tar.bz2"
  echo "$engine_sum  $parts/engine.tar.bz2" | shasum -a 256 -c
  get "$model" "$parts/model.zip"
  tar -xjf "$parts/engine.tar.bz2" -C "$parts"
  unzip -q "$parts/model.zip" "starfall/voice/*" -d "$parts"
  for name in libsherpa-onnx-c-api.dylib libonnxruntime.dylib encoder.int8.onnx decoder.int8.onnx joiner.int8.onnx tokens.txt silero_vad.onnx; do
    cp -L "$(find "$parts" -name "$name" | head -1)" "$to/$name"
  done
  # The engine asks for its neighbour by a name that has the version in it.
  wanted=$(otool -L "$to/libsherpa-onnx-c-api.dylib" | awk '/libonnxruntime/ {print $1}')
  install_name_tool -change "$wanted" @loader_path/libonnxruntime.dylib "$to/libsherpa-onnx-c-api.dylib" 2>/dev/null
  (cd "$to" && shasum -a 256 -c "$here/voice-mac.sha256")
fi
rm -rf "$parts"
printf '%s\n' '# Threads without work sleep instead of spinning.' \
  'SessionConfig.session.intra_op.allow_spinning=0' 'SessionConfig.session.inter_op.allow_spinning=0' > "$to/engine.txt"
cat > "$to/LICENSES.txt" <<'T'
The voice of starfall runs on this computer. It is made of:

Parakeet TDT 0.6B v3, by NVIDIA, licensed under CC BY 4.0
(https://creativecommons.org/licenses/by/4.0/), converted to 8-bit ONNX by the sherpa-onnx project.
sherpa-onnx, by the k2-fsa project, licensed under Apache 2.0.
ONNX Runtime, by Microsoft, licensed under MIT.
Silero VAD, by the Silero Team, licensed under MIT.
T
