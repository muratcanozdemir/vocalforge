// Opens every demo of the built book in headless Chrome, presses every play button and listens.
// No packages to install. With SHOTS=DIR it also leaves a picture of each page there.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, normalize } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const book = fileURLToPath(new URL("../book", import.meta.url));
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };
const server = createServer((request, response) => {
  const path = join(book, normalize(decodeURIComponent(new URL(request.url, "http://x").pathname)));
  try {
    const body = readFileSync(path);
    response.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
    response.end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));

const profile = mkdtempSync(join(tmpdir(), "vocalforge-chrome-"));
const chrome = spawn(
  process.env.CHROME ?? "google-chrome",
  ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--mute-audio",
    "--no-first-run", "--window-size=1200,2000", "about:blank"],
  // Its own process group, so that its helper processes can be stopped with it.
  { stdio: "ignore", detached: true },
);
const exited = new Promise((done) => chrome.on("exit", done));

async function until(what, check, timeout = 30000) {
  const end = Date.now() + timeout;
  while (Date.now() < end) {
    const value = await check();
    if (value) return value;
    await sleep(100);
  }
  throw new Error(`timed out waiting for ${what}`);
}

let socket;
let report = async () => {};
try {
  const portFile = join(profile, "DevToolsActivePort");
  const port = await until("Chrome", () => existsSync(portFile) && readFileSync(portFile, "utf8").split("\n")[0]);
  const target = await until("a tab", async () =>
    (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === "page"),
  );
  socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done, fail) => Object.assign(socket, { onopen: done, onerror: fail }));

  let id = 0;
  const pending = new Map();
  const errors = [];
  const requested = [];
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) pending.get(message.id)(message);
    else if (message.method === "Network.requestWillBeSent") requested.push(message.params.request.url);
    else if (message.method === "Runtime.exceptionThrown") errors.push(message.params.exceptionDetails);
    else if (message.method === "Runtime.consoleAPICalled" && message.params.type === "error")
      errors.push(message.params.args);
  };
  const call = async (method, params = {}) => {
    const reply = await new Promise((done) => {
      pending.set(++id, done);
      socket.send(JSON.stringify({ id, method, params }));
    });
    assert(!reply.error, `${method}: ${reply.error?.message}`);
    return reply.result;
  };
  const run = async (expression) =>
    (await call("Runtime.evaluate", { expression, returnByValue: true, userGesture: true })).result.value;
  const key = (type, letter) =>
    call("Input.dispatchKeyEvent", { type, key: letter, code: `Key${letter.toUpperCase()}` });
  await call("Runtime.enable");
  await call("Network.enable");
  // What the page was showing, for when a wait times out.
  report = async () => {
    console.error(await run(`[...document.querySelectorAll(".demo")].map((s) => s.innerText.slice(0, 200))`));
    console.error(JSON.stringify(errors).slice(0, 2000));
  };

  const summary = readFileSync(new URL("../doc/SUMMARY.md", import.meta.url), "utf8");
  const pages = [...summary.matchAll(/\]\((.+?)\.md\)/g)].map((m) => m[1].replace(/^introduction$/, "index"));
  for (const page of pages) {
    await call("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/${page}.html` });
    await until(page, () => run(`document.readyState === "complete" && location.pathname === "/${page}.html"`));
    const demos = `document.querySelectorAll(".demo")`;
    await until(`the demos on ${page}`, () => run(`${demos}.length && [...${demos}].every((d) => d.dataset.drawn === "true")`), 60000);
    const count = await run(`${demos}.length`);
    for (let d = 0; d < count; d++) {
      const root = `document.querySelectorAll(".demo")[${d}]`;
      const listen = async (what) => {
        const peak = await until(`sound from ${what} on ${page}`, () => run(`Number(${root}.dataset.peak) > 0.02 && Number(${root}.dataset.peak)`), 60000);
        assert(peak <= 1.0001, `${page}: ${what} is louder than full scale: ${peak}`);
        console.log(`${page}: ${what}: peak ${peak.toFixed(2)}`);
        await run(`${root}.dataset.peak = 0`);
        // One sound at a time, so no more than one meter: those of stopped sounds must be gone.
        const meters = await run(`Number(document.body.dataset.meters)`);
        assert(meters <= 1, `${page}: ${meters} meters are still running after ${what}`);
      };
      const names = await run(`[...${root}.querySelectorAll("button.play")].map((b) => b.textContent)`);
      assert(names.length, `${page} has nothing to play`);
      for (const [i, name] of names.entries()) {
        const b = `${root}.querySelectorAll("button.play")[${i}]`;
        await run(`${b}.click()`);
        if (name.includes("Start sound")) {
          await until("the tube to start", () => run(`${root}.dataset.ready === "true"`));
          const key = (type) => call("Input.dispatchKeyEvent", { type, key: "a", code: "KeyA" });
          await key("keyDown");
          await listen(name);
          await key("keyUp");
        } else {
          // The sound is computed away from the page: wait for it, then forget what the one before
          // it was heard at meanwhile.
          await until(`${name} on ${page} to be computed`, () => run(`!${b}.disabled && (${root}.dataset.peak = 0, true)`), 60000);
          await listen(name);
        }
      }
    }
    // Every picture has something in it.
    const blank = await run(`[...document.querySelectorAll(".demo canvas")].filter((c) =>
      !c.getContext("2d").getImageData(0, 0, c.width, c.height).data.some((v, i) => i % 4 === 3 && v)).length`);
    assert.equal(blank, 0, `${page} has blank pictures`);
    if (process.env.SHOTS) {
      const { data } = await call("Page.captureScreenshot", { captureBeyondViewport: true });
      writeFileSync(join(process.env.SHOTS, `${page}.png`), Buffer.from(data, "base64"));
    }
  }
  // Every file of ours must carry a version, or a browser may pair it with an older one.
  const stale = requested.filter((url) => /\/demo\/[^?]+$/.test(url));
  assert.deepEqual([...new Set(stale)], [], "fetched without a version");
  assert.equal(errors.length, 0, JSON.stringify(errors));
} catch (error) {
  if (socket?.readyState === 1) await report();
  throw error;
} finally {
  socket?.close();
  process.kill(-chrome.pid);
  await exited;
  // Helpers outlive the main process for a moment, and write to the profile while they do.
  await until("Chrome's helpers to stop", () => {
    try {
      process.kill(-chrome.pid, 0);
      return false;
    } catch {
      return true;
    }
  });
  server.close();
  rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
