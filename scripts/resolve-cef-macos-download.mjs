#!/usr/bin/env node
/**
 * Spotify CEF index.json üzerinden macOS Standard arşiv adı ve CDN URL'si çözümler.
 * CDN yollarında '+' yalnızca %2B olarak kodlanmalı (aksi halde 404).
 */
import { existsSync, readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

export const DEFAULT_CEF_PIN =
  "132.3.2+g4997b2f+chromium-132.0.6834.161";

const INDEX_URL = "https://cef-builds.spotifycdn.com/index.json";

/** @param {string} fileName */
export function cefCdnUrl(fileName) {
  return `https://cef-builds.spotifycdn.com/${fileName.replace(/\+/g, "%2B")}`;
}

/**
 * @param {import('node:fs').PathLike} index
 * @param {string} platformKey macosx64 | macosarm64
 * @param {string} pin
 */
export function pickCefArchiveFromIndex(index, platformKey, pin) {
  const data = typeof index === "string" ? JSON.parse(index) : index;
  const versions = data?.[platformKey]?.versions;
  if (!Array.isArray(versions)) {
    throw new Error(`index missing platform ${platformKey}`);
  }

  if (pin === "auto" || pin === "latest") {
    for (const v of versions) {
      if (v.channel !== "stable") continue;
      const file = v.files?.find((f) => f.type === "standard");
      if (file?.name) {
        return { pin: v.cef_version, archive: file.name, channel: v.channel };
      }
    }
    throw new Error(`no stable standard build for ${platformKey}`);
  }

  for (const v of versions) {
    if (v.cef_version !== pin) continue;
    const file = v.files?.find((f) => f.type === "standard");
    if (file?.name) {
      return { pin: v.cef_version, archive: file.name, channel: v.channel };
    }
  }
  throw new Error(
    `pin ${pin} not on Spotify CDN for ${platformKey} — set LERTIVAINT_CEF_PIN=auto or see https://cef-builds.spotifycdn.com/index.html`
  );
}

/**
 * @param {string} platformKey
 * @param {string} [pin]
 * @param {{ indexJson?: string, fetch?: typeof fetch }} [opts]
 */
export async function resolveCefMacOsDownload(platformKey, pin, opts = {}) {
  const want = pin || process.env.LERTIVAINT_CEF_PIN || DEFAULT_CEF_PIN;
  let raw = opts.indexJson;
  if (!raw) {
    const res = await (opts.fetch ?? fetch)(INDEX_URL);
    if (!res.ok) {
      throw new Error(`index.json HTTP ${res.status}`);
    }
    raw = await res.text();
  }
  const picked = pickCefArchiveFromIndex(raw, platformKey, want);
  return {
    ...picked,
    platform: platformKey,
    url: cefCdnUrl(picked.archive),
  };
}

function loadFixtureIndex() {
  const fixture = new URL("../packages/core/test/fixtures/cef-builds-index-snippet.json", import.meta.url);
  if (existsSync(fixture)) {
    return readFileSync(fixture, "utf8");
  }
  return null;
}

async function main() {
  const args = process.argv.slice(2);
  const shell = args.includes("--shell");
  const fixtureOnly = args.includes("--fixture");
  const platformIdx = args.indexOf("--platform");
  const platformKey =
    (platformIdx >= 0 ? args[platformIdx + 1] : undefined) ||
    (process.arch === "arm64" ? "macosarm64" : "macosx64");

  const pinIdx = args.indexOf("--pin");
  const pin = pinIdx >= 0 ? args[pinIdx + 1] : undefined;

  const indexJson = fixtureOnly ? loadFixtureIndex() : undefined;
  if (fixtureOnly && !indexJson) {
    console.error("resolve-cef-macos-download: fixture missing");
    process.exit(1);
  }

  const resolved = await resolveCefMacOsDownload(platformKey, pin, { indexJson });
  if (shell) {
    const esc = (s) => `'${String(s).replace(/'/g, `'\\''`)}'`;
    console.log(`export LERTIVAINT_CEF_PIN=${esc(resolved.pin)}`);
    console.log(`export LERTIVAINT_CEF_ARCHIVE=${esc(resolved.archive)}`);
    console.log(`export LERTIVAINT_CEF_URL=${esc(resolved.url)}`);
    return;
  }
  console.log(JSON.stringify(resolved));
}

const isMain =
  process.argv[1] &&
  fileURLToPath(import.meta.url) === fileURLToPath(new URL(process.argv[1], "file:"));

if (isMain) {
  main().catch((err) => {
    console.error(`resolve-cef-macos-download: ${err.message}`);
    process.exit(1);
  });
}