#!/usr/bin/env node
/** CPF-3R-7 mock — fused Hz + live_frame Rust gate. */
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { runExplorerDesktopTestOrSkip } from "./lib/explorer-desktop-cargo-probe.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-osr-compositor-fusion.mjs")], {
  cwd: root,
  stdio: "inherit",
});

runExplorerDesktopTestOrSkip(
  "osr-fluidity-fusion-mock-smoke",
  "cpf3_fused_fluidity",
  root,
);

console.log("osr-fluidity-fusion-mock-smoke: ok");