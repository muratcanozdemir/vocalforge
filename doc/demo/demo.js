// The demos in the book. All the sound, and every curve, is computed by the wasm module, which is
// the same Rust that the examples run.

// Fetched with this script's own version, so that they match it.
const here = (name) => new URL(name + new URL(import.meta.url).search, import.meta.url);

const RATE = 48000;
const SINGERS = ["soprano", "alto", "tenor", "baritone", "bass"];
const COLOURS = ["#e8833a", "#d9548a", "#8d6fd1", "#4a9fd8", "#5aab61"];
const [ORANGE, BLUE, GREEN] = ["#e8833a", "#4a9fd8", "#5aab61"];
const VOWELS = ["a", "e", "i", "o", "u"];
const NAMES = ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"];
const named = (note) => NAMES[note % 12] + (Math.floor(note / 12) - 1);

/* The module, and sound. */

const bytes = fetch(here("vocalforge.wasm")).then((r) => {
  if (!r.ok) throw new Error(`vocalforge.wasm: ${r.status}`);
  return r.arrayBuffer();
});
const wasm = bytes.then((b) => WebAssembly.instantiate(b)).then((m) => m.instance.exports);

/** What a function of the module left in its buffer. */
const floats = (w, count) => new Float32Array(w.memory.buffer, w.out(), count).slice();

let context;
function audio() {
  context ??= new AudioContext({ sampleRate: RATE });
  context.resume();
  return context;
}

/** Stops whatever on the page is sounding. Only one thing plays at a time. */
let stopSound = () => {};

/** Watches a node and leaves the loudest sample it has seen on the demo, for the page's test. */
function meter(root, node) {
  const analyser = new AnalyserNode(node.context, { fftSize: 2048 });
  node.connect(analyser);
  const wave = new Float32Array(analyser.fftSize);
  const look = () => {
    analyser.getFloatTimeDomainData(wave);
    const peak = wave.reduce((m, x) => Math.max(m, Math.abs(x)), 0);
    root.dataset.peak = Math.max(peak, Number(root.dataset.peak) || 0);
    setTimeout(look, 40);
  };
  look();
  return analyser;
}

/**
 * Plays sounds together, each with its own level. `tick` is told the seconds gone by, and null
 * at the end. Returns the gains, so that they can be changed while it plays.
 */
function play(root, sounds, levels, tick = () => {}) {
  stopSound();
  const ctx = audio();
  const out = new GainNode(ctx);
  out.connect(ctx.destination);
  meter(root, out);
  const at = ctx.currentTime + 0.05;
  const gains = sounds.map((samples, i) => {
    const buffer = new AudioBuffer({ length: samples.length, sampleRate: RATE });
    buffer.copyToChannel(samples, 0);
    const source = new AudioBufferSourceNode(ctx, { buffer });
    const gain = new GainNode(ctx, { gain: levels[i] });
    source.connect(gain).connect(out);
    source.start(at);
    return gain;
  });
  const length = Math.max(...sounds.map((s) => s.length)) / RATE;
  let over = false;
  const stop = () => {
    if (over) return;
    over = true;
    out.disconnect();
    tick(null);
  };
  const frame = () => {
    if (over) return;
    const gone = ctx.currentTime - at;
    if (gone > length) return stop();
    tick(Math.max(0, gone));
    requestAnimationFrame(frame);
  };
  frame();
  stopSound = stop;
  return gains;
}

/* Pieces of the page. */

function add(parent, tag, attributes = {}, ...children) {
  const element = document.createElement(tag);
  for (const [name, value] of Object.entries(attributes)) element.setAttribute(name, value);
  element.append(...children);
  parent.append(element);
  return element;
}

function button(parent, text, click, kind = "") {
  const b = add(parent, "button", { type: "button", class: kind }, text);
  b.addEventListener("click", async () => {
    try {
      await click(b);
    } catch (error) {
      b.textContent = `Failed: ${error.message}`;
      console.error(error);
    }
  });
  return b;
}

/** Lets the page show that it is busy before a long computation holds it up. */
async function busy(b, work) {
  const text = b.textContent;
  b.disabled = true;
  b.textContent = "Singing…";
  await new Promise((done) => setTimeout(done, 30));
  const result = work();
  b.disabled = false;
  b.textContent = text;
  return result;
}

function select(parent, label, options, change) {
  const box = add(parent, "label", {}, `${label} `);
  const s = add(box, "select");
  options.forEach((text, i) => add(s, "option", { value: i }, text));
  s.addEventListener("change", () => change(Number(s.value)));
  return s;
}

function slider(parent, label, min, max, step, value, unit, change) {
  const box = add(parent, "label", {}, `${label} `);
  const input = add(box, "input", { type: "range", min, max, step, value });
  const output = add(box, "output", {}, `${value}${unit}`);
  input.addEventListener("input", () => {
    output.value = `${input.value}${unit}`;
    change(Number(input.value));
  });
  return input;
}

/** A canvas with its caption. `draw` is given it cleared, in the page's own text colour. */
function figure(parent, caption, height, width = 640) {
  const f = add(parent, "figure");
  const element = add(f, "canvas", { width, height, "aria-label": caption });
  add(f, "figcaption", {}, caption);
  const c = element.getContext("2d");
  c.begin = () => {
    c.clearRect(0, 0, width, height);
    c.strokeStyle = c.fillStyle = getComputedStyle(element).color;
    c.lineWidth = 2;
    c.globalAlpha = 1;
    c.font = "14px sans-serif";
    c.textAlign = "left";
    c.textBaseline = "alphabetic";
  };
  return c;
}

/** A line through `values`, spread over the width, `y` giving each its height. */
function trace(c, values, y, colour, from = 0, to = c.canvas.width) {
  c.strokeStyle = colour;
  c.beginPath();
  // Where there is no value, the line breaks off.
  let down = false;
  values.forEach((v, i) => {
    if (!Number.isFinite(v)) return (down = false);
    c[down ? "lineTo" : "moveTo"](from + (i / (values.length - 1)) * (to - from), y(v));
    down = true;
  });
  c.stroke();
}

function mark(c, text, x, y, align = "center") {
  const [alpha, was] = [c.globalAlpha, c.textAlign];
  c.textAlign = align;
  c.globalAlpha = 0.75;
  c.fillText(text, x, y);
  [c.globalAlpha, c.textAlign] = [alpha, was];
}

/** Upright lines at round numbers of Hz, along a plot up to `top`. */
function hertz(c, top, step) {
  const { width, height } = c.canvas;
  for (let hz = step; hz < top; hz += step) {
    const x = (hz / top) * width;
    c.globalAlpha = 0.15;
    c.fillRect(x, 0, 1, height - 18);
    c.globalAlpha = 1;
    mark(c, `${hz / 1000} kHz`, x, height - 4);
  }
}

/* The tube. */

/** The tube seen from the side, folds on the left: height goes as the width of a round tube. */
function drawTube(c, areas, colour, { dots = false, ghost } = {}) {
  const { width, height } = c.canvas;
  const middle = height / 2;
  const half = (a) => (Math.sqrt(a) / Math.sqrt(8)) * (middle - 8);
  const x = (i) => ((i + 0.5) / areas.length) * width;
  const outline = (shape) => {
    c.beginPath();
    shape.forEach((a, i) => c[i ? "lineTo" : "moveTo"](x(i), middle - half(a)));
    for (let i = shape.length - 1; i >= 0; i--) c.lineTo(x(i), middle + half(shape[i]));
    c.closePath();
  };
  c.fillStyle = colour;
  c.globalAlpha = 0.3;
  outline(areas);
  c.fill();
  c.globalAlpha = 1;
  c.strokeStyle = colour;
  c.lineWidth = 3;
  c.stroke();
  if (ghost) {
    c.strokeStyle = c.fillStyle = getComputedStyle(c.canvas).color;
    c.lineWidth = 1;
    c.setLineDash([5, 5]);
    c.globalAlpha = 0.6;
    outline(ghost);
    c.stroke();
    c.setLineDash([]);
    c.globalAlpha = 1;
  }
  if (dots) {
    c.fillStyle = colour;
    for (const [i, a] of areas.entries()) {
      for (const side of [-1, 1]) c.fillRect(x(i) - 6, middle + side * half(a) - 6, 12, 12);
    }
  }
}

/** How the tube answers each frequency, with its first resonances named. */
function drawResponse(c, w, areas, length, colour) {
  const db = floats(w, w.response(...areas, length));
  const top = Math.max(...db);
  const { width, height } = c.canvas;
  const y = (v) => Math.min(height - 20, 34 + ((top - v) / 45) * (height - 54));
  c.begin();
  hertz(c, 5000, 1000);
  c.lineWidth = 3;
  trace(c, db, y, colour);
  c.fillStyle = getComputedStyle(c.canvas).color;
  let [found, last, raised] = [0, -100, false];
  for (let i = 2; i < db.length - 1 && found < 3; i++) {
    if (db[i] > db[i - 1] && db[i] >= db[i + 1]) {
      const hz = (i / db.length) * 5000;
      const x = (i / db.length) * width;
      // Two peaks close together: the second name goes a line higher.
      raised = x - last < 66 && !raised;
      last = x;
      mark(c, `${Math.round(hz / 10) * 10} Hz`, Math.max(26, x), y(db[i]) - (raised ? 20 : 6));
      found++;
    }
  }
}

/** A side view of a head with the tube bent to where it lies. A sketch, not anybody's anatomy. */
function drawMouth(c, areas) {
  const [throat, turn, roof] = [180, 55 * Math.PI, 180];
  const length = throat + turn + roof;
  const wall = (s) => {
    if (s < throat) return [230, 390 - s, 1, 0];
    if (s > throat + turn) return [340 + s - throat - turn, 100, 0, 1];
    const angle = Math.PI + (s - throat) / 110;
    return [340 + 110 * Math.cos(angle), 210 + 110 * Math.sin(angle), -Math.cos(angle), -Math.sin(angle)];
  };
  const across = (s) => {
    const at = (s / length) * (areas.length - 1);
    const below = Math.min(areas.length - 2, Math.floor(at));
    return 90 * Math.sqrt((areas[below] + (at - below) * (areas[below + 1] - areas[below])) / 8);
  };
  const point = (s, d) => {
    const [x, y, dx, dy] = wall(s);
    return [x + dx * d, y + dy * d];
  };
  const path = (points) => {
    c.beginPath();
    points.forEach(([x, y], i) => c[i ? "lineTo" : "moveTo"](x, y));
  };
  c.begin();
  const skin = c.strokeStyle;
  const steps = [...Array(101).keys()].map((i) => (i / 100) * length);
  const fixed = steps.map((s) => point(s, 0));
  const tongue = steps.map((s) => point(s, across(s)));
  const lip = tongue.at(-1)[1];
  c.globalAlpha = 0.35;
  c.lineWidth = 3;
  path([[470, 4], [505, 30], [575, 66], [530, 78], [536, 92], fixed.at(-1)]);
  c.stroke();
  path([tongue.at(-1), [538, lip + 14], [522, lip + 30], [530, 275], [505, 298], [390, 320], [360, 416]]);
  c.stroke();
  path([[190, 416], [190, 250], [140, 180], [135, 90], [180, 4]]);
  c.stroke();
  c.fillStyle = "#d9548a";
  c.globalAlpha = 0.35;
  path([...tongue, [505, 280], [360, 305], [300, 390]]);
  c.fill();
  c.fillStyle = BLUE;
  c.globalAlpha = 0.45;
  path([...fixed, ...tongue.toReversed()]);
  c.fill();
  c.globalAlpha = 1;
  c.strokeStyle = BLUE;
  path(fixed);
  c.stroke();
  path(tongue);
  c.stroke();
  c.fillStyle = skin;
  mark(c, "roof of the mouth", 390, 62);
  mark(c, "tongue", 390, 250);
  mark(c, "lips", 585, 112);
  mark(c, "throat", 130, 290);
  mark(c, "vocal folds", 265, 410);
  // Where the folds are.
  c.fillStyle = ORANGE;
  c.fillRect(230, 388, Math.max(8, across(0)), 6);
}

const KEYS = ["a", "w", "s", "e", "d", "f", "t", "g", "y", "h", "u", "j", "k", "o", "l", "p", ";"];
const BLACK = new Set([1, 3, 6, 8, 10]);

/** Two octaves of keys, also played from the computer's keyboard. */
function keyboard(root, first, down, up) {
  const board = add(root, "div", { class: "keys" });
  const keys = new Map();
  const press = (note) => {
    down(note);
    keys.get(note)?.classList.add("down");
  };
  const release = (note) => {
    up(note);
    keys.get(note)?.classList.remove("down");
  };
  let holding = false;
  const releaseAll = () => {
    for (const [note, key] of keys) if (key.classList.contains("down")) release(note);
  };
  for (let note = first; note <= first + 24; note++) {
    const key = add(board, "button", { type: "button", class: BLACK.has(note % 12) ? "black" : "white", "aria-label": named(note) });
    keys.set(note, key);
    key.addEventListener("pointerdown", (event) => {
      if (holding) {
        const was = key.classList.contains("down");
        releaseAll();
        if (was) return;
      }
      press(note);
      key.setPointerCapture(event.pointerId);
    });
    for (const type of ["pointerup", "pointercancel"]) key.addEventListener(type, () => holding || release(note));
  }
  const held = new Map();
  addEventListener(
    "keydown",
    (event) => {
      const index = KEYS.indexOf(event.key.toLowerCase());
      if (index < 0 || event.ctrlKey || event.metaKey || event.altKey || event.target.closest?.("select, textarea")) return;
      event.preventDefault();
      event.stopPropagation();
      if (!event.repeat) {
        held.set(event.code, first + index);
        press(first + index);
      }
    },
    true,
  );
  addEventListener("keyup", (event) => {
    if (held.has(event.code)) release(held.get(event.code));
    held.delete(event.code);
  });
  addEventListener("blur", releaseAll);
  return {
    hold(on) {
      holding = on;
      releaseAll();
    },
  };
}

/* The demos. */

/** A tube to reshape by hand while it sings. */
function tube(root, w) {
  const shapes = {
    ee: [1.1, 2.3, 8.0, 5.2, 1.3, 0.5, 0.5, 3.7],
    eh: [1.2, 1.9, 4.6, 5.5, 3.1, 2.5, 4.2, 4.8],
    ah: [1.8, 0.5, 0.3, 1.7, 4.0, 7.8, 7.4, 5.4],
    aw: [2.0, 0.3, 0.3, 0.9, 2.3, 7.2, 4.0, 1.0],
    oo: [4.5, 2.1, 6.9, 1.0, 0.4, 2.5, 6.0, 0.4],
    "plain tube": [3, 3, 3, 3, 3, 3, 3, 3],
  };
  let areas = [...shapes.ah];
  let length = 17.5;
  let node;
  const row = add(root, "div", { class: "row" });
  const mouth = figure(root, "Where the tube lies in the head: blue is air, pink is tongue", 420);
  mouth.canvas.className = "mouth";
  const side = figure(root, "The same tube straightened, folds left and lips right. Drag it up or down to reshape it.", 200);
  side.canvas.className = "tube";
  const answer = figure(root, "What the tube lets through: its peaks are the resonances", 200);
  const draw = () => {
    drawMouth(mouth, areas);
    side.begin();
    drawTube(side, areas, BLUE, { dots: true });
    drawResponse(answer, w, areas, length, ORANGE);
  };
  const send = (...message) => node?.port.postMessage(message);
  const shape = (next) => {
    areas = [...next];
    areas.forEach((a, i) => send("set_control", i, a));
    draw();
  };
  for (const [name, next] of Object.entries(shapes)) button(row, name, () => shape(next));
  const settings = add(root, "div", { class: "row" });
  const move = (event) => {
    const box = side.canvas.getBoundingClientRect();
    const i = Math.min(7, Math.max(0, Math.floor(((event.clientX - box.left) / box.width) * 8)));
    const off = Math.abs((event.clientY - box.top) / box.height - 0.5) * side.canvas.height;
    areas[i] = Math.min(8, Math.max(0.2, (off / (side.canvas.height / 2 - 8)) ** 2 * 8));
    send("set_control", i, areas[i]);
    draw();
  };
  side.canvas.addEventListener("pointerdown", (event) => {
    side.canvas.setPointerCapture(event.pointerId);
    move(event);
  });
  side.canvas.addEventListener("pointermove", (event) => side.canvas.hasPointerCapture(event.pointerId) && move(event));
  const keys = keyboard(root, 48, (note) => send("note_on", note, 0.8), (note) => send("note_off", note));
  const start = button(
    settings,
    "▶ Start sound",
    async () => {
      start.disabled = true;
      const ctx = audio();
      await ctx.audioWorklet.addModule(here("worklet.js"));
      node = new AudioWorkletNode(ctx, "vocalforge", { processorOptions: { wasm: await bytes } });
      node.connect(ctx.destination);
      meter(root, node);
      shape(areas);
      send("set_control", 8, length);
      start.textContent = "Sound is on: hold a key";
      root.dataset.ready = "true";
    },
    "play",
  );
  const hold = add(settings, "label", {}, add(document.createElement("span"), "input", { type: "checkbox" }), " Hold note");
  hold.querySelector("input").addEventListener("change", (event) => keys.hold(event.target.checked));
  slider(settings, "Length", 13, 20, 0.5, length, " cm", (v) => {
    length = v;
    send("set_control", 8, v);
    draw();
  });
  slider(settings, "Effort", 0, 1, 0.05, 0.5, "", (v) => send("set_control", 9, v));
  slider(settings, "Breath", 0, 1, 0.05, 0.15, "", (v) => send("set_control", 11, v));
  draw();
}

/** The folds' cycle, and what two settings of it do to the sound. */
function source(root, w) {
  let [effort, corner, who] = [0.9, 7000, 2];
  const EVERYTHING = 31;
  const row = add(root, "div", { class: "row" });
  const one = figure(root, "One cycle of the folds. Blue: air getting through. Orange: its change, which is what the tube is fed. Dashed: as the singers sing.", 220);
  const settings = add(root, "div", { class: "row" });
  const buttons = add(root, "div", { class: "row" });
  const spectra = figure(root, "How loud each frequency is in the two held notes, up to 8 kHz. Blue: as the singers sing. Orange: your settings. Higher is louder.", 220);
  const draw = () => {
    one.begin();
    const usual = floats(w, w.cycle(0.5)).slice(0, 400);
    const now = floats(w, w.cycle(effort));
    const slope = now.slice(0, 400);
    const flow = now.slice(400);
    const high = Math.max(...flow);
    const deepest = 0.5 * Math.PI / 0.08;
    one.lineWidth = 3;
    trace(one, flow, (v) => 90 - (v / high) * 75, BLUE);
    trace(one, slope, (v) => 130 - (v / deepest) * 85, ORANGE);
    one.setLineDash([5, 5]);
    one.lineWidth = 1;
    trace(one, usual, (v) => 130 - (v / deepest) * 85, getComputedStyle(one.canvas).color);
    one.setLineDash([]);
    one.fillStyle = getComputedStyle(one.canvas).color;
    mark(one, "open →", 4, 214, "left");
    mark(one, "shut", 636, 214, "right");
  };
  let drawn = [];
  const plot = () => {
    spectra.begin();
    hertz(spectra, 8000, 1000);
    if (!drawn.length) {
      spectra.fillStyle = getComputedStyle(spectra.canvas).color;
      mark(spectra, "Press a play button to see the sound", 320, 100);
      return;
    }
    const top = Math.max(...drawn.map((d) => Math.max(...(d?.db ?? [-99]))));
    for (const d of drawn) {
      if (!d) continue;
      spectra.lineWidth = 2.5;
      trace(spectra, d.db, (v) => Math.min(200, 10 + ((top - v) / 80) * 190), d.colour);
    }
  };
  const hear = (slot, colour) => (b) =>
    busy(b, () => {
      const [e, c] = slot ? [effort, corner] : [0.5, 2000];
      const sound = floats(w, w.held(who, e, c, EVERYTHING));
      // The outline over the harmonics: at each frequency, the loudest within half a harmonic.
      const raw = floats(w, w.spectrum(1));
      const f0 = 440 * 2 ** ((w.held_note(who) - 69) / 12);
      const reach = Math.ceil((0.55 * f0) / (8000 / raw.length));
      const db = [...raw].map((_, i) => raw.subarray(Math.max(0, i - reach), i + reach + 1).reduce((m, v) => Math.max(m, v), -999));
      drawn[slot] = { db, colour };
      plot();
      play(root, [sound], [1]);
    });
  select(row, "Singer", SINGERS, (i) => {
    who = i;
    drawn = [];
    plot();
  }).value = who;
  slider(settings, "Effort (how fast the folds shut)", 0, 1, 0.05, effort, "", (v) => {
    effort = v;
    draw();
  });
  slider(settings, "Corner (rounding off above)", 1000, 16000, 500, corner, " Hz", (v) => (corner = v));
  button(buttons, "▶ As the singers sing", hear(0, BLUE), "play");
  button(buttons, "▶ With your settings", hear(1, ORANGE), "play");
  draw();
  plot();
}

/** The five singers' tubes side by side. */
function singers(root, w) {
  const cards = add(root, "div", { class: "cards" });
  const plain = [...Array(8).keys()].map((i) => w.plain_area(i));
  SINGERS.forEach((name, who) => {
    const card = add(cards, "div");
    const areas = [...Array(8).keys()].map((i) => w.area(who, 0, i));
    const length = w.tube_length(who);
    button(card, `▶ ${name}, ${named(w.held_note(who))}`, (b) => busy(b, () => play(root, [floats(w, w.held(who, 0.5, 2000, 31))], [1])), "play");
    const side = figure(card, `Tube, ${length} cm. Dashed: the "ah" for men.`, 150, 320);
    side.begin();
    drawTube(side, areas, COLOURS[who], { ghost: plain });
    drawResponse(figure(card, "Its resonances, up to 5 kHz", 150, 320), w, areas, length, COLOURS[who]);
  });
}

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

/** The kinds of unsteadiness, each to be switched off. */
function life(root, w) {
  const kinds = ["jitter and shimmer", "slow wandering", "mouth wobble", "scoop into the note", "vibrato"];
  let [who, bits] = [2, 31];
  const row = add(root, "div", { class: "row" });
  const boxes = add(root, "div", { class: "row" });
  const buttons = add(root, "div", { class: "row" });
  const pitch = figure(root, "Pitch over the four seconds, in cents from the note (100 cents is a semitone)", 200);
  const loud = figure(root, "Loudness over the same time", 110);
  const show = (sound) => {
    const hz = 440 * 2 ** ((w.held_note(who) - 69) / 12);
    pitch.begin();
    for (const cents of [-50, 0, 50]) {
      pitch.globalAlpha = 0.2;
      pitch.fillRect(0, 100 - 1.6 * cents, 640, 1);
      pitch.globalAlpha = 1;
      mark(pitch, `${cents > 0 ? "+" : ""}${cents}`, 2, 96 - 1.6 * cents, "left");
    }
    const found = pitches(sound, hz).slice(0, 345);
    pitch.lineWidth = 2;
    trace(pitch, found, (v) => Math.min(195, Math.max(5, 100 - 1.6 * v)), ORANGE, 0, (640 * found.length) / 400);
    const levels = [];
    for (let at = 0; at + 960 <= sound.length; at += 960) {
      levels.push(Math.sqrt(sound.subarray(at, at + 960).reduce((s, x) => s + x * x, 0) / 960));
    }
    const most = Math.max(...levels);
    loud.begin();
    trace(loud, levels, (v) => 105 - (v / most) * 98, GREEN);
  };
  const sing = () => {
    const sound = floats(w, w.held(who, 0.5, 2000, bits));
    show(sound);
    return sound;
  };
  select(row, "Singer", SINGERS, (i) => {
    who = i;
    sing();
  }).value = who;
  const checks = kinds.map((kind, i) => {
    const label = add(boxes, "label");
    const box = add(label, "input", { type: "checkbox" });
    box.checked = true;
    label.append(` ${kind}`);
    box.addEventListener("change", () => {
      bits = box.checked ? bits | (1 << i) : bits & ~(1 << i);
      sing();
    });
    return box;
  });
  const all = (on) => (b) => {
    bits = on ? 31 : 0;
    for (const box of checks) box.checked = on;
    return busy(b, () => play(root, [sing()], [1]));
  };
  button(buttons, "▶ Play as ticked", (b) => busy(b, () => play(root, [sing()], [1])), "play");
  button(buttons, "▶ A machine (all off)", all(false), "play");
  button(buttons, "▶ A person (all on)", all(true), "play");
  sing();
}

/** A singer through the five vowels, with the resonances drawn as they move. */
function vowels(root, w) {
  let who = 0;
  const row = add(root, "div", { class: "row" });
  const buttons = add(root, "div", { class: "row" });
  const paths = figure(root, "The first three resonances through a, e, i, o, u. Height is pitch. Orange: the mouth slid straight. Blue: by fitted shapes.", 300);
  const side = figure(root, "The singer's tube for the vowel being sung", 150);
  const made = [];
  const areas = (v) => [...Array(8).keys()].map((i) => w.area(who, v, i));
  const y = (hz) => 280 - (Math.log2(hz / 350) / Math.log2(5000 / 350)) * 270;
  const draw = (seconds) => {
    paths.begin();
    for (const hz of [500, 1000, 2000, 4000]) {
      paths.globalAlpha = 0.15;
      paths.fillRect(0, y(hz), 640, 1);
      paths.globalAlpha = 1;
      mark(paths, `${hz} Hz`, 2, y(hz) - 3, "left");
    }
    VOWELS.forEach((v, i) => mark(paths, v, i * 128 + 64, 297));
    made.forEach((m, fitted) => {
      if (!m) return;
      for (let r = 0; r < 3; r++) {
        paths.lineWidth = fitted ? 2 : 4;
        trace(paths, m.trace.filter((_, i) => i % 3 === r), y, fitted ? BLUE : ORANGE);
      }
    });
    if (!made[0] && !made[1]) {
      paths.fillStyle = getComputedStyle(paths.canvas).color;
      mark(paths, "Press a play button", 320, 150);
    }
    side.begin();
    const vowel = seconds == null ? 0 : Math.min(4, Math.floor(seconds / 1.5));
    drawTube(side, areas(vowel), COLOURS[who]);
    if (seconds != null) {
      paths.fillStyle = getComputedStyle(paths.canvas).color;
      paths.fillRect((seconds / 7.5) * 640, 0, 2, 285);
    }
  };
  const hear = (fitted) => (b) =>
    busy(b, () => {
      // Each trace reading is three numbers, one every 25 ms of 7.5 seconds.
      made[fitted] ??= (() => {
        const all = floats(w, w.vowels(who, fitted));
        return { trace: [...all.slice(0, 900)], sound: all.slice(900) };
      })();
      play(root, [made[fitted].sound], [1], draw);
    });
  select(row, "Singer", SINGERS, (i) => {
    stopSound();
    who = i;
    made.length = 0;
    draw();
  });
  button(buttons, "▶ Slide straight", hear(0), "play");
  button(buttons, "▶ By fitted shapes", hear(1), "play");
  draw();
}

/** The five together, with their notes scrolling past. */
function choir(root, w) {
  const pieces = ["chorale", "Frère Jacques (round)", "Amazing Grace", "climb", "fugue"];
  let which = 0;
  let gains = [];
  let playing = false;
  const on = SINGERS.map(() => true);
  let levels = [];
  const row = add(root, "div", { class: "row" });
  const roll = figure(root, "Each bar is a note: higher is higher, longer is longer", 260);
  const who = add(root, "div", { class: "row legend" });
  const notes = () =>
    SINGERS.map((_, i) => {
      const all = floats(w, w.score(which, i));
      return [...Array(all.length / 3).keys()].map((n) => all.slice(3 * n, 3 * n + 3));
    });
  let score = notes();
  const draw = (seconds) => {
    const end = Math.max(...score.flat().map(([at, long]) => at + long));
    const all = score.flat().map((n) => n[2]);
    const [low, high] = [Math.min(...all) - 2, Math.max(...all) + 2];
    roll.begin();
    score.forEach((line, i) => {
      roll.fillStyle = COLOURS[i];
      for (const [at, long, note] of line) {
        roll.globalAlpha = !on[i] ? 0.12 : seconds != null && seconds >= at && seconds < at + long ? 1 : 0.6;
        roll.fillRect((at / end) * 640, 250 - ((note - low) / (high - low)) * 245, Math.max(2, (long / end) * 640 - 1.5), 7);
      }
    });
    roll.globalAlpha = 1;
    if (seconds != null) {
      roll.fillStyle = getComputedStyle(roll.canvas).color;
      roll.fillRect((seconds / end) * 640, 0, 2, 260);
    }
  };
  /** Each line at its level, and the whole just under full scale. */
  const mix = (sounds) => {
    const rms = (s) => Math.sqrt(s.reduce((m, x) => m + x * x, 0) / s.length);
    // Equal power, weighed by how the ear hears: a simple weighting that cuts the low end.
    const heard = (s) => {
      let [last, out] = [0, 0];
      const k = Math.exp((-2 * Math.PI * 500) / RATE);
      return s.map((x) => {
        out = k * (out + x - last);
        last = x;
        return out;
      });
    };
    const level = sounds.map((s) => 1 / rms(which ? heard(s) : s));
    let peak = 0;
    const length = Math.max(...sounds.map((s) => s.length));
    for (let i = 0; i < length; i++) {
      let sum = 0;
      for (let p = 0; p < sounds.length; p++) sum += (sounds[p][i] ?? 0) * level[p];
      peak = Math.max(peak, Math.abs(sum));
    }
    return level.map((l) => (0.9 * l) / peak);
  };
  let ready;
  const stop = () => {
    stopSound();
    playing = false;
  };
  const start = button(
    row,
    "▶ Play",
    async (b) => {
      if (playing) return stop();
      const chosen = which;
      ready ??= await busy(b, () => SINGERS.map((_, i) => floats(w, w.piece(chosen, i))));
      levels = mix(ready);
      gains = play(root, ready, levels.map((l, i) => (on[i] ? l : 0)), (t) => {
        if (t == null) {
          playing = false;
          b.textContent = "▶ Play";
        }
        draw(t);
      });
      playing = true;
      b.textContent = "■ Stop";
    },
    "play",
  );
  select(row, "Piece", pieces, (i) => {
    stop();
    start.textContent = "▶ Play";
    which = i;
    ready = undefined;
    score = notes();
    draw();
  });
  SINGERS.forEach((name, i) => {
    const label = add(who, "label");
    const box = add(label, "input", { type: "checkbox" });
    box.checked = true;
    add(label, "span", {}, add(document.createElement("span"), "i", { style: `background:${COLOURS[i]}` }), name);
    box.addEventListener("change", () => {
      on[i] = box.checked;
      if (playing) gains[i].gain.value = on[i] ? levels[i] : 0;
      else draw();
    });
  });
  draw();
}

/* The techniques: each take of `examples/shared/technique.rs` in its versions. */

// In the order of `TAKES`: the buttons, the singers that may be asked and what to draw.
const TAKES = {
  tone: { id: 0, versions: ["clear", "breathy", "soft", "loud"], who: [0, 1, 2, 3, 4], picture: "spectrum" },
  onset: { id: 1, versions: ["balanced", "breathy", "hard"], who: [0, 1, 2, 3, 4], picture: "loudness" },
  join: { id: 2, versions: ["legato", "staccato", "slide"], who: [0, 1, 2, 3, 4], picture: "pitch" },
  modify: { id: 3, versions: ["mouth held still", "mouth opening"], who: [1], picture: "loudness" },
  ring: { id: 4, versions: ["without the ring", "with the ring"], who: [2, 4], picture: "outline" },
  register: { id: 5, versions: ["chest", "head", "flip half way", "mixed"], who: [1, 2], picture: "spectra" },
  blend: {
    id: 6,
    versions: ["straight, matched", "some vibrato, matched", "wide vibrato, matched", "straight, mouths apart", "some vibrato, mouths apart", "wide vibrato, mouths apart"],
    who: [0],
    picture: "spectra",
  },
  tuning: { id: 7, versions: ["as a piano", "pure"], who: [0], picture: "beats" },
  section: { id: 8, versions: ["one to a part", "three to a part"], who: [0], picture: "spectra" },
  breathing: { id: 9, versions: ["all breathe together", "breathe in turn"], who: [0], picture: "loudness" },
  overtone: { id: 10, versions: ["plain drone", "whistled tune"], who: [4], picture: "spectra" },
  stops: { id: 11, versions: ["pa", "ta", "ka"], who: [0, 1, 2, 3, 4], picture: "spectra" },
  hisses: { id: 12, versions: ["fa", "sa", "sha"], who: [0, 1, 2, 3, 4], picture: "spectra" },
  ending: { id: 13, versions: ["all on the beat", "each in their own time"], who: [0], picture: "loudness" },
  hum: { id: 14, versions: ["mm, then a", "nn, then a", "ng, then a"], who: [2, 1, 3, 4], picture: "spectra" },
  nasal: { id: 15, versions: ["plain", "through the nose", "twang"], who: [2, 1, 3], picture: "outline" },
  room: { id: 16, versions: ["no room", "a practice room", "a church"], who: [0], picture: "loudness" },
  lock: { id: 17, versions: ["not listening", "listening", "too eager"], who: [0], picture: "beats" },
  drift: { id: 18, versions: ["held by a piano", "on their own"], who: [0], picture: "height" },
  straw: { id: 19, versions: ["open a", "through a straw", "lip trill"], who: [0], picture: "spectra" },
  whistle: { id: 20, versions: ["mouth left on a", "mouth following", "whistle tone"], who: [0], picture: "loudness" },
};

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

const PICTURES = {
  height: "How high the C above middle C is, each time the chord of C comes round: a line for every 10 cents, the top one as on a piano",
  spectrum: "How loud each frequency is, up to 8 kHz. Higher is louder; the last one played is drawn solid.",
  outline: "The outline over the harmonics, up to 8 kHz. Higher is louder; the last one played is drawn solid.",
  beats: "The first chord, only around 654 Hz, where two singers' harmonics meet: a level that swells and sinks is beating",
  loudness: "Loudness over time. The last one played is drawn solid.",
  pitch: "Pitch over time: a line for each semitone. The last one played is drawn solid.",
  spectra: "Time runs to the right, frequency upward to 5 kHz; darker is louder",
};

function technique(root, w) {
  const take = TAKES[root.dataset.take];
  let who = take.who[0];
  const row = add(root, "div", { class: "row" });
  const buttons = add(root, "div", { class: "row" });
  const picture = figure(root, PICTURES[take.picture], take.picture === "spectra" ? 220 : 170);
  const made = new Map();
  // The pictures of the last two versions played: the newest solid, the other faint.
  let drawn = [];
  const colours = [ORANGE, BLUE];
  const loudness = (sound) => {
    const levels = [];
    for (let at = 0; at + 960 <= sound.length; at += 960) {
      levels.push(Math.sqrt(sound.subarray(at, at + 960).reduce((s, x) => s + x * x, 0) / 960));
    }
    return levels;
  };
  const measure = (sound) => {
    const { width } = picture.canvas;
    if (take.picture === "loudness") return loudness(sound);
    if (take.picture === "height") return heights(sound, 4 * 440 * 2 ** ((48 - 69) / 12));
    if (take.picture === "beats") {
      // A narrow band: the sound turned down to nothing at 654 Hz, then smoothed.
      const keep = Math.exp((-2 * Math.PI * 8) / RATE);
      let [re, im] = [0, 0];
      const level = sound.subarray(0, 2.4 * RATE).map((x, i) => {
        const at = (2 * Math.PI * 654 * i) / RATE;
        re = keep * re + (1 - keep) * x * Math.cos(at);
        im = keep * im + (1 - keep) * x * Math.sin(at);
        return Math.hypot(re, im);
      });
      // From when it has settled.
      return loudness(level.subarray(0.3 * RATE));
    }
    if (take.picture === "pitch") {
      // From the first note's pitch. Silence has none.
      const root = 440 * 2 ** ((w.held_note(who) - 7 - 69) / 12);
      const loud = loudness(sound);
      const quiet = 0.15 * Math.max(...loud);
      return pitches(sound, root * 2 ** (3.5 / 12), 0.6, 1.4).map((c, i) => (loud[Math.floor(i / 2)] > quiet ? c + 350 : NaN));
    }
    if (take.picture === "spectrum" || take.picture === "outline") {
      // Every harmonic by itself, or the outline over them as in the chapter on the source.
      const raw = floats(w, w.spectrum(1));
      const f0 = 440 * 2 ** ((w.held_note(who) - 69) / 12);
      const reach = take.picture === "outline" ? Math.ceil((0.55 * f0) / (8000 / raw.length)) : 3;
      return [...raw].map((_, i) => raw.subarray(Math.max(0, i - reach), i + reach + 1).reduce((m, v) => Math.max(m, v), -999));
    }
    // A column of spectrum for every few pixels.
    const columns = width / 4;
    const all = floats(w, w.spectrogram(columns));
    const tall = all.length / columns;
    return [...Array(columns).keys()].map((i) => all.subarray(i * tall, (i + 1) * tall));
  };
  const draw = (seconds, length) => {
    const { width, height } = picture.canvas;
    picture.begin();
    if (!drawn.length) {
      mark(picture, "Press a play button to see the sound", width / 2, height / 2);
      return;
    }
    const ink = getComputedStyle(picture.canvas).color;
    if (take.picture === "spectra") {
      const columns = drawn[0].data;
      const top = Math.max(...columns.map((c) => Math.max(...c)));
      picture.fillStyle = drawn[0].colour;
      columns.forEach((column, i) => {
        const tall = (height - 18) / column.length;
        column.forEach((v, k) => {
          picture.globalAlpha = Math.max(0, Math.min(1, 1.2 - (top - v) / 45));
          picture.fillRect(i * 4, height - 18 - (k + 1) * tall, 4, tall + 0.5);
        });
      });
      picture.globalAlpha = 1;
      picture.fillStyle = ink;
      mark(picture, drawn[0].name, 4, height - 4, "left");
    } else {
      let y;
      if (take.picture === "loudness" || take.picture === "beats") {
        const top = Math.max(...drawn.flatMap((d) => d.data));
        y = (v) => height - 22 - (v / top) * (height - 34);
      } else if (take.picture === "height") {
        y = (v) => 24 + (-v / 60) * (height - 48);
        picture.globalAlpha = 0.15;
        for (let cents = 0; cents >= -50; cents -= 10) picture.fillRect(0, y(cents), width, 1);
        picture.globalAlpha = 1;
      } else if (take.picture === "pitch") {
        y = (v) => Math.min(height - 20, Math.max(2, height - 30 - (v / 800) * (height - 40)));
        picture.globalAlpha = 0.15;
        for (let cents = 0; cents <= 700; cents += 100) picture.fillRect(0, y(cents), width, 1);
        picture.globalAlpha = 1;
      } else {
        hertz(picture, 8000, 1000);
        const top = Math.max(...drawn.map((d) => Math.max(...d.data)));
        y = (v) => Math.min(height - 20, 10 + ((top - v) / 70) * (height - 30));
      }
      const longest = Math.max(...drawn.map((d) => d.data.length));
      drawn.toReversed().forEach((d) => {
        picture.globalAlpha = d === drawn[0] ? 1 : 0.35;
        picture.lineWidth = d === drawn[0] ? 2.5 : 1.5;
        trace(picture, d.data, y, d.colour, 0, (width * d.data.length) / longest);
      });
      picture.globalAlpha = 1;
      drawn.forEach((d, i) => {
        picture.fillStyle = d.colour;
        picture.textAlign = "right";
        picture.fillText(d.name, width - 4 - i * 220, 14);
      });
    }
    if (seconds != null && ["height", "loudness", "pitch", "spectra"].includes(take.picture)) {
      picture.fillStyle = ink;
      picture.fillRect((seconds / length) * width, 0, 2, height - 18);
    }
  };
  const hear = (version) => (b) =>
    busy(b, () => {
      const key = `${who} ${version}`;
      if (!made.has(key)) {
        const sound = floats(w, w.technique(take.id, version, who));
        const data = measure(sound);
        made.set(key, { sound, data, name: take.versions[version], colour: colours[version % 2] });
      }
      const next = made.get(key);
      drawn = [next, ...drawn.filter((d) => d !== next)].slice(0, 2);
      if (drawn[1]) drawn[1] = { ...drawn[1], colour: next.colour === ORANGE ? BLUE : ORANGE };
      const length = next.sound.length / RATE;
      // Draw the longest of the pictures over the same width.
      play(root, [next.sound], [1], (t) => draw(t, (length * Math.max(...drawn.map((d) => d.data.length))) / next.data.length));
    });
  if (take.who.length > 1) {
    select(row, "Singer", take.who.map((i) => SINGERS[i]), (i) => {
      stopSound();
      who = take.who[i];
      drawn = [];
      draw();
    });
  }
  take.versions.forEach((name, version) => button(buttons, `▶ ${name}`, hear(version), "play"));
  draw();
}

const DEMOS = { tube, source, singers, life, vowels, choir, technique };

for (const root of document.querySelectorAll(".demo")) {
  wasm
    .then((w) => {
      DEMOS[root.dataset.demo](root, w);
      root.dataset.drawn = "true";
    })
    .catch((error) => {
      root.textContent = `This demo could not start: ${error.message}`;
      console.error(error);
    });
}
