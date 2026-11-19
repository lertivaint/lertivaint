#!/usr/bin/env node
/**
 * main.js must parse as ESM (WKWebView dies on SyntaxError — e.g. duplicate const in scope).
 */
import { execFileSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { join, dirname } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const mainJs = join(root, "apps/explorer-desktop/ui/main.js");

const probe = `
import { pathToFileURL } from "node:url";
const url = pathToFileURL(${JSON.stringify(mainJs)}).href;
try {
  await import(url);
} catch (e) {
  const msg = String(e?.message || e);
  if (e instanceof SyntaxError || /already been declared/i.test(msg)) {
    console.error("verify-explorer-main-js-syntax:", msg);
    process.exit(1);
  }
  if (msg.includes("document is not defined")) {
    process.exit(0);
  }
  console.error("verify-explorer-main-js-syntax: unexpected", msg);
  process.exit(1);
}
`;

try {
  execFileSync("node", ["--input-type=module", "-e", probe], { stdio: "pipe" });
} catch (e) {
  const err = e.stderr?.toString() || e.stdout?.toString() || String(e);
  console.error("verify-explorer-main-js-syntax: loader failed");
  console.error(err);
  process.exit(1);
}

console.log("verify-explorer-main-js-syntax: ok");