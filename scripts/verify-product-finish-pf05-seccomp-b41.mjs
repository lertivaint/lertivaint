#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const rs = readFileSync("crates/lertiva-core/src/sandbox.rs", "utf8");
for (const needle of [
  "BPF_RENDERER_MINIMAL_SYSCALLS",
  "bpf-renderer-minimal",
  "LERTIVAINT_SECCOMP_PROFILE",
]) {
  if (!rs.includes(needle)) {
    console.error(`verify-product-finish-pf05-seccomp-b41: sandbox.rs missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-core pf05_ -q", { stdio: "inherit" });
execSync("node scripts/verify-b4-sandbox-linux-parity.mjs", { stdio: "inherit" });
console.log("verify-product-finish-pf05-seccomp-b41: ok");
