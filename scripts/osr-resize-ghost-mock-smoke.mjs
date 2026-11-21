#!/usr/bin/env node
/** CPF-2R-2 — mock IPC: chain + non-blank (resize/loading ghost politikası). */
import { readFileSync } from "node:fs";
import path from "node:path";
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(path.join(root, "testdata/osr/cpf2-osr-resize-ghost-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-resize-ghost-v1") {
  console.error("osr-resize-ghost-mock-smoke: FAIL contract");
  process.exit(1);
}

try {
  execSync("node scripts/test-bundled-smoke-chain-nav.mjs", {
    cwd: root,
    stdio: "pipe",
    env: {
      ...process.env,
      LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH: "1",
      LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME: "1",
    },
  });
} catch (e) {
  console.error("osr-resize-ghost-mock-smoke: FAIL chain mock");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log(`osr-resize-ghost-mock-smoke: contract=${fixture.contract}`);
console.log("osr-resize-ghost-mock-smoke: ok");