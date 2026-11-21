#!/usr/bin/env node
/** CPF-1R-7 — uzun oturum kontratı (CI: 50×4 simülasyon). */
import { readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { execSync } from "node:child_process";
import path from "node:path";
import { tmpdir } from "node:os";
import { fileURLToPath } from "node:url";
import { cpf1MotorHelperBudgetOk } from "./bundled-smoke-chain-nav-from-out.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(
    path.join(root, "testdata/cef/cpf1-motor-long-session-fixture.json"),
    "utf8",
  ),
);

if (fixture.contract !== "cpf1-motor-long-session-v1") {
  console.error("cef-motor-long-session-smoke: FAIL contract");
  process.exit(1);
}

try {
  execSync("node scripts/cef-motor-memory-soak-smoke.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("cef-motor-long-session-smoke: FAIL — memory soak");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

const golden = JSON.parse(
  readFileSync(
    path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json"),
    "utf8",
  ),
);
const urls = golden.urls || [];
if (urls.length < fixture.golden_per_round) {
  console.error("cef-motor-long-session-smoke: FAIL golden URL count");
  process.exit(1);
}

const rounds = fixture.golden_rounds_default;
let combined = "";
for (let r = 0; r < rounds; r += 1) {
  for (const _url of urls) {
    combined += `nav round ${r}\nSMOKE_META helper_count=${Math.min(r, 2)} paint_tick=ok\n`;
  }
}
if (!cpf1MotorHelperBudgetOk(combined, { baseline: 0, maxDelta: 2 })) {
  console.error("cef-motor-long-session-smoke: FAIL helper budget simulation");
  process.exit(1);
}

const stampDir = mkdtempSync(path.join(tmpdir(), "cpf1-long-session-"));
const stampPath = path.join(stampDir, fixture.stamp_basename);
const stamp = {
  contract: fixture.contract,
  nav_count: urls.length * rounds,
  rounds,
  recorded_at: new Date().toISOString(),
  mode: "ci-simulation",
};
writeFileSync(stampPath, `${JSON.stringify(stamp)}\n`, "utf8");

console.log(`cef-motor-long-session-smoke: ok (stamp sample ${stampPath})`);