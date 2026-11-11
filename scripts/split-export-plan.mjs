#!/usr/bin/env node
/**
 * Dry-run: bucket every tracked file for future `git archive` per target repo.
 */
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import { execSync } from "node:child_process";
import path from "node:path";

const manifest = JSON.parse(readFileSync("docs/split-manifest.json", "utf8"));
const publicRoots = manifest.repositories["lertivaint-core"].roots;
const privateRoots = manifest.repositories["lertivaint-integrations"].roots;
const sharedRoots = manifest.shared_roots ?? [];

function classify(file) {
  const bucket = (roots, label) => {
    for (const root of roots) {
      if (root.endsWith("/")) {
        if (file.startsWith(root) || file === root.slice(0, -1)) return label;
      } else if (file === root || file.startsWith(`${root}/`)) {
        return label;
      }
    }
    return null;
  };
  if (bucket(sharedRoots, "shared")) return "shared";
  const priv = bucket(privateRoots, "private");
  const pub = bucket(publicRoots, "public");
  if (priv && pub) return "conflict";
  if (priv) return "private";
  if (pub) return "public";
  return "unclassified";
}

const files = execSync("git ls-files -z", { encoding: "utf8" })
  .split("\0")
  .filter(Boolean);

const plan = {
  generated_at: new Date().toISOString(),
  manifest_version: manifest.version,
  targets: {
    "lertivaint-core": [],
    "lertivaint-integrations": [],
    shared: [],
  },
  stats: { public: 0, private: 0, shared: 0, unclassified: 0, conflict: 0 },
};

for (const file of files) {
  const c = classify(file);
  plan.stats[c] = (plan.stats[c] ?? 0) + 1;
  if (c === "public" || c === "shared") {
    plan.targets["lertivaint-core"].push(file);
  }
  if (c === "private" || c === "shared") {
    plan.targets["lertivaint-integrations"].push(file);
  }
  if (c === "shared") plan.targets.shared.push(file);
}

plan.targets["lertivaint-core"].sort();
plan.targets["lertivaint-integrations"].sort();
plan.targets.shared.sort();

const outDir = process.env.SPLIT_PLAN_DIR ?? "dist";
mkdirSync(outDir, { recursive: true });
const outPath = path.join(outDir, "split-export-plan.json");
writeFileSync(outPath, `${JSON.stringify(plan, null, 2)}\n`);

console.log(`[split-export-plan] wrote ${outPath}`);
console.log(
  `[split-export-plan] core=${plan.targets["lertivaint-core"].length} integrations=${plan.targets["lertivaint-integrations"].length} shared=${plan.targets.shared.length}`
);

if (plan.stats.unclassified || plan.stats.conflict) {
  process.exit(1);
}
