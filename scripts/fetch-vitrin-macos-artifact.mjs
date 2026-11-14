#!/usr/bin/env node
/**
 * Download vitrin-macos-unsigned-dmg artifact from latest green rust-matrix run.
 */
import { execSync } from "node:child_process";
import { mkdirSync, readdirSync } from "node:fs";
import path from "node:path";

const runId = process.argv[2];
mkdirSync("dist", { recursive: true });

function findRunWithDmg() {
  const branch = process.env.VITRIN_MACOS_BRANCH ?? "cursor/vitrin-macos-ci-publish-7ba5";
  const list = JSON.parse(
    execSync(
      `gh run list --repo lertivaint/lertivaint --workflow=rust-matrix.yml --branch=${branch} --status=success --limit=10 --json databaseId`,
      { encoding: "utf8" },
    ),
  );
  for (const row of list) {
    const view = JSON.parse(
      execSync(`gh run view ${row.databaseId} --repo lertivaint/lertivaint --json jobs`, {
        encoding: "utf8",
      }),
    );
    const job = view.jobs?.find((j) => j.name?.includes("vitrin-macos-unsigned-dmg"));
    if (job?.conclusion === "success") return row.databaseId;
  }
  return null;
}

const id = runId ?? findRunWithDmg();
if (!id) {
  console.error("[fetch-vitrin-macos] no successful rust-matrix vitrin job yet");
  process.exit(1);
}

execSync(`gh run download ${id} --repo lertivaint/lertivaint --dir dist --name vitrin-macos-unsigned-dmg`, {
  stdio: "inherit",
});

const dmg = readdirSync("dist").find((f) => f.endsWith(".dmg"));
if (!dmg) {
  console.error("[fetch-vitrin-macos] no .dmg in dist/");
  process.exit(1);
}
console.log(`[fetch-vitrin-macos] ${dmg} (run ${id})`);
console.log(path.join("dist", dmg));