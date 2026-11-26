#!/usr/bin/env node
/** ADR-470 F5 — Playwright + DefaultHost unit regression. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const spec = path.join(root, "e2e/search-provider-bing.spec.mjs");
const specText = fs.readFileSync(spec, "utf8");
if (!specText.includes("F6.2 EU search choice")) {
  console.error("search-provider-bing.spec.mjs: F6.2 EU choice test missing");
  process.exit(1);
}

if (!fs.existsSync(spec)) {
  console.error(`missing ${spec}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell f53_default_host --quiet", {
  cwd: root,
  stdio: "inherit",
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  runPlaywright = false;
}

if (runPlaywright) {
  try {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  } catch {
    /* optional */
  }
  execSync(
    "npx playwright test e2e/search-provider-bing.spec.mjs --config playwright.config.mjs",
    { cwd: root, stdio: "inherit" },
  );
} else {
  console.warn("verify-search-provider-f5: playwright skipped (smoke unavailable)");
}

console.log("verify-search-provider-f5: ok");