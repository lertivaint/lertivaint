#!/usr/bin/env node
/**
 * Canlı lertivault.xyz — manifest, SHA256SUMS ve indirme binary doğrulama.
 */
import { createHash } from "node:crypto";

const ORIGIN = process.env.LERTIVAULT_ORIGIN ?? "https://lertivault.xyz";

const manifestRes = await fetch(`${ORIGIN}/releases/manifest.json`, { cache: "no-store" });
if (!manifestRes.ok) {
  console.error(`verify-live-vitrin: manifest HTTP ${manifestRes.status}`);
  process.exit(1);
}
const manifest = await manifestRes.json();

const sumsRes = await fetch(`${ORIGIN}/releases/SHA256SUMS`, { cache: "no-store" });
if (!sumsRes.ok) {
  console.error("verify-live-vitrin: SHA256SUMS missing");
  process.exit(1);
}
const sumsText = await sumsRes.text();

async function verifyArtifact(rel, label) {
  if (!rel?.sha256) {
    console.error(`verify-live-vitrin: no ${label} release in manifest`);
    process.exit(1);
  }
  if (!sumsText.includes(rel.sha256) || !sumsText.includes(rel.filename)) {
    console.error(`verify-live-vitrin: SHA256SUMS mismatch (${label})`);
    process.exit(1);
  }
  const binRes = await fetch(`${ORIGIN}${rel.url}`, { cache: "no-store" });
  if (!binRes.ok) {
    console.error(`verify-live-vitrin: ${label} HTTP ${binRes.status}`);
    process.exit(1);
  }
  const buf = Buffer.from(await binRes.arrayBuffer());
  const hash = createHash("sha256").update(buf).digest("hex");
  if (hash !== rel.sha256) {
    console.error(`verify-live-vitrin: ${label} sha256 mismatch`);
    process.exit(1);
  }
  return { rel, buf };
}

const linux = manifest.releases?.find((r) => r.filename?.includes("explorer-desktop-linux"));
const { rel: linuxRel, buf: linuxBuf } = await verifyArtifact(linux, "linux");

const mac = manifest.releases?.find(
  (r) => r.filename?.endsWith(".dmg") || r.filename?.includes("macos"),
);
let macNote = "mac: (yok)";
if (mac?.sha256) {
  const { rel } = await verifyArtifact(mac, "mac");
  macNote = `mac: ${rel.filename}`;
}

const htmlRes = await fetch(`${ORIGIN}/`, { cache: "no-store" });
const html = await htmlRes.text();
if (!html.includes('id="release-rows"') || !html.includes("download-end-user-linux-release")) {
  console.error("verify-live-vitrin: homepage download shell missing");
  process.exit(1);
}

console.log(
  `verify-live-vitrin: ok (linux ${linuxRel.filename}, ${(linuxBuf.length / 1024 / 1024).toFixed(1)} MiB; ${macNote})`,
);