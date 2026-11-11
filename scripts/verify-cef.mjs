#!/usr/bin/env node
import { existsSync } from "node:fs";
import path from "node:path";

const root = process.env.LERTIVAINT_CEF_ROOT
  ? path.resolve(process.env.LERTIVAINT_CEF_ROOT)
  : path.resolve("third_party/cef");

const markers = ["RELEASES", "libcef.so", "libcef.dll", "Chromium Embedded Framework"];

const hit = markers.find((m) => existsSync(path.join(root, m)));

if (hit) {
  console.log(`[cef] OK — found ${hit} under ${root}`);
  process.exit(0);
}

if (process.env.LERTIVAINT_CEF_OPTIONAL === "1") {
  console.warn(`[cef] optional — not installed (${root})`);
  process.exit(0);
}

console.error(`[cef] not found under ${root}`);
console.error("[cef] See third_party/cef/README.md and third_party/README.md");
process.exit(1);
