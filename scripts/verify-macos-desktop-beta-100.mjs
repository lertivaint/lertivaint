#!/usr/bin/env node
/**
 * macOS masaüstü beta — kod kapıları Dβ2–Dβ7 (manuel Mac denemesi gerekmez).
 */
import { execSync } from "node:child_process";

const phases = [
  ["Dβ2", "scripts/verify-macos-desktop-beta-dbeta2.mjs"],
  ["Dβ3", "scripts/verify-macos-desktop-beta-dbeta3.mjs"],
  ["Dβ4", "scripts/verify-macos-desktop-beta-dbeta4.mjs"],
  ["Dβ5", "scripts/verify-macos-desktop-beta-dbeta5.mjs"],
  ["Dβ6", "scripts/verify-macos-desktop-beta-dbeta6.mjs"],
  ["Dβ7", "scripts/verify-macos-desktop-beta-dbeta7.mjs"],
];

let ok = 0;
for (const [label, script] of phases) {
  execSync(`node ${script}`, { stdio: "inherit" });
  ok += 1;
}

const pct = Math.round((ok / phases.length) * 100);
console.log(
  `verify-macos-desktop-beta-100: ok (${ok}/${phases.length} kod fazı — hedef %100 = ${pct}%)`
);
