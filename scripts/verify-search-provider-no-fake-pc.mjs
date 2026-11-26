#!/usr/bin/env node
/** ADR-470 F2b.4 — repoda sabit Bing partner PC yasak (secret CI/runtime). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const allowPaths = new Set([
  path.join(root, "crates/lertiva-shell/src/search_provider.rs"),
  path.join(root, "scripts/verify-search-provider-no-fake-pc.mjs"),
  path.join(root, "docs/adr/470-search-provider-bing-pipeline.md"),
  path.join(root, "docs/plan/search-provider-bing-implementation-phases.md"),
  path.join(root, "docs/DEPLOY.md"),
]);

/** Hardcoded partner query tokens (not FORM=). */
const hardPcRe = /[&?]PC=([A-Z0-9]{6,})/g;

function walk(dir, out = []) {
  for (const ent of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, ent.name);
    if (ent.isDirectory()) {
      if (ent.name === "node_modules" || ent.name === "target" || ent.name === ".git") {
        continue;
      }
      walk(p, out);
    } else {
      out.push(p);
    }
  }
  return out;
}

for (const file of walk(root)) {
  if (
    !/\.(rs|js|mjs|ts|tsx|html|md|json|sh|ftl|css)$/i.test(file)
  ) {
    continue;
  }
  if (allowPaths.has(file)) continue;
  const text = fs.readFileSync(file, "utf8");
  for (const match of text.matchAll(hardPcRe)) {
  const token = match[1];
    if (token === "TESTPC" || token.startsWith("LERTIVAINT")) continue;
    errors.push(`${path.relative(root, file)}: suspicious hardcoded PC=${token}`);
  }
  if (
    /LERTIVAINT_BING_PC\s*=\s*[^\s#\n]{4,}/.test(text) &&
    !file.endsWith(".example")
  ) {
    errors.push(`${path.relative(root, file)}: literal LERTIVAINT_BING_PC assignment`);
  }
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

console.log("verify-search-provider-no-fake-pc: ok");