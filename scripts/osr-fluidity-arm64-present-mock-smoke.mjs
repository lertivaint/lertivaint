#!/usr/bin/env node
/** CPF-3R-3 mock smoke — compositor present Hz IPC + Rust unit gate. */
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { execFileSync } from "node:child_process";
import { runExplorerDesktopTestOrSkip } from "./lib/explorer-desktop-cargo-probe.mjs";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf3-fluidity-arm64-present-fixture.json"), "utf8"),
);

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-arm64-present.mjs")], {
  cwd: root,
  stdio: "inherit",
});

runExplorerDesktopTestOrSkip(
  "osr-fluidity-arm64-present-mock-smoke",
  "cpf3_arm64_compositor",
  root,
);

console.log(`osr-fluidity-arm64-present-mock-smoke: contract=${fixture.contract}`);
console.log(`arm64_min_hz=${fixture.arm64_min_hz}`);
console.log("osr-fluidity-arm64-present-mock-smoke: ok");