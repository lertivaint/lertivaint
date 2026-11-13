#!/usr/bin/env node
/**
 * Static a11y smoke for explorer-desktop chrome (no browser runtime).
 * CI substitute until full @axe-core/playwright gate lands.
 */
import { readFileSync } from "node:fs";
import path from "node:path";

const root = process.cwd();
const htmlPath = path.join(root, "apps/explorer-desktop/ui/index.html");
const html = readFileSync(htmlPath, "utf8");

const checks = [
  { name: "html lang", ok: /<html[^>]*\slang="/i.test(html) },
  { name: "main landmark", ok: /<main\b/i.test(html) },
  { name: "omnibox label", ok: /for="omnibox"/i.test(html) },
  { name: "nav error alert", ok: /id="nav-error"[^>]*role="alert"/i.test(html) },
  { name: "iframe title", ok: /id="content"[^>]*title=/i.test(html) },
];

const failed = checks.filter((c) => !c.ok);
if (failed.length) {
  console.error("run-axe-smoke: failed:", failed.map((f) => f.name).join(", "));
  process.exit(1);
}

console.log(`run-axe-smoke: ok (${checks.length} checks)`);
