#!/usr/bin/env node
/** ADR-470 F4 prep — runbook + cap env + live disclosure (partner GATE öncesi). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const required = [
  "docs/runbooks/bing-revenue-go-live.md",
  "docs/runbooks/bing-github-actions-secrets.md",
  "docs/DEPLOY.md",
  "crates/lertiva-shell/src/search_provider.rs",
  "apps/explorer-desktop/ui/shell-chrome.js",
  "apps/explorer-desktop/ui/locales/tr.ftl",
  "apps/explorer-desktop/ui/locales/en.ftl",
];

for (const rel of required) {
  const p = path.join(root, rel);
  if (!fs.existsSync(p)) {
    console.error(`missing ${rel}`);
    process.exit(1);
  }
}

const provider = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/search_provider.rs"),
  "utf8",
);
if (!provider.includes("ENV_SEARCH_DISPATCH_DAILY_CAP")) {
  console.error("search_provider.rs: daily cap env missing");
  process.exit(1);
}

const deploy = fs.readFileSync(path.join(root, "docs/DEPLOY.md"), "utf8");
if (!deploy.includes("LERTIVAINT_BING_PC")) {
  console.error("DEPLOY.md: Bing PC secret missing");
  process.exit(1);
}

const ghaSecrets = fs.readFileSync(
  path.join(root, "docs/runbooks/bing-github-actions-secrets.md"),
  "utf8",
);
if (!ghaSecrets.includes("LERTIVAINT_BING_PC")) {
  console.error("bing-github-actions-secrets.md: incomplete");
  process.exit(1);
}

const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!chrome.includes("shell-settings-search-revenue-disclosure-live")) {
  console.error("shell-chrome.js: live disclosure missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell f45_revenue_cap --quiet", {
  cwd: root,
  stdio: "inherit",
});

console.log("verify-search-provider-f4-prep: ok");