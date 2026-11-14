#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

if (!existsSync("deploy/lertivault-xyz/releases/notes.html")) {
  console.error("verify-faz6-premium-wave: notes.html missing");
  process.exit(1);
}

const idx = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!idx.includes("notes.html") || !idx.includes('rel="canonical"')) {
  console.error("verify-faz6-premium-wave: vitrin SEO/notes link missing");
  process.exit(1);
}

console.log("verify-faz6-premium-wave: ok");