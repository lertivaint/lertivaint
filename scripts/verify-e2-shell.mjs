#!/usr/bin/env node
import { execSync } from "node:child_process";
import { readFileSync } from "node:fs";
import path from "node:path";

const root = process.cwd();

execSync("cargo test -p lertiva-shell -- --test-threads=1", {
  stdio: "inherit",
  cwd: root,
});

const html = readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8"
);
const required = [
  'id="omnibox"',
  'role="tablist"',
  "skip-link",
  'id="nav-error"',
  'id="refresh-tab"',
];
for (const needle of required) {
  if (!html.includes(needle)) {
    console.error(`verify-e2-shell: missing in index.html: ${needle}`);
    process.exit(1);
  }
}

const css = readFileSync(
  path.join(root, "apps/explorer-desktop/ui/styles.css"),
  "utf8"
);
if (!css.includes(":focus-visible")) {
  console.error("verify-e2-shell: styles.css must define :focus-visible");
  process.exit(1);
}

execSync("node scripts/run-axe-smoke.mjs", { stdio: "inherit", cwd: root });
console.log("verify-e2-shell: ok");
