#!/usr/bin/env node
/**
 * Build native/cef_osr_shim when LERTIVAINT_CEF_ROOT is set (links libcef).
 */
import { execSync } from "node:child_process";
import { existsSync, mkdirSync } from "node:fs";
import path from "node:path";

function resolveCefRoot() {
  const fallback = path.resolve("third_party/cef");
  const env = process.env.LERTIVAINT_CEF_ROOT;
  if (!env) {
    return fallback;
  }
  if (
    env.includes(".app/") ||
    env.includes("macos-beta-cef-resources") ||
    env.includes("/Applications/")
  ) {
    console.warn(`[cef-osr-shim] ignore LERTIVAINT_CEF_ROOT=${env} → ${fallback}`);
    return fallback;
  }
  return env;
}
const root = resolveCefRoot();
try {
  execSync("node scripts/verify-cef-capi-headers.mjs", {
    stdio: "inherit",
    env: { ...process.env, LERTIVAINT_CEF_ROOT: root },
  });
} catch {
  console.error("[cef-osr-shim] Run: bash scripts/download-cef-macos.sh");
  console.error("[cef-osr-shim] Or: bash scripts/mac-r3-cef-pipeline.sh");
  process.exit(1);
}

const outDir = path.resolve("target/cef-shim");
mkdirSync(outDir, { recursive: true });

const buildDir = path.join(outDir, "build");
mkdirSync(buildDir, { recursive: true });

execSync(
  `cmake -S native/cef_osr_shim -B "${buildDir}" -DCMAKE_BUILD_TYPE=Release`,
  {
    stdio: "inherit",
    env: { ...process.env, LERTIVAINT_CEF_ROOT: root },
  }
);
execSync(`cmake --build "${buildDir}" -j`, { stdio: "inherit" });

const libBase = "liblertiva_cef_osr";
const libName =
  process.platform === "darwin"
    ? `${libBase}.dylib`
    : process.platform === "win32"
      ? `${libBase}.dll`
      : `${libBase}.so`;
const libPath = path.join(buildDir, libName);
const helper = path.join(buildDir, "cef_subprocess_helper");
console.log(`[cef-osr-shim] built ${libPath}`);
console.log(`[cef-osr-shim] built ${helper}`);
console.log(`export LERTIVAINT_CEF_SHIM_PATH=${libPath}`);
console.log(`export LERTIVAINT_CEF_SUBPROCESS_PATH=${helper}`);
