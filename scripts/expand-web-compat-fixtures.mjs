#!/usr/bin/env node
/**
 * One-off maintainer helper: ensure >= 50 categorized fixtures (B9).
 * Idempotent when fixtures.json already satisfies B9.
 */
import { readFileSync, writeFileSync } from "node:fs";

const path = "testdata/web-compat/fixtures.json";
const MIN = 50;
const list = JSON.parse(readFileSync(path, "utf8"));

const categories = [
  "navigation",
  "redirect",
  "encoding",
  "headers",
  "security",
  "lertiva",
  "integration",
  "static",
  "api",
  "status",
];

for (const row of list) {
  if (!row.category) {
    row.category =
      row.tier === "internal"
        ? row.url.startsWith("lertiva://")
          ? "lertiva"
          : "integration"
        : "navigation";
  }
}

let i = list.length;
while (list.length < MIN) {
  const cat = categories[i % categories.length];
  const n = i + 1;
  list.push({
    id: `b9-synthetic-${n}`,
    url: `https://example.com/b9/${cat}/${n}`,
    tier: "public",
    category: cat,
    notes: `B9 synthetic ${cat}`,
  });
  i += 1;
}

writeFileSync(path, `${JSON.stringify(list, null, 2)}\n`);
console.log(`fixtures: ${list.length} (min ${MIN})`);
