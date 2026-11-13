#!/usr/bin/env node
/**
 * Kod Faz C1–C13 — rakip olgunluk %100 (ölçek C).
 */
import { execSync } from "node:child_process";
import { readdirSync } from "node:fs";

execSync("node scripts/verify-competitor-parity-plan.mjs", { stdio: "inherit" });
for (let i = 1; i <= 13; i += 1) {
  const names = readdirSync("scripts").filter(
    (f) =>
      f.startsWith(`verify-c${i}-`) &&
      f.endsWith(".mjs") &&
      !f.includes("deepening-d100"),
  );
  if (names.length !== 1) {
    console.error(`verify-competitor-parity-100: expected one verify-c${i}-*.mjs`);
    process.exit(1);
  }
  execSync(`node scripts/${names[0]}`, { stdio: "inherit" });
}

console.log("verify-competitor-parity-100: ok (C1–C13 ölçek C %100)");
