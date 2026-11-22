#!/usr/bin/env node
/** CPF-6 program R5 — kırılma raporu saha sözleşmesi (CI-safe probe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-r5-breakage-field-v1";
const templatePath = path.join(root, ".github/ISSUE_TEMPLATE/web-compat-regression.yml");
const docPath = path.join(root, "docs/WEB_COMPAT_BREAKAGE_REPORT.md");
if (!fs.existsSync(templatePath)) {
  console.error("cpf6-breakage-field-probe: issue template missing");
  process.exit(1);
}
const template = fs.readFileSync(templatePath, "utf8");
for (const key of ["regression_url", "fixture_id", "shell_fix_wave"]) {
  if (!template.includes(key)) {
    console.error(`cpf6-breakage-field-probe: template missing ${key}`);
    process.exit(1);
  }
}
if (!fs.existsSync(docPath) || !fs.readFileSync(docPath, "utf8").includes("cpf6r2-breakage-v1")) {
  console.error("cpf6-breakage-field-probe: WEB_COMPAT_BREAKAGE_REPORT.md eksik");
  process.exit(1);
}
const breakageReportUrl =
  "https://github.com/lertivaint/lertivaint/issues/new?template=web-compat-regression.yml";
console.log(
  JSON.stringify({
    contract,
    issue_template: "web-compat-regression.yml",
    breakage_report_url: breakageReportUrl,
    regression_url: process.env.CPF6_BREAKAGE_REGRESSION_URL || "",
    fixture_id: process.env.CPF6_BREAKAGE_FIXTURE_ID || "",
  }),
);