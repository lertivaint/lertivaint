#!/usr/bin/env node
/**
 * Tauri v2 updater manifest (static platforms — unsigned spike).
 * Usage: TAG=v0.0.2 node scripts/render-updater-manifest.mjs
 */
const tag = process.env.TAG ?? process.argv[2] ?? "v0.0.1";
const version = tag.startsWith("v") ? tag.slice(1) : tag;
const repo = "lertivaint/lertivaint";
const base = `https://github.com/${repo}/releases/download/${tag}`;

const manifest = {
  version,
  notes: `Lertivaint Explorer ${tag} — see CHANGELOG.md`,
  pub_date: new Date().toISOString(),
  platforms: {
    "linux-x86_64": {
      url: `${base}/explorer-desktop-linux`,
      signature: "PLACEHOLDER_SIG_LINUX",
    },
    "windows-x86_64": {
      url: `${base}/explorer-desktop-win.exe`,
      signature: "PLACEHOLDER_SIG_WINDOWS",
    },
    "darwin-x86_64": {
      url: `${base}/explorer-desktop-macos`,
      signature: "PLACEHOLDER_SIG_MACOS",
    },
    "darwin-aarch64": {
      url: `${base}/explorer-desktop-macos`,
      signature: "PLACEHOLDER_SIG_MACOS_ARM",
    },
  },
};

process.stdout.write(`${JSON.stringify(manifest, null, 2)}\n`);
