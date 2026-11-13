#!/usr/bin/env node
/**
 * Ürün UD2.5 + UD1.5 (wave 4).
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const core = readFileSync("crates/lertiva-core/src/lib.rs", "utf8");
const rendererLib = readFileSync("crates/lertiva-renderer/src/lib.rs", "utf8");
const titleRs = readFileSync("crates/lertiva-renderer/src/engine/document_title.rs", "utf8");
const shell = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const bridge = readFileSync("crates/lertiva-bridge/src/host.rs", "utf8");
const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");

if (!core.includes("OsrInput") || !core.includes("InputAck")) {
  console.error("verify-product-development-wave-4: IPC input types");
  process.exit(1);
}
if (
  !titleRs.includes("Example Domain") ||
  !titleRs.includes("document_title_for_navigation")
) {
  console.error("verify-product-development-wave-4: document title (mock + CEF)");
  process.exit(1);
}
if (!readFileSync("native/cef_osr_shim/lertiva_cef_osr.h", "utf8").includes("last_document_title")) {
  console.error("verify-product-development-wave-4: CEF OnTitleChange ABI");
  process.exit(1);
}
if (!shell.includes("active_document_title")) {
  console.error("verify-product-development-wave-4: shell document title");
  process.exit(1);
}
if (!desktop.includes("document_title") || !desktop.includes("fn osr_input")) {
  console.error("verify-product-development-wave-4: tauri commands");
  process.exit(1);
}
if (!bridge.includes("send_osr_input")) {
  console.error("verify-product-development-wave-4: bridge send_osr_input");
  process.exit(1);
}
if (!mainJs.includes("applyDocumentTitle") || !mainJs.includes('invoke("osr_input"')) {
  console.error("verify-product-development-wave-4: UI title + input");
  process.exit(1);
}
if (!rendererLib.includes("OsrInput")) {
  console.error("verify-product-development-wave-4: renderer input handler");
  process.exit(1);
}

execSync("cargo test -p lertiva-renderer ud25_example_com_title", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell ud25_document_title_from_render_meta", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-renderer ud15_osr_input_returns_ack", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-bridge ud15_osr_input_in_memory", { stdio: "inherit" });

console.log("verify-product-development-wave-4: ok (UD2.5 + UD1.5)");
