#!/usr/bin/env node
/** CPF-3R-7 mock — fused Hz + live_frame Rust gate. */
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-osr-compositor-fusion.mjs")], {
  cwd: root,
  stdio: "inherit",
});

const testOut = execFileSync(
  "cargo",
  ["test", "-p", "explorer-desktop", "cpf3_fused_fluidity", "--quiet"],
  { cwd: root, encoding: "utf8" },
);
if (!testOut.includes("test result: ok")) {
  console.error("osr-fluidity-fusion-mock-smoke: FAIL rust test");
  process.exit(1);
}

console.log("osr-fluidity-fusion-mock-smoke: ok");