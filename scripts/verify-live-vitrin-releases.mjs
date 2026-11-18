#!/usr/bin/env node
/**
 * Canlı lertivault.xyz — manifest, SHA256SUMS ve (varsayılan) tam binary SHA256 doğrulama.
 *
 * Tam indirme yavaş ağda dakikalar sürebilir; ilerleme stderr'de görünür.
 * Hızlı kontrol: node scripts/verify-live-vitrin-releases.mjs --quick
 */
import { createHash } from "node:crypto";
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";

const ORIGIN = process.env.LERTIVAULT_ORIGIN ?? "https://lertivault.xyz";
const quick =
  process.argv.includes("--quick") ||
  process.argv.includes("-q") ||
  process.env.VERIFY_VITRIN_QUICK === "1";
const requireRepoVersion =
  process.argv.includes("--require-repo-version") ||
  process.env.VERIFY_VITRIN_REQUIRE_REPO === "1";
const timeoutMs = Number(process.env.VERIFY_VITRIN_TIMEOUT_MS ?? 300_000);

function repoVitrinProductVersion() {
  const cargo = "apps/explorer-desktop/src-tauri/Cargo.toml";
  if (existsSync(cargo)) {
    const m = readFileSync(cargo, "utf8").match(/^version = "(.*)"/m);
    if (m) return m[1];
  }
  const manifestPath = join("deploy", "lertivault-xyz", "releases", "manifest.json");
  if (existsSync(manifestPath)) {
    const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));
    return manifest.product?.vitrinProductVersion ?? manifest.product?.version ?? null;
  }
  return null;
}

function log(step) {
  console.error(`[verify-live-vitrin] ${step}`);
}

async function fetchText(url, label) {
  log(`GET ${label}…`);
  const res = await fetch(url, {
    cache: "no-store",
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (!res.ok) {
    throw new Error(`${label} HTTP ${res.status}`);
  }
  return res.text();
}

async function fetchJson(url, label) {
  log(`GET ${label}…`);
  const res = await fetch(url, {
    cache: "no-store",
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (!res.ok) {
    throw new Error(`${label} HTTP ${res.status}`);
  }
  return res.json();
}

async function verifyArtifact(rel, label) {
  if (!rel?.sha256) {
    throw new Error(`no ${label} release in manifest`);
  }
  if (!sumsText.includes(rel.sha256) || !sumsText.includes(rel.filename)) {
    throw new Error(`SHA256SUMS mismatch (${label})`);
  }
  if (quick) {
    const sizeMiB = rel.sizeBytes
      ? (rel.sizeBytes / 1024 / 1024).toFixed(1)
      : rel.fileSizeMiB ?? "?";
    return { rel, buf: null, quick: true, sizeNote: sizeMiB };
  }

  const url = rel.url?.startsWith("http") ? rel.url : `${ORIGIN}${rel.url}`;
  log(`indiriliyor ${label}: ${rel.filename}${rel.sizeBytes ? ` (~${(rel.sizeBytes / 1024 / 1024).toFixed(1)} MiB)` : ""}…`);
  const binRes = await fetch(url, {
    cache: "no-store",
    signal: AbortSignal.timeout(timeoutMs),
  });
  if (!binRes.ok) {
    throw new Error(`${label} HTTP ${binRes.status}`);
  }
  const buf = Buffer.from(await binRes.arrayBuffer());
  log(`${label} indirildi (${(buf.length / 1024 / 1024).toFixed(1)} MiB), sha256…`);
  const hash = createHash("sha256").update(buf).digest("hex");
  if (hash !== rel.sha256) {
    throw new Error(`${label} sha256 mismatch (got ${hash.slice(0, 12)}…)`);
  }
  return { rel, buf };
}

let manifest;
let sumsText;

try {
  manifest = await fetchJson(`${ORIGIN}/releases/manifest.json`, "manifest.json");
  sumsText = await fetchText(`${ORIGIN}/releases/SHA256SUMS`, "SHA256SUMS");
} catch (err) {
  console.error(`verify-live-vitrin: ${err.message}`);
  process.exit(1);
}

const vitrinVer = manifest.product?.vitrinProductVersion ?? manifest.product?.version ?? "?";
log(`vitrinProductVersion=${vitrinVer}${quick ? " (quick — binary indirme yok)" : ""}`);

try {
  const linux = manifest.releases?.find((r) => r.filename?.includes("explorer-desktop-linux"));
  const { rel: linuxRel, buf: linuxBuf, sizeNote } = await verifyArtifact(linux, "linux");

  const mac = manifest.releases?.find(
    (r) => r.filename?.endsWith(".dmg") || r.filename?.includes("macos"),
  );
  let macNote = "mac: (yok)";
  if (mac?.sha256) {
    const { rel } = await verifyArtifact(mac, "mac");
    macNote = `mac: ${rel.filename}`;
  }

  if (!quick) {
    log("ana sayfa…");
    const htmlRes = await fetch(`${ORIGIN}/`, {
      cache: "no-store",
      signal: AbortSignal.timeout(timeoutMs),
    });
    const html = await htmlRes.text();
    if (!html.includes('id="release-rows"') || !html.includes("download-end-user-linux-release")) {
      throw new Error("homepage download shell missing");
    }
  }

  const linuxSize =
    linuxBuf != null
      ? `${(linuxBuf.length / 1024 / 1024).toFixed(1)} MiB`
      : sizeNote != null
        ? `~${sizeNote} MiB (manifest)`
        : "?";

  console.log(
    `verify-live-vitrin: ok (linux ${linuxRel.filename}, ${linuxSize}; ${macNote}; vitrin ${vitrinVer})${quick ? " [quick]" : ""}`,
  );

  const repoVer = repoVitrinProductVersion();
  if (repoVer && vitrinVer !== "?" && vitrinVer !== repoVer) {
    const msg = `canlı vitrin ${vitrinVer} ≠ repo ${repoVer} — rsync veya Mac publish gerekir`;
    if (requireRepoVersion) {
      console.error(`verify-live-vitrin: FAIL ${msg}`);
      console.error("  ./scripts/deploy-lertivault-xyz.sh  (vitrin metni)");
      console.error("  ./scripts/mac-vitrin-publish-auto.sh  (yeni .dmg)");
      process.exit(1);
    }
    console.error(`verify-live-vitrin: UYARI ${msg}`);
  } else if (requireRepoVersion && repoVer) {
    console.log(`verify-live-vitrin: repo parity ok (${repoVer})`);
  }
} catch (err) {
  console.error(`verify-live-vitrin: ${err.message}`);
  if (!quick && String(err.message).includes("timeout")) {
    console.error("verify-live-vitrin: ipucu: node scripts/verify-live-vitrin-releases.mjs --quick");
  }
  process.exit(1);
}