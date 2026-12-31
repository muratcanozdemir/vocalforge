// GitHub Pages lets a browser reuse a file for ten minutes, so after a deploy a new page could run
// an old script. Every address of our files gets the hash of their contents, so it changes with them.
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, writeFileSync } from "node:fs";

const book = new URL("../book/", import.meta.url);
const hash = createHash("sha256");
for (const name of readdirSync(new URL("demo/", book)).sort()) hash.update(readFileSync(new URL(`demo/${name}`, book)));
const version = hash.digest("hex").slice(0, 12);

let count = 0;
for (const name of readdirSync(book).filter((n) => n.endsWith(".html"))) {
  const path = new URL(name, book);
  const html = readFileSync(path, "utf8");
  const stamped = html.replace(/(src|href)="demo\/(demo\.(?:js|css))"/g, (_, attribute, file) => {
    count++;
    return `${attribute}="demo/${file}?v=${version}"`;
  });
  if (stamped !== html) writeFileSync(path, stamped);
}
if (!count) throw new Error("no page refers to the demo files");
console.log(`Stamped ${count} references with version ${version}.`);
