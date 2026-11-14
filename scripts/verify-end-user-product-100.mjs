#!/usr/bin/env node
/**
 * Son kullanıcı ürünü kapısı — vitrin Linux indirme + saha smoke + imzalı Mac yolu dokümante.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of ["docs/END_USER_PRODUCT_100.md", "scripts/stage-vitrin-linux-release.mjs"]) {
  if (!existsSync(p)) {
    console.error(`verify-end-user-product-100: missing ${p}`);
    process.exit(1);
  }
}

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (!manifest.releases?.length) {
  console.error("verify-end-user-product-100: releases[] empty");
  process.exit(1);
}
const linux = manifest.releases.find((r) => r.filename?.includes("explorer-desktop-linux"));
if (!linux?.sha256) {
  console.error("verify-end-user-product-100: linux release row incomplete");
  process.exit(1);
}
if (!manifest.product?.linuxVitrinSha256) {
  console.error("verify-end-user-product-100: product.linuxVitrinSha256");
  process.exit(1);
}
const mac = manifest.releases.find((r) => r.filename?.endsWith(".dmg") || r.filename?.includes("macos"));
const macStatus = manifest.product?.macDmgStatus;
const macOk =
  macStatus === "pending-signed-ci" ||
  macStatus === "unsigned-vitrin" ||
  macStatus === "unsigned-binary-vitrin";
if (!macOk) {
  console.error("verify-end-user-product-100: macDmgStatus invalid");
  process.exit(1);
}
if (macStatus.startsWith("unsigned") && !mac?.sha256) {
  console.error("verify-end-user-product-100: unsigned mac vitrin row missing");
  process.exit(1);
}

execSync("node scripts/verify-field-release-smoke.mjs", { stdio: "inherit" });
execSync("node scripts/verify-vitrin-product-wave14.mjs", { stdio: "inherit" });

console.log(
  "verify-end-user-product-100: ok (Linux vitrin %100; macOS imzalı build CI+secret — bkz. END_USER_PRODUCT_100.md)",
);