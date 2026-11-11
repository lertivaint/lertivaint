#!/usr/bin/env node
/**
 * Every tracked file must fall under split-manifest public/private/shared roots.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const manifestPath = "docs/split-manifest.json";
const manifest = JSON.parse(readFileSync(manifestPath, "utf8"));

const publicRoots = manifest.repositories["lertivaint-core"].roots;
const privateRoots = manifest.repositories["lertivaint-integrations"].roots;
const sharedRoots = manifest.shared_roots ?? [];

function rootsFor(file) {
  const hits = [];
  const tryRoot = (repo, roots) => {
    for (const root of roots) {
      if (root.endsWith("/")) {
        if (file.startsWith(root) || file === root.slice(0, -1)) hits.push(repo);
      } else if (file === root || file.startsWith(`${root}/`)) {
        hits.push(repo);
      }
    }
  };
  tryRoot("shared", sharedRoots);
  tryRoot("public", publicRoots);
  tryRoot("private", privateRoots);
  return [...new Set(hits)];
}

const files = execSync("git ls-files -z", { encoding: "utf8" })
  .split("\0")
  .filter(Boolean);

const unclassified = [];
const multi = [];

for (const file of files) {
  const repos = rootsFor(file);
  if (repos.length === 0) unclassified.push(file);
  const classified = repos.filter((r) => r !== "shared");
  if (classified.length > 1) multi.push({ file, repos: classified });
}

if (unclassified.length) {
  console.error("[split-manifest] unclassified tracked files:");
  for (const f of unclassified.slice(0, 40)) console.error(`  - ${f}`);
  if (unclassified.length > 40) {
    console.error(`  ... and ${unclassified.length - 40} more`);
  }
  process.exit(1);
}

if (multi.length) {
  console.error("[split-manifest] paths match multiple repo roots (fix manifest):");
  for (const { file, repos } of multi.slice(0, 20)) {
    console.error(`  - ${file}: ${repos.join(", ")}`);
  }
  process.exit(1);
}

const counts = { public: 0, private: 0, shared_only: 0 };
for (const file of files) {
  const repos = rootsFor(file).filter((r) => r !== "shared");
  if (repos.includes("public")) counts.public++;
  else if (repos.includes("private")) counts.private++;
  else counts.shared_only++;
}

console.log(
  `[split-manifest] ok — public=${counts.public} private=${counts.private} shared-only=${counts.shared_only}`
);
