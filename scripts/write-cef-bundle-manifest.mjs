#!/usr/bin/env node
/**
 * Valid JSON for macOS CEF bundle manifest (no bash heredoc trailing commas).
 */
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";

const outDir = process.env.LERTIVAINT_CEF_MANIFEST_OUT;
const staged = process.env.LERTIVAINT_CEF_MANIFEST_STAGED === "true";
const embedded = process.env.LERTIVAINT_CEF_MANIFEST_EMBEDDED === "true";
const arch = process.env.LERTIVAINT_CEF_MANIFEST_ARCH || "unknown";
const shimRel = process.env.LERTIVAINT_CEF_SHIM_REL || "";
const rendererRel = process.env.LERTIVAINT_CEF_RENDERER_REL || "";
const rendererBundleRel = process.env.LERTIVAINT_CEF_RENDERER_BUNDLE_REL || "";
const subprocessRel =
  process.env.LERTIVAINT_CEF_SUBPROCESS_REL ||
  "Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper";

if (!outDir) {
  console.error("write-cef-bundle-manifest: LERTIVAINT_CEF_MANIFEST_OUT required");
  process.exit(1);
}

mkdirSync(outDir, { recursive: true });
const manifest = {
  schema: "lertivaint/macos-cef-bundle/1",
  arch,
  staged,
  cef_framework_embedded: embedded,
  bundle_root: outDir,
  cef_framework_relative: "Frameworks/Chromium Embedded Framework.framework",
  subprocess_helper_relative: subprocessRel,
};
if (shimRel) manifest.shim_dylib_relative = shimRel;
if (rendererRel) manifest.explorer_renderer_relative = rendererRel;
if (rendererBundleRel) manifest.explorer_renderer_bundle_relative = rendererBundleRel;

const file = path.join(outDir, "cef-bundle-manifest.json");
writeFileSync(file, `${JSON.stringify(manifest, null, 2)}\n`);
JSON.parse(readFileSync(file, "utf8"));