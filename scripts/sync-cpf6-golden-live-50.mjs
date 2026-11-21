#!/usr/bin/env node
/**
 * CPF-6R-4 — fixtures.json public https → cpf6-golden-live-urls.json (tam 50).
 * Idempotent: aynı seçim sırası.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const target = 50;
const fixturesPath = path.join(root, "testdata/web-compat/fixtures.json");
const outPath = path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json");

const fixtures = JSON.parse(fs.readFileSync(fixturesPath, "utf8"));
const seen = new Set();
const urls = [];
const anchors = [
  "https://example.com/",
  "https://www.google.com/",
  "https://lertivault.xyz/",
];
for (const u of anchors) {
  if (!seen.has(u)) {
    seen.add(u);
    urls.push(u);
  }
}
for (const f of fixtures) {
  if (urls.length >= target) break;
  if (f.tier !== "public") continue;
  const u = f.url?.trim();
  if (!u?.startsWith("https://")) continue;
  if (seen.has(u)) continue;
  seen.add(u);
  urls.push(u);
}

if (urls.length < target) {
  console.error(`sync-cpf6-golden-live-50: need ${target} urls, got ${urls.length}`);
  process.exit(1);
}

const payload = {
  comment:
    "CPF-6R-4 golden canlı 50; sync-cpf6-golden-live-50.mjs ile fixtures.json kaynaklı",
  urls: urls.slice(0, target),
};
fs.writeFileSync(outPath, `${JSON.stringify(payload, null, 2)}\n`);
console.log(`sync-cpf6-golden-live-50: wrote ${payload.urls.length} urls → ${outPath}`);