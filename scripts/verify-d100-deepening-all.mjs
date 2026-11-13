#!/usr/bin/env node
/**
 * Ölçek D %100 — tüm boyut derinleştirme (secret yok, recursion yok).
 */
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";

const order = [
  "verify-c1-deepening-d100.mjs",
  "verify-c2-deepening-d100.mjs",
  "verify-c3-deepening-d100.mjs",
  "verify-c4-deepening-d100.mjs",
  "verify-c5-deepening-d100.mjs",
  "verify-c6-deepening-d100.mjs",
  "verify-c7-deepening-d100.mjs",
  "verify-c8-deepening-d100.mjs",
  "verify-c9-deepening-d100.mjs",
  "verify-c10-deepening-d100.mjs",
  "verify-c11-deepening-d100.mjs",
  "verify-c12-deepening-d100.mjs",
  "verify-c13-deepening-d100.mjs",
];

for (const name of order) {
  const path = `scripts/${name}`;
  if (!existsSync(path)) {
    console.error(`verify-d100-deepening-all: missing ${path}`);
    process.exit(1);
  }
  execSync(`node ${path}`, { stdio: "inherit" });
}

console.log("verify-d100-deepening-all: ok (C1–C13 ölçek D %100)");
