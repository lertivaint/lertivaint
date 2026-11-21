#!/usr/bin/env node
/** CPF-3R-5 — SPA scroll golden mock (CI). */
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-intel-felt-tier.mjs")], {
  stdio: "inherit",
  cwd: root,
});
execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-spa-scroll-golden.mjs")], {
  stdio: "inherit",
  cwd: root,
});

if (process.platform === "darwin") {
  execFileSync(
    "cargo",
    ["test", "-p", "explorer-desktop", "cpf3_intel_felt_tier", "--quiet"],
    { stdio: "inherit", cwd: root },
  );
} else {
  execFileSync("cargo", ["test", "-p", "lertiva-core", "osr_fluidity_intel", "--quiet"], {
    stdio: "inherit",
    cwd: root,
  });
}

console.log("osr-fluidity-spa-scroll-golden-mock-smoke: ok");