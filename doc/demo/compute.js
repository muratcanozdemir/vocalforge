// Computes the sounds away from the page, so that it stays responsive. It has a copy of the module
// of its own, and does the steps of one message one after another: the module's `spectrum` and
// `spectrogram` read what it computed last, as do the measures below.

const RATE = 48000;

/** The pitch of a sound every hundredth of a second, in cents from `hz`. */
function pitches(sound, hz, slowest = 0.9, fastest = 1.1) {
  const [low, high] = [Math.floor(RATE / (hz * fastest)), Math.ceil(RATE / (hz * slowest))];
  const size = 1024;
  const out = [];
  for (let at = 0; at + size + high < sound.length; at += 480) {
    const d = [];
    for (let lag = low; lag <= high; lag++) {
      let sum = 0;
      for (let i = 0; i < size; i++) sum += (sound[at + i] - sound[at + i + lag]) ** 2;
      d.push(sum);
    }
    const k = d.indexOf(Math.min(...d));
    const bend = d[k - 1] - 2 * d[k] + d[k + 1];
    const shift = bend ? (0.5 * (d[k - 1] - d[k + 1])) / bend : 0;
    out.push(1200 * Math.log2(RATE / (low + k + shift) / hz));
  }
  return out;
}

/**
 * How far the pitch near \`hz\` is from it, in cents, ten times a second. Nothing is given where
 * little sounds there.
 */
function heights(sound, hz) {
  const size = 8192;
  const out = [];
  for (let from = 0; from + size <= sound.length; from += 4800) {
    const power = (cents) => {
      const step = (2 * Math.PI * hz * 2 ** (cents / 1200)) / RATE;
      let [re, im] = [0, 0];
      for (let i = 0; i < size; i++) {
        const x = sound[from + i] * (0.5 - 0.5 * Math.cos((2 * Math.PI * i) / size));
        re += x * Math.cos(step * i);
        im += x * Math.sin(step * i);
      }
      return Math.hypot(re, im);
    };
    let [best, most] = [0, 0];
    for (let cents = -80; cents <= 30; cents += 3) {
      const p = power(cents);
      if (p > most) [best, most] = [cents, p];
    }
    // At the edge of the range it is another note, further off.
    out.push({ cents: best > -80 && best < 28 ? best : NaN, strength: most });
  }
  const strongest = Math.max(...out.map((o) => o.strength));
  return out.map((o) => (o.strength > 0.25 * strongest ? o.cents : NaN));
}

const MEASURES = { pitches, heights };

let wasm;
onmessage = ({ data }) => {
  if (data.module) {
    wasm = WebAssembly.instantiate(data.module).then((m) => m.instance.exports);
    return;
  }
  const { id, steps } = data;
  wasm
    .then((w) => {
      let last;
      const results = steps.map(([name, ...args]) => {
        // A measure is of the step before it. The others are functions of the module.
        if (Object.hasOwn(MEASURES, name)) return MEASURES[name](last, ...args);
        const count = w[name](...args);
        last = new Float32Array(w.memory.buffer, w.out(), count).slice();
        return last;
      });
      postMessage({ id, results });
    })
    .catch((error) => postMessage({ id, error: error.message }));
};
