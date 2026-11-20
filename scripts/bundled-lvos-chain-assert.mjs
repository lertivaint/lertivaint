#!/usr/bin/env node
import { readFileSync } from "node:fs";
import {
  lvosChainOkFromSmokeText,
  lvosDiskHasMatchingIpcLine,
  readLvosHeaderFromPath,
  shrinkOsrBase64InText,
  smokeFieldFromText,
} from "./bundled-smoke-chain-nav-from-out.mjs";

const path = process.argv[2];
if (!path) {
  process.exit(2);
}
const text = shrinkOsrBase64InText(readFileSync(path, "utf8"));
const shmPath = smokeFieldFromText(text, "osr_full_shm_path");
const lvos = shmPath ? readLvosHeaderFromPath(String(shmPath)) : null;
const ok = lvosChainOkFromSmokeText(text);
if (!ok) {
  process.stdout.write("0");
  process.exit(1);
}
if (
  lvos &&
  shmPath &&
  !lvosDiskHasMatchingIpcLine(text, String(shmPath), lvos.w, lvos.h)
) {
  console.error(
    "UYARI: LVOS dosyası geçerli; IPC'te eşleşen satır yok — git pull + vitrin republish önerilir",
  );
}
process.stdout.write("1");
process.exit(0);