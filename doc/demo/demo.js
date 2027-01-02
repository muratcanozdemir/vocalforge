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

/** Runs steps in the worker, and gives what each made: see `compute.js`. */
const compute = (() => {
  const waiting = new Map();
  let worker;
  let id = 0;
  const start = () => {
    worker = new Worker(here("compute.js"));
    worker.onmessage = ({ data }) => {
      const { resolve, reject } = waiting.get(data.id);
      waiting.delete(data.id);
      if (data.error) reject(new Error(data.error));
      else resolve(data.results);
    };
    worker.onerror = () => {
      for (const { reject } of waiting.values()) reject(new Error("the computing stopped"));
      waiting.clear();
      // The next press starts another.
      worker.terminate();
      worker = undefined;
    };
    bytes.then((module) => worker.postMessage({ module }));
  };
  return async (...steps) => {
    if (!worker) start();
    // After the module: messages are handled in the order they are sent.
    await bytes;
    return new Promise((resolve, reject) => {
      waiting.set(++id, { resolve, reject });
      worker.postMessage({ id, steps });
    });
  };
})();

let context;
function audio() {
  context ??= new AudioContext({ sampleRate: RATE });
  context.resume();
  return context;
}

/** Stops whatever on the page is sounding. Only one thing plays at a time. */
let stopSound = () => {};

/** The last sound asked for: one that takes long to compute must not cut in on a later one. */
let asked = 0;

/** To be called when a button is pressed. Tells, later, whether it is still the last one. */
function claim() {
  // While the press still counts as one, so that the browser lets the page make sound.
  audio();
  const mine = ++asked;
  return () => mine === asked;
}

/** Stops the sound, and any that is still on its way. */
function hush() {
  asked++;
  stopSound();
}

/**
 * Watches a node and leaves the loudest sample it has seen on the demo, for the page's test.
 * Gives what stops the watching.
 */
function meter(root, node) {
  const analyser = new AnalyserNode(node.context, { fftSize: 2048 });
  node.connect(analyser);
  const wave = new Float32Array(analyser.fftSize);
  let timer;
  const look = () => {
    analyser.getFloatTimeDomainData(wave);
    const peak = wave.reduce((m, x) => Math.max(m, Math.abs(x)), 0);
    root.dataset.peak = Math.max(peak, Number(root.dataset.peak) || 0);
  };
  const watch = () => {
    look();
    timer = setTimeout(watch, 40);
  };
  // How many are watching, also for the page's test.
  const count = (by) => (document.body.dataset.meters = Number(document.body.dataset.meters ?? 0) + by);
  count(1);
  watch();
  return () => {
    clearTimeout(timer);
    look();
    count(-1);
  };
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
  const unwatch = meter(root, out);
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
    unwatch();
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

/** Shows that a button's sound is being computed. */
async function busy(b, work) {
  const text = b.textContent;
  b.disabled = true;
  b.textContent = "Singing…";
  try {
    return await work();
  } finally {
    b.disabled = false;
    b.textContent = text;
  }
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

/** The numbers in one look at a mouth: as `LOOK` in `examples/shared/technique.rs`. */
const LOOK = 15;

/** The mouths of a take, from what `mouths` left: each singer's looks, one after another. */
function looks(all) {
  const [singers, count] = all;
  return [...Array(singers).keys()].map((s) =>
    [...Array(count).keys()].map((i) => {
      const from = 2 + (s * count + i) * LOOK;
      const v = all.subarray(from, from + LOOK);
      const [length, at, most, hiss, nose, pursed, straw] = v.subarray(8);
      return { areas: [...v.subarray(0, 8)], length, at, most, hiss, nose, pursed, straw };
    }),
  );
}

const between = (values, share) => {
  const at = share * (values.length - 1);
  const below = Math.min(values.length - 2, Math.floor(at));
  return values[below] + (at - below) * (values[below + 1] - values[below]);
};

/** In words, what a mouth is doing beyond its shape. */
function doing(m, usual) {
  const place = m.at >= 0.99 ? "lips" : m.at >= 0.93 ? "teeth" : m.at >= 0.84 ? "ridge behind the teeth" : m.at >= 0.7 ? "hard palate" : "soft palate";
  const said = [];
  if (m.at >= 0 && m.most < 1) said.push(`${m.most < 0.01 ? "shut" : "narrowed"} at the ${place}`);
  if (m.hiss >= 0) said.push("hissing");
  if (m.nose > 0) said.push("way to the nose open");
  if (m.pursed > 0) said.push("lips pursed");
  if (m.straw > 0) said.push("a straw in the lips");
  if (usual && Math.abs(m.length - usual) > 0.5) said.push(`tube ${Math.abs(m.length - usual).toFixed(1)} cm ${m.length < usual ? "shorter" : "longer"}`);
  return said.join(", ");
}

/** A mouth that only has a shape. */
const AT_REST = { at: -1, most: 0, hiss: -1, nose: 0, pursed: 0, straw: 0, length: 17.5 };

/** The roof of the mouth and back of the throat, in the head's own units, for a tube of `cm`. */
function wallOf(cm) {
  const [turn, roof] = [55 * Math.PI, 180];
  // 180 of throat for 17.5 cm. A shorter tube has its folds higher up.
  const total = (cm / 17.5) * (180 + turn + roof);
  const throat = total - turn - roof;
  /** A point `s` along the wall and `d` from it into the tube. */
  const point = (s, d = 0) => {
    if (s < throat) return [230 + d, 210 + throat - s];
    if (s > throat + turn) return [340 + s - throat - turn, 100 + d];
    const angle = Math.PI + (s - throat) / 110;
    return [340 + (110 - d) * Math.cos(angle), 210 + (110 - d) * Math.sin(angle)];
  };
  return { total, folds: 210 + throat, point };
}

const deep = (area) => 90 * Math.sqrt(area / 8);

/**
 * The way through the nose: from where it branches off, over the palate, to the nostrils. Shut,
 * it is only outlined, with the soft palate across its mouth.
 */
function drawNose(c, nose, [x, y], open) {
  const way = [[x, y], [x + 22, 72], [370, 52], [470, 52], [548, 72]];
  const legs = way.slice(1).map((to, i) => Math.hypot(to[0] - way[i][0], to[1] - way[i][1]));
  const whole = legs.reduce((a, b) => a + b);
  const along = (share) => {
    let left = share * whole;
    let i = 0;
    while (i < legs.length - 1 && left > legs[i]) left -= legs[i++];
    return [0, 1].map((k) => way[i][k] + ((way[i + 1][k] - way[i][k]) * left) / legs[i]);
  };
  const side = (share, sign) => {
    const [before, after] = [along(Math.max(0, share - 0.04)), along(Math.min(1, share + 0.04))];
    const [dx, dy] = [after[0] - before[0], after[1] - before[1]];
    const half = (sign * 26 * Math.sqrt(between(nose.areas, share) / 8)) / Math.hypot(dx, dy);
    const at = along(share);
    return [at[0] - dy * half, at[1] + dx * half];
  };
  const shares = [...Array(61).keys()].map((i) => i / 60);
  c.beginPath();
  shares.forEach((share, i) => c[i ? "lineTo" : "moveTo"](...side(share, -1)));
  for (const share of shares.toReversed()) c.lineTo(...side(share, 1));
  c.closePath();
  c.save();
  if (open > 0) {
    c.strokeStyle = c.fillStyle = GREEN;
    c.globalAlpha = 0.45;
    c.fill();
    c.globalAlpha = 1;
    c.lineWidth = 2;
  } else {
    c.lineWidth = 1;
    c.globalAlpha = 0.45;
    c.setLineDash([5, 5]);
  }
  c.stroke();
  c.restore();
  if (open > 0) return;
  c.lineWidth = 6;
  c.beginPath();
  c.moveTo(...side(0, -1));
  c.lineTo(...side(0, 1));
  c.stroke();
}

/**
 * A side view of a head with the tube bent to where it lies. A sketch, not anybody's anatomy.
 * `m` is how the mouth stands. `nose` adds the way through it, `lips` draws them, `ghost` dashes
 * where the tongue would lie for another mouth, and `labels` names the parts.
 */
function drawMouth(c, m, { air = BLUE, nose, lips = false, ghost, labels = false } = {}) {
  const skin = getComputedStyle(c.canvas).color;
  const { total, folds, point } = wallOf(m.length);
  const shares = [...Array(201).keys()].map((i) => i / 200);
  // The tongue makes every narrow place but the one at the very end, which the lips make.
  const across = (share) => {
    const open = between(m.areas, share);
    const tongued = m.at >= 0 && m.at < 0.975 && Math.abs(share - m.at) < 0.028;
    return deep(tongued ? Math.min(open, m.most) : open);
  };
  const path = (points) => {
    c.beginPath();
    points.forEach(([x, y], i) => c[i ? "lineTo" : "moveTo"](x, y));
  };
  const fixed = shares.map((s) => point(s * total));
  const tongue = shares.map((s) => point(s * total, across(s)));
  const lip = tongue.at(-1)[1];
  c.strokeStyle = skin;
  c.globalAlpha = 0.35;
  c.lineWidth = 3;
  path([[470, 4], [505, 30], [575, 66], [530, 78], [536, 92], fixed.at(-1)]);
  c.stroke();
  path([tongue.at(-1), [538, lip + 14], [522, lip + 30], [530, 275], [505, 298], [390, 320], [360, 416]]);
  c.stroke();
  path([[190, 416], [190, 250], [140, 180], [135, 90], [180, 4]]);
  c.stroke();
  c.fillStyle = "#d9548a";
  path([...tongue, [505, 280], [360, 305], [300, folds]]);
  c.fill();
  c.fillStyle = air;
  c.globalAlpha = 0.45;
  path([...fixed, ...tongue.toReversed()]);
  c.fill();
  c.globalAlpha = 1;
  c.strokeStyle = air;
  path(fixed);
  c.stroke();
  path(tongue);
  c.stroke();
  if (ghost) {
    const other = wallOf(ghost.length);
    c.save();
    c.strokeStyle = skin;
    c.lineWidth = 2;
    c.globalAlpha = 0.6;
    c.setLineDash([6, 6]);
    path(shares.map((s) => other.point(s * other.total, deep(between(ghost.areas, s)))));
    c.stroke();
    c.restore();
  }
  c.strokeStyle = skin;
  if (nose) drawNose(c, nose, point(nose.branch * total), m.nose);
  if (lips) {
    const shut = m.at >= 0.975 ? Math.min(between(m.areas, 1), m.most) : between(m.areas, 1);
    const out = 16 * m.pursed;
    c.fillStyle = "#d9548a";
    // The lower lip stands up from the jaw.
    const below = 107 + deep(shut);
    if (below < lip) c.fillRect(516, below, 14, lip - below);
    for (const y of [93, 107 + deep(shut)]) {
      c.beginPath();
      c.ellipse(524 + out / 2, y, 11 + out / 2, 7, 0, 0, 2 * Math.PI);
      c.fill();
    }
    if (m.straw > 0) {
      c.fillStyle = ORANGE;
      c.fillRect(528, 100 + deep(shut) / 2 - 4, 108, 8);
    }
  }
  // Noise: a spray just past the narrow place.
  if (m.hiss >= 0) {
    c.fillStyle = skin;
    for (let i = 0; i < 40; i++) {
      const share = Math.min(1, m.hiss + 0.02 + 0.1 * Math.random());
      const [x, y] = point(share * total, Math.random() * Math.max(6, across(share)));
      c.fillRect(x, y, 3, 3);
    }
  }
  // Where the folds are.
  c.fillStyle = ORANGE;
  c.fillRect(230, folds - 2, Math.max(8, across(0)), 6);
  if (labels) {
    c.fillStyle = skin;
    mark(c, "roof of the mouth", 390, 62);
    mark(c, "tongue", 390, 250);
    mark(c, "lips", 585, 112);
    mark(c, "throat", 130, 290);
    mark(c, "vocal folds", 265, 410);
  }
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
    mouth.begin();
    drawMouth(mouth, { ...AT_REST, areas }, { labels: true });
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
    busy(b, async () => {
      const wanted = claim();
      const singer = who;
      const [e, c] = slot ? [effort, corner] : [0.5, 2000];
      const [sound, raw] = await compute(["held", who, e, c, EVERYTHING], ["spectrum", 1]);
      if (!wanted() || singer !== who) return;
      // The outline over the harmonics: at each frequency, the loudest within half a harmonic.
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
    button(card, `▶ ${name}, ${named(w.held_note(who))}`, (b) =>
      busy(b, async () => {
        const wanted = claim();
        const [sound] = await compute(["held", who, 0.5, 2000, 31]);
        if (wanted()) play(root, [sound], [1]);
      }), "play");
    const side = figure(card, `Tube, ${length} cm. Dashed: the "ah" for men.`, 150, 320);
    side.begin();
    drawTube(side, areas, COLOURS[who], { ghost: plain });
    drawResponse(figure(card, "Its resonances, up to 5 kHz", 150, 320), w, areas, length, COLOURS[who]);
  });
}

/** The kinds of unsteadiness, each to be switched off. */
async function life(root, w) {
  const kinds = ["jitter and shimmer", "slow wandering", "mouth wobble", "scoop into the note", "vibrato"];
  let [who, bits] = [2, 31];
  const row = add(root, "div", { class: "row" });
  const boxes = add(root, "div", { class: "row" });
  const buttons = add(root, "div", { class: "row" });
  const pitch = figure(root, "Pitch over the four seconds, in cents from the note (100 cents is a semitone)", 200);
  const loud = figure(root, "Loudness over the same time", 110);
  const show = (sound, measured) => {
    pitch.begin();
    for (const cents of [-50, 0, 50]) {
      pitch.globalAlpha = 0.2;
      pitch.fillRect(0, 100 - 1.6 * cents, 640, 1);
      pitch.globalAlpha = 1;
      mark(pitch, `${cents > 0 ? "+" : ""}${cents}`, 2, 96 - 1.6 * cents, "left");
    }
    const found = measured.slice(0, 345);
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
  // The last singing asked for is the one drawn: they come back in the order they were asked.
  let sung = 0;
  const sing = async () => {
    const mine = ++sung;
    const hz = 440 * 2 ** ((w.held_note(who) - 69) / 12);
    const [sound, measured] = await compute(["held", who, 0.5, 2000, bits], ["pitches", hz]);
    if (mine === sung) show(sound, measured);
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
  const hear = (b) =>
    busy(b, async () => {
      const wanted = claim();
      const sound = await sing();
      if (wanted()) play(root, [sound], [1]);
    });
  const all = (on) => (b) => {
    bits = on ? 31 : 0;
    for (const box of checks) box.checked = on;
    return hear(b);
  };
  button(buttons, "▶ Play as ticked", hear, "play");
  button(buttons, "▶ A machine (all off)", all(false), "play");
  button(buttons, "▶ A person (all on)", all(true), "play");
  await sing();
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
    busy(b, async () => {
      const wanted = claim();
      const singer = who;
      if (!made[fitted]) {
        // Each trace reading is three numbers, one every 25 ms of 7.5 seconds.
        const [all] = await compute(["vowels", singer, fitted]);
        if (singer !== who) return;
        made[fitted] = { trace: [...all.slice(0, 900)], sound: all.slice(900) };
      }
      if (wanted()) play(root, [made[fitted].sound], [1], draw);
    });
  select(row, "Singer", SINGERS, (i) => {
    hush();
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
    hush();
    playing = false;
  };
  const start = button(
    row,
    "▶ Play",
    async (b) => {
      if (playing) return stop();
      const wanted = claim();
      const chosen = which;
      if (!ready) {
        const sounds = await busy(b, () => compute(...SINGERS.map((_, i) => ["piece", chosen, i])));
        if (chosen !== which) return;
        ready = sounds;
      }
      if (!wanted()) return;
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
  // The takes, from the list in `examples/shared/technique.rs`.
  const takes = JSON.parse(new TextDecoder().decode(Uint8Array.from(floats(w, w.takes()))));
  const id = takes.findIndex((t) => t.name === root.dataset.take);
  const take = takes[id];
  let who = take.who[0];
  const row = add(root, "div", { class: "row" });
  const buttons = add(root, "div", { class: "row" });
  // The straw is sung by the choir's rule, but by one tube.
  const five = take.choir && take.name !== "straw";
  const tubes = figure(
    root,
    five
      ? "Each singer's tube where it lies in the head, as it stands at this moment"
      : "The tube where it lies in the head, as it stands at this moment: pink is tongue and lips, above is the nose" +
          (take.choir ? "." : ". Dashed: the tongue for this singer's plain \"a\"."),
    five ? 400 : 450,
  );
  tubes.canvas.className = "mouth";
  const [numbers, count] = [floats(w, w.nose()), 8];
  const nose = { areas: [...numbers.subarray(0, count)], branch: numbers[count], length: numbers[count + 1] };
  const plain = (singer) => ({ areas: [...Array(8).keys()].map((i) => w.area(singer, 0, i)), length: w.tube_length(singer) });
  // The version whose mouths are drawn, and the moment of it.
  let shown;
  const drawTubes = (seconds) => {
    const { width, height } = tubes.canvas;
    tubes.begin();
    const usual = take.choir ? undefined : plain(who);
    let now = usual && [{ ...AT_REST, ...usual }];
    if (shown) {
      now = shown.mouths.map((all) => all[seconds == null ? all.length - 1 : Math.min(all.length - 1, Math.floor(seconds * 100))]);
    }
    if (!now) return mark(tubes, "Press a play button to see the tubes", width / 2, height / 2);
    if (now.length > 1) {
      // Three heads above, two below.
      const [cell, scale] = [width / 3, 0.45];
      now.forEach((m, i) => {
        const [left, top] = [(i % 3) * cell + (i < 3 ? 0 : cell / 2), Math.floor(i / 3) * 200];
        tubes.save();
        tubes.translate(left - 125 * scale, top);
        tubes.scale(scale, scale);
        drawMouth(tubes, m, { air: COLOURS[i], nose, lips: true });
        tubes.restore();
        tubes.fillStyle = getComputedStyle(tubes.canvas).color;
        tubes.globalAlpha = 1;
        mark(tubes, SINGERS[i], left + cell / 2, top + 195);
      });
      return;
    }
    const [m] = now;
    drawMouth(tubes, m, { nose, lips: true, ghost: usual });
    tubes.fillStyle = getComputedStyle(tubes.canvas).color;
    mark(tubes, doing(m, usual?.length), 4, height - 6, "left");
    if (shown) mark(tubes, shown.name, width - 4, height - 6, "right");
  };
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
  /** The sound of a version and what is drawn of it. */
  const make = async (version, singer) => {
    const note = w.held_note(singer);
    const columns = picture.canvas.width / 4;
    const also = {
      height: ["heights", 4 * 440 * 2 ** ((48 - 69) / 12)],
      // From the first note's pitch.
      pitch: ["pitches", 440 * 2 ** ((note - 7 - 69) / 12) * 2 ** (3.5 / 12), 0.6, 1.4],
      spectrum: ["spectrum", 1],
      outline: ["spectrum", 1],
      spectra: ["spectrogram", columns],
    }[take.picture];
    const results = await compute(["technique", id, version, singer], ...(also ? [also] : []), ["mouths"]);
    const [sound, measured] = results;
    return { sound, mouths: looks(results.at(-1)), data: measure(sound, measured, singer, columns) };
  };
  const measure = (sound, measured, singer, columns) => {
    if (take.picture === "loudness") return loudness(sound);
    if (take.picture === "height") return measured;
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
      // Silence has no pitch.
      const loud = loudness(sound);
      const quiet = 0.15 * Math.max(...loud);
      return measured.map((c, i) => (loud[Math.floor(i / 2)] > quiet ? c + 350 : NaN));
    }
    if (take.picture === "spectrum" || take.picture === "outline") {
      // Every harmonic by itself, or the outline over them as in the chapter on the source.
      const f0 = 440 * 2 ** ((w.held_note(singer) - 69) / 12);
      const reach = take.picture === "outline" ? Math.ceil((0.55 * f0) / (8000 / measured.length)) : 3;
      return [...measured].map((_, i) => measured.subarray(Math.max(0, i - reach), i + reach + 1).reduce((m, v) => Math.max(m, v), -999));
    }
    // A column of spectrum for every few pixels.
    const tall = measured.length / columns;
    return [...Array(columns).keys()].map((i) => measured.subarray(i * tall, (i + 1) * tall));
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
    busy(b, async () => {
      const wanted = claim();
      const singer = who;
      const key = `${singer} ${version}`;
      if (!made.has(key)) {
        made.set(key, { ...(await make(version, singer)), name: take.versions[version], colour: colours[version % 2] });
      }
      if (!wanted() || singer !== who) return;
      const next = made.get(key);
      drawn = [next, ...drawn.filter((d) => d !== next)].slice(0, 2);
      if (drawn[1]) drawn[1] = { ...drawn[1], colour: next.colour === ORANGE ? BLUE : ORANGE };
      const length = next.sound.length / RATE;
      // Draw the longest of the pictures over the same width.
      play(root, [next.sound], [1], (t) => {
        shown = next;
        drawTubes(t);
        draw(t, (length * Math.max(...drawn.map((d) => d.data.length))) / next.data.length);
      });
    });
  if (take.who.length > 1) {
    select(row, "Singer", take.who.map((i) => SINGERS[i]), (i) => {
      hush();
      who = take.who[i];
      drawn = [];
      shown = undefined;
      drawTubes();
      draw();
    });
  }
  take.versions.forEach((name, version) => button(buttons, `▶ ${name}`, hear(version), "play"));
  drawTubes();
  draw();
}

const DEMOS = { tube, source, singers, life, vowels, choir, technique };

for (const root of document.querySelectorAll(".demo")) {
  wasm
    .then(async (w) => {
      await DEMOS[root.dataset.demo](root, w);
      root.dataset.drawn = "true";
    })
    .catch((error) => {
      root.textContent = `This demo could not start: ${error.message}`;
      console.error(error);
    });
}
