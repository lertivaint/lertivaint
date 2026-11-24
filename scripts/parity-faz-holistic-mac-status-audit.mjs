#!/usr/bin/env node
/** Darwin: CPF-3…9 status-last.json varlık denetimi (parity holistic). */
import fs from "node:fs";
import os from "node:os";
import path from "node:path";

const dir =
  process.argv[2] ||
  path.join(os.homedir(), "Library", "Application Support", "lertivaint");

const files = [
  "cpf3-fluidity-status-last.json",
  "cpf5-sandbox-status-last.json",
  "cpf6-web-compat-status-last.json",
  "cpf7-extensions-status-last.json",
  "cpf8-devtools-status-last.json",
  "cpf9-sync-status-last.json",
];

const missing = files.filter((f) => !fs.existsSync(path.join(dir, f)));
if (missing.length) {
  console.error("Eksik status:", missing.join(", "));
  console.error("Önce sıra 3–6:");
  console.error('  Explorer kapalı: osascript -e \'quit app "Lertivaint Explorer"\'');
  console.error("  bash scripts/mac-explorer-export-operator-parity-json.sh");
  console.error(
    "  (Explorer açık: Hub Yenile veya Web Inspector → shell_export_* parity)",
  );
  console.error("  bash scripts/mac-explorer-parity-faz-operator.sh prepare");
  process.exit(2);
}

console.log("OK: tüm CPF-3…9 status dosyaları mevcut");