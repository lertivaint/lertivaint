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
if (manifest.product.macDmgStatus !== "pending-signed-ci") {
  console.error("verify-end-user-product-100: macDmgStatus must be pending-signed-ci");
  process.exit(1);
}

execSync("node scripts/verify-field-release-smoke.mjs", { stdio: "inherit" });
execSync("node scripts/verify-vitrin-product-wave14.mjs", { stdio: "inherit" });

console.log(
  "verify-end-user-product-100: ok (Linux vitrin %100; macOS imzalı build CI+secret — bkz. END_USER_PRODUCT_100.md)",
);