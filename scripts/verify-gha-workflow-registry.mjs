#!/usr/bin/env node
/**
 * Detect orphaned GitHub Actions workflow id path BuildFailed (startup_failure ghost).
 * Optional: set GITHUB_REPOSITORY + GH_TOKEN for live API probe.
 */
import { execSync } from "node:child_process";

const ORPHAN_ID = 417438317;

function probe() {
  const repo = process.env.GITHUB_REPOSITORY || process.env.GH_REPO;
  const token = process.env.GH_TOKEN || process.env.GITHUB_TOKEN;
  if (!repo || !token) {
    console.log(
      "verify-gha-workflow-registry: skip live probe (set GH_TOKEN + GITHUB_REPOSITORY)",
    );
    return 0;
  }
  let json;
  try {
    json = execSync(`gh api "repos/${repo}/actions/workflows/${ORPHAN_ID}"`, {
      encoding: "utf8",
      stdio: ["pipe", "pipe", "pipe"],
    });
  } catch {
    console.log("verify-gha-workflow-registry: orphan workflow not visible (ok)");
    return 0;
  }
  const wf = JSON.parse(json);
  if (wf.path === "BuildFailed" && wf.state === "deleted") {
    console.error(
      `verify-gha-workflow-registry: orphaned workflow id ${ORPHAN_ID} (path BuildFailed) — see docs/GHA_STARTUP_FAILURE.md`,
    );
    return 1;
  }
  console.log("verify-gha-workflow-registry: no BuildFailed orphan");
  return 0;
}

process.exit(probe());