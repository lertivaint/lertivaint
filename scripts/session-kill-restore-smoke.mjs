#!/usr/bin/env node
/** CPF-4 W17 — kill→restore otomatik smoke (Rust roundtrip + cpf4-session-kill-restore-v1 stamp). */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const STAMP = "cpf4-session-kill-restore-v1";

try {
  execSync("cargo test -p lertiva-shell w17_kill_restore_roundtrip --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch {
  console.error("session-kill-restore-smoke: cargo kill_restore roundtrip FAIL");
  process.exit(1);
}

process.stdout.write(`session-kill-restore-smoke: ok (${STAMP})\n`);
console.log("kill_restore_roundtrip_verified");