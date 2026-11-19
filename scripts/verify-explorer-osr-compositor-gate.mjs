#!/usr/bin/env node
/** OSR compositor gate IPC + smoke assert contract (Faz 13). */
import { readFileSync } from "node:fs";

const errors = [];

function mustInclude(path, needle, label) {
  const text = readFileSync(path, "utf8");
  if (!text.includes(needle)) {
    errors.push(`${path}: missing ${label}`);
  }
}

mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "shell_osr_compositor_gate",
  "compositor gate command",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "shell_osr_compositor_attach_probe",
  "compositor attach probe",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "production_capable",
  "compositor production capable",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "attach_summary",
  "prime attach summary",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "surface_present_ready",
  "surface present ready probe",
);
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "restoreCompositorPaintFromRender",
  "persist compositor paint path",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE",
  "smoke compositor assert env",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE",
  "smoke compositor capable preset",
);
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "maybeCompositorAttachProbe",
  "live attach probe",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "osr_compositor_production_capable",
  "runtime diag compositor",
);
mustInclude(
  "scripts/mac-explorer-compositor-attach-report.sh",
  "mac-explorer-compositor-attach-report",
  "mac compositor attach report",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION",
  "osr resolution smoke assert",
);

if (errors.length) {
  console.error("verify-explorer-osr-compositor-gate: FAIL");
  for (const e of errors) console.error(" -", e);
  process.exit(1);
}
console.log("verify-explorer-osr-compositor-gate: ok");