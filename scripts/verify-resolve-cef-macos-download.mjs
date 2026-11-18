#!/usr/bin/env node
import { readFileSync } from "node:fs";
import {
  cefCdnUrl,
  DEFAULT_CEF_PIN,
  pickCefArchiveFromIndex,
  resolveCefMacOsDownload,
} from "./resolve-cef-macos-download.mjs";

const fixture = readFileSync(
  new URL("../packages/core/test/fixtures/cef-builds-index-snippet.json", import.meta.url),
  "utf8"
);

const url = cefCdnUrl(
  "cef_binary_132.3.2+g4997b2f+chromium-132.0.6834.161_macosx64.tar.bz2"
);
if (!url.includes("%2B")) {
  console.error("verify-resolve-cef-macos-download: URL must encode + as %2B");
  process.exit(1);
}

const picked = pickCefArchiveFromIndex(fixture, "macosx64", DEFAULT_CEF_PIN);
if (!picked.archive.includes("macosx64")) {
  console.error("verify-resolve-cef-macos-download: wrong archive");
  process.exit(1);
}

const resolved = await resolveCefMacOsDownload("macosx64", DEFAULT_CEF_PIN, {
  indexJson: fixture,
});
if (resolved.url !== url) {
  console.error("verify-resolve-cef-macos-download: URL mismatch");
  process.exit(1);
}

console.log("verify-resolve-cef-macos-download: ok");