#!/usr/bin/env node
/** Linux CI: Intel vs arm64 matris scriptlerinde P100 wave9 kapıları. */
import { readFileSync } from "node:fs";

const errors = [];

function mustInclude(path, needle, label) {
  const text = readFileSync(path, "utf8");
  if (!text.includes(needle)) {
    errors.push(`${path}: missing ${label}`);
  }
}

mustInclude(
  "scripts/osr-p100-smoke-asserts.env.sh",
  "v43-osr-parity-p100-wave9",
  "wave9 smoke contract id",
);
mustInclude(
  "scripts/osr-p100-smoke-asserts.env.sh",
  "LERTIVAINT_SMOKE_ASSERT_OSR_DPR",
  "DPR assert default",
);
mustInclude(
  "scripts/osr-p100-smoke-asserts.env.sh",
  "LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME",
  "non-blank assert default",
);

mustInclude(
  "scripts/mac-explorer-osr-parity-matrix.sh",
  "osr-p100-smoke-asserts.env.sh",
  "matrix sources p100 asserts",
);
mustInclude(
  "scripts/mac-explorer-osr-parity-matrix.sh",
  "intel_big_sur_embedded",
  "Intel profile",
);
mustInclude(
  "scripts/mac-explorer-osr-parity-matrix.sh",
  "apple_silicon_compositor",
  "Apple Silicon profile",
);
mustInclude(
  "scripts/mac-explorer-app-osr-e2e-smoke.sh",
  "osr-p100-smoke-asserts.env.sh",
  "e2e sources p100 asserts",
);
mustInclude(
  "scripts/mac-explorer-app-osr-e2e-smoke.sh",
  "LERTIVAINT_INTEL_GUI_SMOKE_CHAIN_ONLY",
  "Intel GUI smoke waiver",
);

const matrix = readFileSync("scripts/mac-explorer-osr-parity-matrix.sh", "utf8");
if (!/LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE.*0/.test(matrix) || !matrix.includes("x86_64")) {
  errors.push("mac-explorer-osr-parity-matrix.sh: Intel must disable compositor assert");
}

if (errors.length) {
  console.error("verify-osr-p100-parity-matrix: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-osr-p100-parity-matrix: ok");