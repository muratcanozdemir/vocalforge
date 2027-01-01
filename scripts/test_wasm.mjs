// The page must sing exactly what the examples write: `node scripts/test_wasm.mjs DIR`, where DIR
// holds what `examples/sing.rs` and
// `examples/techniques.rs` wrote.
import assert from "node:assert/strict";
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";

const bytes = readFileSync(new URL("../book/demo/vocalforge.wasm", import.meta.url));
const { instance } = await WebAssembly.instantiate(bytes);
const w = instance.exports;

for (const [who, name] of ["soprano", "alto", "tenor", "baritone", "bass"].entries()) {
  const file = readFileSync(join(process.argv[2], `${name}.wav`));
  const native = new Int16Array(file.buffer, file.byteOffset + 44, (file.length - 44) / 2);
  // Effort and corner as the singers have them, and everything that lives switched on.
  const count = w.held(who, 0.5, 2000, 31);
  const page = new Float32Array(w.memory.buffer, w.out(), count);
  assert.equal(count, native.length, name);
  const worst = native.reduce((m, x, i) => Math.max(m, Math.abs(x - Math.trunc(page[i] * 32767))), 0);
  assert(worst <= 1, `${name}: the page differs from the example by ${worst} steps of 32767`);
  console.log(`${name}: matches (worst ${worst})`);
}

// And every take that `examples/techniques.rs` wrote into the same folder.
const takes = ["tone", "onset", "join", "modify", "ring", "register", "blend", "tuning", "section", "breathing", "overtone", "stops", "hisses", "ending", "hum", "nasal", "room", "lock", "drift", "straw", "whistle"];
const singers = ["soprano", "alto", "tenor", "baritone", "bass"];
const files = readdirSync(process.argv[2]).filter((f) => takes.includes(f.split("-")[0]) && /^[a-z]+-\d-[a-z]+\.wav$/.test(f));
assert(files.length > 50, `only ${files.length} takes: run examples/techniques.rs into the folder`);
for (const name of files) {
  const [take, version, who] = name.slice(0, -4).split("-");
  const file = readFileSync(join(process.argv[2], name));
  const native = new Int16Array(file.buffer, file.byteOffset + 44, (file.length - 44) / 2);
  const count = w.technique(takes.indexOf(take), Number(version), Math.max(0, singers.indexOf(who)));
  const page = new Float32Array(w.memory.buffer, w.out(), count);
  assert.equal(count, native.length, name);
  const worst = native.reduce((m, x, i) => Math.max(m, Math.abs(x - Math.trunc(page[i] * 32767))), 0);
  assert(worst <= 1, `${name}: the page differs from the example by ${worst} steps of 32767`);
}
console.log(`${files.length} takes match`);
