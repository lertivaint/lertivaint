#!/usr/bin/env node
import fs from "node:fs";
import path from "node:path";

const root = process.cwd();
const localesDir = path.join(root, "apps/explorer-desktop/ui/locales");

function keysFromFtl(file) {
  const text = fs.readFileSync(file, "utf8");
  const keys = new Set();
  for (const line of text.split(/\r?\n/)) {
    const m = line.match(/^([a-z0-9-]+)\s*=/i);
    if (m) keys.add(m[1]);
  }
  return keys;
}

const tr = path.join(localesDir, "tr.ftl");
const en = path.join(localesDir, "en.ftl");
if (!fs.existsSync(tr) || !fs.existsSync(en)) {
  console.error("verify-i18n: missing tr.ftl or en.ftl");
  process.exit(1);
}

const trKeys = keysFromFtl(tr);
const enKeys = keysFromFtl(en);
const missingEn = [...trKeys].filter((k) => !enKeys.has(k));
const missingTr = [...enKeys].filter((k) => !trKeys.has(k));
if (missingEn.length || missingTr.length) {
  if (missingEn.length) console.error("verify-i18n: en missing:", missingEn.join(", "));
  if (missingTr.length) console.error("verify-i18n: tr missing:", missingTr.join(", "));
  process.exit(1);
}

console.log(`verify-i18n: ok (${trKeys.size} keys)`);
