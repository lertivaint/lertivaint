#!/usr/bin/env node
import { readFileSync } from "node:fs";
import path from "node:path";

const root = process.cwd();
const analysisPath = path.join(root, "docs/COMPETITIVE_ANALYSIS.md");
const programPath = path.join(root, "docs/MATURITY_PROGRAM_100.md");

const analysis = readFileSync(analysisPath, "utf8");
const program = readFileSync(programPath, "utf8");

const expectedRows = [
  { epic: "E1", needle: "Rust çekirdek" },
  { epic: "E2", needle: "Kabuk" },
  { epic: "E3", needle: "Gerçek motor" },
  { epic: "E4", needle: "Süreç izolasyonu" },
  { epic: "E5", needle: "OSR → GPU" },
  { epic: "E6", needle: "Lertiva Zip" },
  { epic: "E7", needle: "Dağıtım" },
  { epic: "E8", needle: "Güvenlik SDL" },
  { epic: "E9", needle: "Web uyumluluğu (CEF" },
  { epic: "E10", needle: "Uzantılar" },
  { epic: "E11", needle: "DevTools" },
  { epic: "E12", needle: "Mobil tarayıcı" },
  { epic: "E13", needle: "Sync / hesap" },
];

let matched = 0;
for (const row of expectedRows) {
  const line = analysis
    .split("\n")
    .find(
      (l) =>
        l.startsWith("|") && l.includes(row.needle) && l.includes(`| ${row.epic} `)
    );
  if (!line) {
    console.error(
      `verify-maturity-matrix-100: missing matrix row containing "${row.needle}"`
    );
    process.exit(1);
  }
  if (!line.includes("**100%**")) {
    console.error(
      `verify-maturity-matrix-100: "${row.needle}" must show **100%** program (A) column`
    );
    process.exit(1);
  }
  if (!line.includes(row.epic)) {
    console.error(
      `verify-maturity-matrix-100: row "${row.needle}" must reference ${row.epic}`
    );
    process.exit(1);
  }
  if (!/B1[0-3]|B[1-9]/.test(line)) {
    console.error(
      `verify-maturity-matrix-100: "${row.needle}" must reference Kod Faz B1–B13`
    );
    process.exit(1);
  }
  if (!/C1[0-3]|C[1-9]/.test(line)) {
    console.error(
      `verify-maturity-matrix-100: "${row.needle}" must reference Kod Faz C1–C13`
    );
    process.exit(1);
  }
  matched += 1;
}

if (matched !== 13) {
  console.error(`verify-maturity-matrix-100: expected 13 rows, got ${matched}`);
  process.exit(1);
}

if (!analysis.includes("Program (A):") || !analysis.includes("Ürün (B):")) {
  console.error(
    "verify-maturity-matrix-100: COMPETITIVE_ANALYSIS must document Program (A) and Ürün (B)"
  );
  process.exit(1);
}

if (!analysis.includes("Ölçek C (rakip):")) {
  console.error(
    "verify-maturity-matrix-100: COMPETITIVE_ANALYSIS must document Ölçek C (rakip)"
  );
  process.exit(1);
}

if (!program.includes("Program E1–E13 kapandı")) {
  console.error(
    "verify-maturity-matrix-100: MATURITY_PROGRAM_100 must document E1–E13 closure"
  );
  process.exit(1);
}

console.log("verify-maturity-matrix-100: ok (13/13 program A 100%; B track documented)");
