#!/usr/bin/env node
/**
 * CPF-5 program R3 — iki farklı origin (multi-tab SMOKE_META veya kayıt JSON).
 */
import { readFileSync } from "node:fs";

const input = process.argv[2];
const minSlots = Number(process.env.CPF5_MIN_ACTIVE_SITE_SLOTS ?? 2);
if (!input) {
  console.error("usage: cpf5-sandbox-r3-multi-tab-assert.mjs <log-or-json-path>");
  process.exit(2);
}

const text = readFileSync(input, "utf8");

function hostFromUrl(raw) {
  try {
    return new URL(String(raw).trim()).hostname.toLowerCase();
  } catch {
    return "";
  }
}

let tab1 = "";
let tab2 = "";
const meta = text.match(/tab1_url=(\S+)\s+tab2_url=(\S+)/);
if (meta) {
  tab1 = meta[1];
  tab2 = meta[2];
} else {
  try {
    const record = JSON.parse(text);
    tab1 = record.tab1_url ?? record.origins?.[0] ?? "";
    tab2 = record.tab2_url ?? record.origins?.[1] ?? "";
  } catch {
  }
}

const h1 = hostFromUrl(tab1);
const h2 = hostFromUrl(tab2);
if (!h1 || !h2) {
  console.error("cpf5-sandbox-r3-multi-tab-assert: FAIL missing tab URLs");
  process.exit(1);
}
if (h1 === h2) {
  console.error(`cpf5-sandbox-r3-multi-tab-assert: FAIL same origin (${h1})`);
  process.exit(1);
}

const slotMatch = text.match(/active_site_slots["\s:=]+(\d+)/);
const slots = slotMatch ? Number(slotMatch[1]) : 0;
if (slots > 0 && slots < minSlots) {
  console.error(
    `cpf5-sandbox-r3-multi-tab-assert: FAIL active_site_slots=${slots} < ${minSlots}`,
  );
  process.exit(1);
}

process.stdout.write(
  `cpf5-sandbox-r3-multi-tab-assert: ok origins=${h1}|${h2} min_slots=${minSlots}\n`,
);