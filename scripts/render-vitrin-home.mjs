#!/usr/bin/env node
/**
 * Vitrin ön sayfa — manifest.product.vitrinHome + vitrin-status.json (otomatik).
 * Çalıştır: deploy öncesi, publish/stage sonrası, CI.
 */
import { existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import {
  loadManifest,
  readAppVersion,
  releasesDir,
  saveManifest,
} from "./stage-vitrin-release-manifest.mjs";

const root = process.cwd();
const cargoVersion = readAppVersion(root);
const { manifestPath, manifest } = loadManifest(releasesDir(root));
manifest.product = manifest.product ?? {};

const macRel = (manifest.releases ?? []).find((r) => r.filename?.endsWith(".dmg"));
const linuxRel = (manifest.releases ?? []).find((r) =>
  r.filename?.includes("explorer-desktop-linux"),
);

function cefManifestStaged(filePath) {
  if (!existsSync(filePath)) return false;
  const raw = readFileSync(filePath, "utf8");
  try {
    const cef = JSON.parse(raw);
    return cef.staged === true || cef.cef_framework_embedded === true;
  } catch {
    return (
      /"staged"\s*:\s*true/.test(raw) || /"cef_framework_embedded"\s*:\s*true/.test(raw)
    );
  }
}

const cefManifestCandidates = [
  path.join(root, "dist/macos-beta-cef-resources/cef-bundle-manifest.json"),
  path.join(
    root,
    "pack/Lertivaint Explorer.app/Contents/Resources/macos-beta-cef-resources/cef-bundle-manifest.json",
  ),
];
if (process.platform === "darwin") {
  cefManifestCandidates.push(
    "/Applications/Lertivaint Explorer.app/Contents/Resources/macos-beta-cef-resources/cef-bundle-manifest.json",
  );
}
let cefStaged =
  cefManifestCandidates.some(cefManifestStaged) ||
  manifest.product.macCefBundleStaged === true;

const version = cargoVersion;
const treeV2Stamp = "cpf4-settings-tree-v2-program-v1";
const shellUiWave =
  readFileSync(
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    "utf8",
  ).match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/s)?.[1] ?? null;
manifest.product.vitrinProductVersion = version;
manifest.product.chromeSettingsTreeV2Program = treeV2Stamp;
manifest.product.chromeSettingsTreeV2ProgramPr =
  manifest.product.chromeSettingsTreeV2ProgramPr ?? 1252;
if (shellUiWave) manifest.product.shellUiMainCacheQuery = shellUiWave;
const macArtifact = manifest.product.vitrinMacArtifactVersion;
const macLag =
  macArtifact && macArtifact !== version
    ? ` Mac vitrin dmg still v${macArtifact} until publish.`
    : "";
const macLagTr =
  macArtifact && macArtifact !== version
    ? ` Mac vitrin dmg hâlâ v${macArtifact}; 0.0.43 dmg yayınlanınca güncellenecek.`
    : "";
manifest.product.vitrinPremiumWave = `premium-v${version}`;
manifest.product.macCefBundleStaged = cefStaged;
manifest.product.realCompetitorWave = cefStaged ? "R3-live" : "R1-R2";

const macFile = macRel?.filename ?? "(henüz yok)";
const treeLineTr = `Chrome ayarlar ağacı v2 (${treeV2Stamp}) tamam.`;
const treeLineEn = `Chrome settings tree v2 (${treeV2Stamp}) program sign-off complete.`;

const trStatus = cefStaged
  ? `Canlı vitrin · Explorer v${version} — ${treeLineTr} Mac dmg CEF gömülü; gerçek HTTPS siteleri açılır. Dosya: ${macFile}.${macLagTr}`
  : `Canlı vitrin · Explorer v${version} — ${treeLineTr} Kabuk + yeni sekme hazır. Mac’te gerçek web: ./scripts/mac-r3-cef-pipeline.sh. dmg: ${macFile}.${macLagTr}`;

const enStatus = cefStaged
  ? `Live vitrin · Explorer v${version} — ${treeLineEn} Mac dmg includes CEF; real HTTPS sites render. File: ${macFile}.${macLag}`
  : `Live vitrin · Explorer v${version} — ${treeLineEn} Shell and new tab ready. On Mac: ./scripts/mac-r3-cef-pipeline.sh. dmg: ${macFile}.${macLag}`;

manifest.product.vitrinHome = {
  generatedAt: new Date().toISOString(),
  badge: `Premium · v${version}`,
  tr: trStatus,
  en: enStatus,
  macCefBundleStaged: cefStaged,
  macDmgFilename: macRel?.filename ?? null,
  linuxFilename: linuxRel?.filename ?? null,
  docs: {
    r3: "docs/MAC_R3_CEF_INTEL.md",
    devUpdates: "docs/VITRIN_DEV_UPDATES.md",
  },
};

saveManifest(manifestPath, manifest);

const dataDir = path.join(root, "deploy/lertivault-xyz/assets/data");
mkdirSync(dataDir, { recursive: true });
const statusPath = path.join(dataDir, "vitrin-status.json");
writeFileSync(
  statusPath,
  `${JSON.stringify(
    {
      ...manifest.product.vitrinHome,
      vitrinProductVersion: version,
      updater: "/releases/updater-dev.json",
      manifest: "/releases/manifest.json",
    },
    null,
    2,
  )}\n`,
);

const indexPath = path.join(root, "deploy/lertivault-xyz/index.html");
if (existsSync(indexPath)) {
  let html = readFileSync(indexPath, "utf8");
  html = html.replace(/main\.css\?v=[^"]+/, `main.css?v=${version}`);
  html = html.replace(/i18n\.js\?v=[^"]+/, `i18n.js?v=${version}`);
  if (!html.includes("i18n.js?v=")) {
    html = html.replace(
      'src="/assets/js/i18n.js"',
      `src="/assets/js/i18n.js?v=${version}"`,
    );
  }
  writeFileSync(indexPath, html);
}

console.log(`[vitrin-home] ok → v${version} cef=${cefStaged} → ${statusPath}`);