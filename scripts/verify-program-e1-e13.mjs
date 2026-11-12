#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";

const epicVerifiers = [
  "verify-e1-core-hardening",
  "verify-e2-shell",
  "verify-e3-engine",
  "verify-e4-sandbox",
  "verify-e5-osr-production",
  "verify-e6-lertiva-integration",
  "verify-e7-distribution",
  "verify-e8-sdl",
  "verify-e9-web-compat",
  "verify-e10-extensions",
  "verify-e11-devtools",
  "verify-e12-mobile",
  "verify-e13-sync-pwa",
];

for (const name of epicVerifiers) {
  const path = `scripts/${name}.mjs`;
  if (!existsSync(path)) {
    console.error(`verify-program-e1-e13: missing ${path}`);
    process.exit(1);
  }
  execSync(`node ${path}`, { stdio: "inherit" });
}

console.log("verify-program-e1-e13: ok");
