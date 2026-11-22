#!/usr/bin/env node
/** CPF-6 program R4 — golden 50 katalog saha sözleşmesi (CI-safe probe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-r4-golden-fifty-field-v1";
const goldenPath = path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json");
const goldenLiveTarget = 50;
const raw = JSON.parse(fs.readFileSync(goldenPath, "utf8"));
const urls = raw.urls;
if (!Array.isArray(urls) || urls.length !== goldenLiveTarget) {
  console.error(
    `cpf6-golden-fifty-field-probe: katalog ${goldenLiveTarget} URL olmalı (got ${urls?.length ?? 0})`,
  );
  process.exit(1);
}
const fullMatrix =
  process.env.CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT === "1" ||
  process.env.CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT === "true";
const limit = fullMatrix
  ? goldenLiveTarget
  : Number(process.env.CPF6_GOLDEN_FIFTY_FIELD_URL_LIMIT || "10");
const url_limit = Math.min(Math.max(1, limit), urls.length);
const anchors = ["example.com", "www.google.com", "lertivault.xyz"];
const anchorHits = anchors.filter((host) => urls.some((u) => u.includes(host)));
if (anchorHits.length < 3) {
  console.error("cpf6-golden-fifty-field-probe: anchor hosts eksik");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    golden_live_target: goldenLiveTarget,
    golden_live_url_count: urls.length,
    url_limit,
    anchor_hosts_present: anchorHits,
  }),
);