#!/usr/bin/env node
/** CPF-6 program R2 — golden field URL alt küme sözleşmesi (CI-safe probe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-r2-golden-field-v1";
const goldenPath = path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json");
const raw = JSON.parse(fs.readFileSync(goldenPath, "utf8"));
const urls = raw.urls;
if (!Array.isArray(urls) || urls.length < 3) {
  console.error("cpf6-golden-field-probe: fixture URL listesi yetersiz");
  process.exit(1);
}
const limit = Number(process.env.CPF6_GOLDEN_FIELD_URL_LIMIT || "3");
const url_limit = Math.min(Math.max(1, limit), urls.length);
const anchors = ["example.com", "www.google.com"];
const anchorHits = anchors.filter((host) => urls.some((u) => u.includes(host)));
if (anchorHits.length < 2) {
  console.error("cpf6-golden-field-probe: anchor hosts eksik");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    url_limit,
    fixture_url_count: urls.length,
    anchor_hosts_present: anchorHits,
  }),
);