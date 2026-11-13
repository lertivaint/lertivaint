#!/usr/bin/env node
import { execSync } from "node:child_process";

execSync("node scripts/verify-b4-sandbox-linux-parity.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf05-seccomp-b41.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c4_sandbox_competitor_gate", {
  stdio: "inherit",
});
console.log("verify-c4-sandbox-competitor: ok");
