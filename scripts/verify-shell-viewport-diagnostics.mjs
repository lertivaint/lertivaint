#!/usr/bin/env node
/**
 * shell-viewport-diagnostics — URL/OSR/NTP hold uyumsuzluk kuralları.
 */
import assert from "node:assert/strict";
import fs from "node:fs";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
import {
  evaluateViewportFieldIssues,
  isLocalStartPageUrl,
  parseOsrShmTabId,
} from "../apps/explorer-desktop/ui/shell-viewport-diagnostics.js";

assert.equal(isLocalStartPageUrl("https://example.com/"), false);
assert.equal(isLocalStartPageUrl("https://newtab.lertivaint/"), true);

const mismatch = evaluateViewportFieldIssues({
  committedUrl: "https://example.com/",
  frameVisible: true,
  osrVisible: false,
  progressiveHoldFrame: true,
  shellNtp: true,
});
assert.equal(mismatch.ok, false);
assert.ok(mismatch.issues.includes("committed_web_url_iframe_visible"));
assert.ok(mismatch.issues.includes("committed_web_url_progressive_ntp_hold"));

const ok = evaluateViewportFieldIssues({
  committedUrl: "https://example.com/",
  frameVisible: false,
  osrVisible: true,
  progressiveHoldFrame: false,
  shellNtp: false,
  activeTabId: 3,
  osrShmTabId: 3,
});
assert.equal(ok.ok, true);

const tabMismatch = evaluateViewportFieldIssues({
  committedUrl: "https://example.org/",
  frameVisible: false,
  osrVisible: true,
  activeTabId: 2,
  osrShmTabId: 1,
});
assert.ok(tabMismatch.issues.includes("osr_shm_tab_id_mismatch"));

assert.equal(parseOsrShmTabId("/tmp/lertivaint-osr-7-frame.bgra"), "7");

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
assert.ok(mainJs.includes("enforceCommittedWebViewport"));
assert.ok(mainJs.includes("!isTabActivateOnly"));

console.log("verify-shell-viewport-diagnostics: ok");