#!/usr/bin/env node
import { execSync } from "node:child_process";

try {
  execSync("node scripts/build-cef-osr-shim.mjs", { stdio: "inherit" });
} catch {
  console.warn("[cef-embed] shim build skipped (no CEF)");
}
execSync("cargo build -p explorer-renderer --features cef-embed", {
  stdio: "inherit",
});
console.log("[cef-embed] explorer-renderer built with cef-embed feature");
