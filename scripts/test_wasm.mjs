// The page must sing exactly what the examples write: `node scripts/test_wasm.mjs DIR`, where DIR
// holds what `examples/sing.rs` wrote.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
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
