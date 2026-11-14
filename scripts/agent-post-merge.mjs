#!/usr/bin/env node
/**
 * Agent: after main merge — deploy vitrin if deploy/ changed in latest commit(s).
 */
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";

const range = process.argv[2] ?? "HEAD~1..HEAD";
let files = "";
try {
  files = execSync(`git diff --name-only ${range}`, { encoding: "utf8" });
} catch {
  console.log("agent-post-merge: skip (no diff range)");
  process.exit(0);
}

const needsVitrin = files
  .split("\n")
  .some((p) => p.startsWith("deploy/lertivault-xyz/") || p === "scripts/deploy-lertivault-xyz.sh");

if (!needsVitrin) {
  console.log("agent-post-merge: no vitrin changes — deploy skipped");
  process.exit(0);
}

if (!process.env.LERTIVAULT_SSH) {
  console.log("agent-post-merge: vitrin changed but LERTIVAULT_SSH unset — run deploy manually");
  process.exit(0);
}

const identity =
  process.env.LERTIVAULT_SSH_IDENTITY ??
  (existsSync("/home/ubuntu/.ssh/lertivault_deploy_ed25519")
    ? "/home/ubuntu/.ssh/lertivault_deploy_ed25519"
    : "");

const env = { ...process.env };
if (identity) env.LERTIVAULT_SSH_IDENTITY = identity;

execSync("bash scripts/deploy-lertivault-xyz.sh", { stdio: "inherit", env });
console.log("agent-post-merge: vitrin deploy done");