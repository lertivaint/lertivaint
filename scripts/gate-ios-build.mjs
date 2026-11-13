#!/usr/bin/env node
/**
 * B12 — iOS documented pipeline static gate.
 */
import { existsSync, readFileSync } from "node:fs";

const doc = "docs/mobile/IOS_BUILD_PIPELINE.md";
if (!existsSync(doc)) {
  console.error("gate-ios-build: missing IOS_BUILD_PIPELINE.md");
  process.exit(1);
}
const text = readFileSync(doc, "utf8");
if (!text.includes("LERTIVAINT_IOS_BUILD") || !text.includes("static gate")) {
  console.error("gate-ios-build: pipeline doc incomplete");
  process.exit(1);
}
if (!text.includes("tauri")) {
  console.error("gate-ios-build: pipeline doc missing tauri reference");
  process.exit(1);
}

if (!existsSync("scripts/build-ios-gate.sh")) {
  console.error("gate-ios-build: missing build-ios-gate.sh");
  process.exit(1);
}

console.log("gate-ios-build: ok (documented pipeline)");
