#!/usr/bin/env node
/** CPF-2 OSR %100 — R-0 P100 parity sign-off kilidi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r0.mjs")) {
  console.error("verify-cpf2-osr-100-r0: CPF2_OSR_GPU_100.md missing r0");
  process.exit(1);
}

execSync("node scripts/verify-osr-p100-parity-signoff.mjs", { cwd: root, stdio: "inherit" });
console.log("verify-cpf2-osr-100-r0: ok");