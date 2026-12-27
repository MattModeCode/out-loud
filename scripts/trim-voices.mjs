// Cuts Kokoro's 54-speaker voices.bin down to Heart (speaker 3, now speaker 0) and
// sets the model's n_speakers to match, which sherpa-onnx checks on load. Safe to re-run.
import { readFileSync, writeFileSync, renameSync } from "node:fs";
import assert from "node:assert";

const dir = "models/kokoro-multi-lang-v1_0";
const STYLE = 510 * 256 * 4; // bytes of style vectors per speaker
const HEART = 3;

const save = (file, data) => { writeFileSync(`${file}.tmp`, data); renameSync(`${file}.tmp`, file); };
// protobuf ModelProto.metadata_props entry {key: "n_speakers", value}
const entry = (value) => Buffer.concat([
  Buffer.from([0x72, 14 + value.length, 0x0a, 10]), Buffer.from("n_speakers"),
  Buffer.from([0x12, value.length]), Buffer.from(value),
]);

const voices = readFileSync(`${dir}/voices.bin`);
if (voices.length !== STYLE) {
  assert.equal(voices.length, 54 * STYLE, "unexpected voices.bin");
  const model = readFileSync(`${dir}/model.onnx`);
  const old = entry("54");
  const at = model.lastIndexOf(old);
  if (at >= 0) save(`${dir}/model.onnx`, Buffer.concat([model.subarray(0, at), entry("1"), model.subarray(at + old.length)]));
  else assert(model.includes(entry("1")), "n_speakers not found in model.onnx");
  save(`${dir}/voices.bin`, voices.subarray(HEART * STYLE, (HEART + 1) * STYLE));
}
