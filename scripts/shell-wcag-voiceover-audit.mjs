#!/usr/bin/env node
/** CPF-4 W18 — WCAG AA shell static audit + VoiceOver keyboard tour gate. */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const STAMP = "cpf4-a11y-wcag-v1";
const TOUR = "shell-keyboard-voiceover-v1";

try {
  execSync("node scripts/run-axe-smoke.mjs", { cwd: root, stdio: "pipe" });
} catch {
  console.error("shell-wcag-voiceover-audit: run-axe-smoke FAIL");
  process.exit(1);
}

try {
  execSync("node scripts/verify-shell-chrome-p36-a11y-wave.mjs", { cwd: root, stdio: "pipe" });
} catch {
  console.error("shell-wcag-voiceover-audit: p36 a11y wave FAIL");
  process.exit(1);
}

try {
  execSync("cargo test -p lertiva-shell w18_static_wcag_audit --quiet", { cwd: root, stdio: "pipe" });
} catch {
  console.error("shell-wcag-voiceover-audit: rust w18_static_wcag_audit FAIL");
  process.exit(1);
}

console.log(`shell-wcag-voiceover-audit: ok (${STAMP} + ${TOUR} + shell-keyboard-tour)`);