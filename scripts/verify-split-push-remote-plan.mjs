#!/usr/bin/env node
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

execSync("node scripts/split-push-remote-plan.mjs", { stdio: "inherit" });

if (!existsSync("dist/split-push-remote.md")) {
  console.error("[split-push] missing dist/split-push-remote.md");
  process.exit(1);
}

console.log("[split-push] plan OK");
