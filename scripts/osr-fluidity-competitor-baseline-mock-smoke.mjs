#!/usr/bin/env node
/** CPF-3R-4 — competitor baseline mock (CI). */
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf3-fluidity-competitor-rubric-v1.json"), "utf8"),
);

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-competitor-rubric.mjs")], {
  stdio: "inherit",
  cwd: root,
});

if (fixture.contract !== "cpf3-fluidity-competitor-rubric-v1") {
  console.error("osr-fluidity-competitor-baseline-mock-smoke: FAIL contract");
  process.exit(1);
}

if (process.platform === "darwin") {
  execFileSync(
    "cargo",
    ["test", "-p", "explorer-desktop", "cpf3_competitor_rubric", "--quiet"],
    { stdio: "inherit", cwd: root },
  );
} else {
  execFileSync("cargo", ["test", "-p", "lertiva-bridge", "fluidity_competitor_gate", "--quiet"], {
    stdio: "inherit",
    cwd: root,
  });
}

console.log(
  `osr-fluidity-competitor-baseline-mock-smoke: scenarios=${fixture.rubric_scenario_count} profiles=${fixture.profiles.length}`,
);
console.log("osr-fluidity-competitor-baseline-mock-smoke: ok");