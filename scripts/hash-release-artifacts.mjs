#!/usr/bin/env node
/**
 * Write dist/SHA256SUMS for release binaries.
 */
import { createHash } from "node:crypto";
import { readdirSync, readFileSync, writeFileSync, statSync } from "node:fs";
import path from "node:path";

const dist = process.argv[2] ?? "dist";
const files = readdirSync(dist)
  .filter((f) => !f.startsWith(".") && f !== "SHA256SUMS")
  .filter((f) => {
    try {
      return statSync(path.join(dist, f)).isFile();
    } catch {
      return false;
    }
  })
  .sort();

const lines = [];
for (const name of files) {
  const buf = readFileSync(path.join(dist, name));
  const hash = createHash("sha256").update(buf).digest("hex");
  lines.push(`${hash}  ${name}`);
}

const out = path.join(dist, "SHA256SUMS");
writeFileSync(out, `${lines.join("\n")}\n`);
console.log(`[hash-release] ${out} (${files.length} files)`);
