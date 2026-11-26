#!/usr/bin/env node
/** ADR-470 F3 — client vs partner CSV bucket diff (query yok). */
import fs from "node:fs";
import path from "node:path";

const KEY_COLS = [
  "day_utc",
  "provider",
  "surface",
  "revenue_eligible",
  "channel",
  "region_iso",
];

function usage() {
  console.error(
    "usage: compare-bing-reconciliation.mjs --client <csv> --partner <csv>",
  );
  process.exit(2);
}

function parseArgs(argv) {
  const out = { client: null, partner: null };
  for (let i = 2; i < argv.length; i++) {
    if (argv[i] === "--client" && argv[i + 1]) out.client = argv[++i];
    else if (argv[i] === "--partner" && argv[i + 1]) out.partner = argv[++i];
  }
  return out;
}

function parseCsv(text) {
  const lines = text
    .trim()
    .split(/\r?\n/)
    .filter((l) => l.length > 0);
  if (lines.length < 2) return { header: [], rows: [] };
  const header = lines[0].split(",").map((h) => h.trim());
  const rows = lines.slice(1).map((line) => {
    const cols = line.split(",");
    const row = {};
    header.forEach((h, i) => {
      row[h] = (cols[i] ?? "").trim();
    });
    return row;
  });
  return { header, rows };
}

/** Partner kolonlarını Lertivaint şemasına eşle. */
function normalizeRow(row) {
  const get = (...names) => {
    for (const n of names) {
      if (row[n] !== undefined && row[n] !== "") return row[n];
    }
    return "";
  };
  const rev = get("revenue_eligible", "revenue", "paid").toLowerCase();
  const revenue_eligible =
    rev === "true" || rev === "1" || rev === "yes" ? "true" : "false";
  return {
    day_utc: get("day_utc", "date", "day"),
    provider: get("provider", "engine") || "bing",
    surface: get("surface", "placement"),
    revenue_eligible,
    channel: get("channel", "release"),
    region_iso: (get("region_iso", "region", "country") || "XX").toUpperCase(),
    count: Number(get("count", "searches", "qty") || 0),
  };
}

function bucketKey(r) {
  return KEY_COLS.map((k) => r[k]).join("|");
}

function aggregate(rows) {
  const map = new Map();
  for (const raw of rows) {
    const r = normalizeRow(raw);
    if (!r.day_utc) continue;
    const key = bucketKey(r);
    map.set(key, (map.get(key) ?? 0) + (Number.isFinite(r.count) ? r.count : 0));
  }
  return map;
}

const { client, partner } = parseArgs(process.argv);
if (!client || !partner) usage();

const clientText = fs.readFileSync(path.resolve(client), "utf8");
const partnerText = fs.readFileSync(path.resolve(partner), "utf8");
const clientMap = aggregate(parseCsv(clientText).rows);
const partnerMap = aggregate(parseCsv(partnerText).rows);

const allKeys = new Set([...clientMap.keys(), ...partnerMap.keys()]);
let delta = 0;
const mismatches = [];

for (const key of [...allKeys].sort()) {
  const c = clientMap.get(key) ?? 0;
  const p = partnerMap.get(key) ?? 0;
  const d = c - p;
  if (d !== 0) {
    mismatches.push({ key, client: c, partner: p, delta: d });
    delta += Math.abs(d);
  }
}

if (mismatches.length) {
  console.error("mismatches:");
  for (const m of mismatches) {
    console.error(
      `  ${m.key} client=${m.client} partner=${m.partner} delta=${m.delta}`,
    );
  }
  console.error(`total_abs_delta: ${delta}`);
  process.exit(1);
}

console.log("compare-bing-reconciliation: ok (delta: 0)");