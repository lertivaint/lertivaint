#!/usr/bin/env node
/**
 * Kod Faz C1–C13 — rakip olgunluk %100 (ölçek C).
 */
import { execSync } from "node:child_process";
import { existsSync, readdirSync } from "node:fs";

execSync("node scripts/verify-competitor-parity-plan.mjs", { stdio: "inherit" });
for (let i = 1; i <= 13; i += 1) {
  const names = readdirSync("scripts").filter((f) => f.startsWith(`verify-c${i}-`) && f.endsWith(".mjs"));
  if (names.length !== 1) {
    console.error(`verify-competitor-parity-100: expected one verify-c${i}-*.mjs`);
    process.exit(1);
  }
  execSync(`node scripts/${names[0]}`, { stdio: "inherit" });
}

if (existsSync("scripts/verify-competitor-deepening-wave-1.mjs")) {
  execSync("node scripts/verify-competitor-deepening-wave-1.mjs", { stdio: "inherit" });
}
if (existsSync("scripts/verify-competitor-deepening-wave-2.mjs")) {
  execSync("node scripts/verify-competitor-deepening-wave-2.mjs", { stdio: "inherit" });
}
if (existsSync("scripts/verify-competitor-deepening-wave-3.mjs")) {
  execSync("node scripts/verify-competitor-deepening-wave-3.mjs", { stdio: "inherit" });
}
if (existsSync("scripts/verify-competitor-deepening-wave-4.mjs")) {
  execSync("node scripts/verify-competitor-deepening-wave-4.mjs", { stdio: "inherit" });
}
if (existsSync("scripts/verify-competitor-deepening-wave-5.mjs")) {
  execSync("node scripts/verify-competitor-deepening-wave-5.mjs", { stdio: "inherit" });
}
if (existsSync("scripts/verify-competitor-deepening-wave-6.mjs")) {
  execSync("node scripts/verify-competitor-deepening-wave-6.mjs", { stdio: "inherit" });
}

console.log("verify-competitor-parity-100: ok (C1–C13 ölçek C + C+ deepening)");
