#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { shrinkOsrBase64InText } from "./bundled-smoke-chain-nav-from-out.mjs";

const path = process.argv[2];
const required = process.argv[3] || "ok";
if (!path) {
  process.exit(2);
}
const text = shrinkOsrBase64InText(readFileSync(path, "utf8"));
if (!text.includes(`paint_tick=${required}`) && !text.includes('"paint_tick_hz_estimate"')) {
  const tickOk = /paint_tick=(ok|skip)/.test(text);
  if (required === "ok" && !tickOk) {
    process.exit(1);
  }
}
if (required === "ok" && !/paint_tick=ok/.test(text)) {
  process.exit(1);
}
process.exit(0);