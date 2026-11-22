#!/usr/bin/env node
/** CPF-6 — web uyumluluk ürün matrisi + golden live alt küme. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const wave = "0.0.128-cpfshellb2programkapanis-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const goldenGolden = path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json");
const goldenSmoke = path.join(root, "scripts/mac-explorer-golden-url-smoke.sh");
const webCompatRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/web_compat.rs"),
  "utf8",
);

if (!lib.includes('SHELL_WEB_COMPAT_CPF6_CONTRACT: &str = "cpf6-web-compat-v1"')) {
  errors.push("lib.rs: SHELL_WEB_COMPAT_CPF6_CONTRACT missing");
}
if (!lib.includes("shell_web_compat_parity_status")) {
  errors.push("lib.rs: shell_web_compat_parity_status command missing");
}
if (!lib.includes("cpf6-golden-live-urls.json")) {
  errors.push("lib.rs: cpf6 golden live urls embed missing");
}

if (!mainJs.includes('CPF6_WEB_COMPAT_CONTRACT = "cpf6-web-compat-v1"')) {
  errors.push("main.js: CPF6_WEB_COMPAT_CONTRACT missing");
}
if (!mainJs.includes("shell_web_compat_parity_status")) {
  errors.push("main.js: bootstrap web compat parity missing");
}

if (!fs.existsSync(goldenGolden)) {
  errors.push("testdata/web-compat/cpf6-golden-live-urls.json missing");
}
if (!fs.existsSync(goldenSmoke)) {
  errors.push("mac-explorer-golden-url-smoke.sh missing");
} else {
  const sh = fs.readFileSync(goldenSmoke, "utf8");
  if (!sh.includes("cpf6-golden-live-urls.json")) {
    errors.push("golden-url-smoke must read cpf6-golden-live-urls.json");
  }
}

if (!webCompatRs.includes("CPF6_GOLDEN_LIVE_TARGET")) {
  errors.push("web_compat.rs: CPF6_GOLDEN_LIVE_TARGET missing");
}
if (!webCompatRs.includes("distinct_fixture_categories")) {
  errors.push("web_compat.rs: distinct_fixture_categories missing");
}

const wcDoc = path.join(root, "docs/WEB_COMPAT_COMPETITOR_PARITY.md");
if (!fs.existsSync(wcDoc)) {
  errors.push("docs/WEB_COMPAT_COMPETITOR_PARITY.md missing");
} else if (!fs.readFileSync(wcDoc, "utf8").includes("CPF-6")) {
  errors.push("WEB_COMPAT_COMPETITOR_PARITY.md: CPF-6 note missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf6-web-compat-field-100-plan.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-wc2-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-wc3-wpt-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-wc4-golden-fifty-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-wc5-breakage-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-c9-web-compat-competitor.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf6-web-compat-r0-baseline.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-r1-macos-ui.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-r2-golden-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-r3-wpt-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-r4-golden-fifty-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-r5-breakage-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-r6-program-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf6-web-compat-wc6-field-100-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
console.log("verify-cpf6-web-compat: ok");