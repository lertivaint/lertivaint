#!/usr/bin/env node
import { readFileSync } from "node:fs";

const manifest = JSON.parse(
  readFileSync("deploy/lertivault-xyz/releases/manifest.json", "utf8"),
);
if (!manifest.product?.linuxVitrinRelease) process.exit(1);
if (!manifest.product?.endUserLinuxReleasePr) process.exit(1);
const js = readFileSync("deploy/lertivault-xyz/assets/js/i18n.js", "utf8");
if (!js.includes("download.endUserLinuxRelease")) process.exit(1);
if (!readFileSync("docs/VITRIN_PRODUCT_WAVE14.md", "utf8").includes("dalgası 14")) process.exit(1);
console.log("verify-vitrin-product-wave14: ok");