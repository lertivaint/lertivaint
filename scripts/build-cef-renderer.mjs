#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("cargo build -p explorer-renderer --features cef-ffi", {
  stdio: "inherit",
});
console.log("[cef] explorer-renderer built with cef-ffi feature");
