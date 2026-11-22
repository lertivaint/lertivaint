#!/usr/bin/env node
/** CPF-7 program R3 — sideload saha sözleşmesi (CI-safe probe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { createHash } from "node:crypto";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r3-sideload-field-v1";
const templatePath = path.join(root, ".github/ISSUE_TEMPLATE/extensions-sideload-regression.yml");
const docPath = path.join(root, "docs/EXTENSIONS_SIDELOAD_SIGNATURE.md");
if (!fs.existsSync(templatePath)) {
  console.error("cpf7-sideload-field-probe: issue template missing");
  process.exit(1);
}
const template = fs.readFileSync(templatePath, "utf8");
for (const key of ["extension_id", "rules_sha256_hex", "shell_fix_wave"]) {
  if (!template.includes(key)) {
    console.error(`cpf7-sideload-field-probe: template missing ${key}`);
    process.exit(1);
  }
}
if (!fs.existsSync(docPath) || !fs.readFileSync(docPath, "utf8").includes("cpf7r2-sideload-v1")) {
  console.error("cpf7-sideload-field-probe: EXTENSIONS_SIDELOAD_SIGNATURE.md eksik");
  process.exit(1);
}
const rulesDigestFieldFull =
  process.env.CPF7_SIDELOAD_FIELD_RULES_DIGEST === "1" ||
  process.env.CPF7_SIDELOAD_FIELD_RULES_DIGEST === "true";
const extensionId = process.env.CPF7_SIDELOAD_EXTENSION_ID || "lertivaint.mvp-smoke";
let rulesSha256Hex = process.env.CPF7_SIDELOAD_RULES_SHA256 || "";
const manifestPath = path.join(
  root,
  "extensions/builtin/mvp-smoke/manifest.json",
);
if (!rulesSha256Hex && extensionId === "lertivaint.mvp-smoke" && fs.existsSync(manifestPath)) {
  const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
  rulesSha256Hex = manifest.rules_sha256_hex || "";
  if (rulesSha256Hex && !process.env.CPF7_SIDELOAD_RULES_SHA256) {
    const rulesPath = path.join(
      root,
      "extensions/builtin/mvp-smoke",
      manifest.rules_file || "storage.json",
    );
    if (fs.existsSync(rulesPath)) {
      const digest = createHash("sha256")
        .update(fs.readFileSync(rulesPath))
        .digest("hex");
      if (digest !== rulesSha256Hex) {
        console.error("cpf7-sideload-field-probe: manifest rules digest uyumsuz");
        process.exit(1);
      }
    }
  }
}
if (rulesDigestFieldFull && !rulesSha256Hex) {
  console.error("cpf7-sideload-field-probe: rules digest gerekli (CPF7_SIDELOAD_RULES_SHA256)");
  process.exit(1);
}
const sideloadReportUrl =
  "https://github.com/lertivaint/lertivaint/issues/new?template=extensions-sideload-regression.yml";
console.log(
  JSON.stringify({
    contract,
    issue_template: "extensions-sideload-regression.yml",
    sideload_report_url: sideloadReportUrl,
    extension_id: extensionId,
    rules_sha256_hex: rulesSha256Hex,
    rules_digest_field_full: rulesDigestFieldFull,
  }),
);