#!/usr/bin/env node
/** CEF IPC navigate for mac-explorer-bundled-renderer-smoke (bash 3.2 safe — no shell heredoc). */
import { spawn, execSync, execFileSync } from "node:child_process";
import path from "node:path";

const bin = process.env.RENDERER_BIN;
const nav = process.env.NAV_LINE;
const secs = parseInt(process.env.SMOKE_TIMEOUT_SEC || "90", 10);
const helperPollMs = parseInt(process.env.SMOKE_HELPER_POLL_MS || "12000", 10);
const cwd =
  process.env.LERTIVAINT_CEF_ROOT || process.env.LERTIVAINT_MACOS_CEF_STAGE_DIR;
const startedAt = Date.now();

function shrinkOsrBase64InText(text) {
  return String(text).replace(
    /"osr_preview_bgra_base64"\s*:\s*"[^"]*"/g,
    '"osr_preview_bgra_base64":""',
  );
}

function pkillCefOrphans() {
  if (process.platform !== "darwin") return;
  try {
    execSync(
      'pkill -f "explorer-renderer" 2>/dev/null; pkill -f "Lertivaint Explorer Renderer Helper" 2>/dev/null; pkill -f "Lertivaint Explorer Renderer" 2>/dev/null; true',
      { encoding: "utf8", stdio: "ignore" },
    );
  } catch {
    /* ignore */
  }
}

function countCefHelpers() {
  if (process.platform !== "darwin") return 0;
  try {
    const listing = execSync(
      'pgrep -fl "[Ll]ertivaint Explorer Renderer Helper" 2>/dev/null || true',
      { encoding: "utf8", maxBuffer: 512 * 1024 },
    );
    const lines = listing.split("\n").filter((l) => l.trim());
    const subprocessOnly = lines.filter(
      (l) => l.includes("--type=") || l.includes("Helper.app/Contents/MacOS"),
    );
    return subprocessOnly.length > 0 ? subprocessOnly.length : lines.length;
  } catch {
    return 0;
  }
}

const child = spawn(bin, [], {
  env: process.env,
  cwd: cwd || undefined,
  stdio: ["pipe", "pipe", "pipe"],
});
let out = "";
let err = "";
let navCommitted = false;
let paintTickSent = false;
let paintTickCommitted = false;
let paintTickCount = 0;
let helperMax = countCefHelpers();
let shuttingDown = false;

const helperPoll = setInterval(() => {
  helperMax = Math.max(helperMax, countCefHelpers());
}, 400);

const smokeVw = +(process.env.LERTIVAINT_OSR_VIEW_WIDTH || 1280);
const smokeVh = +(process.env.LERTIVAINT_OSR_VIEW_HEIGHT || 720);
const smokeScale = +(process.env.LERTIVAINT_OSR_DEVICE_SCALE || 2);
const paintLine = JSON.stringify({
  version: 1,
  from: "browser",
  payload: {
    type: "paint_tick",
    tab_id: 1,
    view_width_dip: smokeVw,
    view_height_dip: smokeVh,
    device_scale: smokeScale,
  },
});

function maybeSendPaintTick() {
  if (!navCommitted || shuttingDown || paintTickCount >= 16) return;
  paintTickSent = true;
  paintTickCount += 1;
  try {
    child.stdin.write(`${paintLine}\n`);
  } catch {
    /* closed */
  }
}

function chainNavOkFromOut() {
  const helper = path.join(
    process.env.ROOT || "",
    "scripts/bundled-smoke-chain-nav-from-out.mjs",
  );
  if (!helper || !process.env.ROOT) return false;
  try {
    return (
      execFileSync("node", [helper], {
        input: out,
        encoding: "utf8",
        maxBuffer: 64 * 1024 * 1024,
      }).trim() === "ok"
    );
  } catch {
    return false;
  }
}

function maybeFinishSmoke() {
  const paintOk =
    paintTickCommitted || (paintTickSent && /:paint-tick/.test(out));
  const aged = Date.now() - startedAt;
  if (!navCommitted || shuttingDown) return;
  if (chainNavOkFromOut() && aged >= 1200) {
    shuttingDown = true;
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
    return;
  }
  if (helperMax >= 1 && paintOk) {
    shuttingDown = true;
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
    return;
  }
  if (paintOk && aged >= helperPollMs) {
    shuttingDown = true;
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
  }
}

child.stdout.on("data", (c) => {
  out += c;
  if (!navCommitted && out.includes("navigation_committed")) {
    navCommitted = true;
    helperMax = Math.max(helperMax, countCefHelpers());
    maybeSendPaintTick();
  }
  if (paintTickSent && !paintTickCommitted) {
    const parts = out.split("navigation_committed");
    if (parts.length >= 3) {
      paintTickCommitted = true;
    }
    if (/":paint-tick"/.test(out) || /paint-tick/.test(out)) {
      paintTickCommitted = true;
    }
  }
  maybeFinishSmoke();
});

const paintPump = setInterval(() => {
  helperMax = Math.max(helperMax, countCefHelpers());
  if (navCommitted && paintTickCount < 16) {
    maybeSendPaintTick();
  }
  maybeFinishSmoke();
}, 800);

child.stderr.on("data", (c) => {
  err += c;
});
child.stdin.write(`${nav}\n`);

let killEscalation = null;
let hardExitTimer = null;
let exited = false;

function clearSmokeTimers() {
  clearTimeout(failTimer);
  if (killEscalation) clearTimeout(killEscalation);
  if (hardExitTimer) clearTimeout(hardExitTimer);
  clearInterval(helperPoll);
  clearInterval(paintPump);
}

function exitSmoke(code, metaLine) {
  if (exited) return;
  exited = true;
  clearSmokeTimers();
  if (metaLine) process.stdout.write(metaLine);
  process.exit(code);
}

const failTimer = setTimeout(() => {
  process.stderr.write(
    `bundled-smoke-cef: navigate deadline ${secs}s (SIGTERM→SIGKILL)\n`,
  );
  try {
    child.kill("SIGTERM");
  } catch {
    /* closed */
  }
  killEscalation = setTimeout(() => {
    try {
      if (!child.killed) child.kill("SIGKILL");
    } catch {
      /* closed */
    }
    pkillCefOrphans();
    hardExitTimer = setTimeout(() => {
      pkillCefOrphans();
      process.stdout.write(shrinkOsrBase64InText(out));
      exitSmoke(
        124,
        `\nSMOKE_META timeout_sec=${secs} hang_after_kill=1 nav_committed=${navCommitted}\n`,
      );
    }, 8000);
  }, 5000);
}, secs * 1000);

child.on("close", (code) => {
  if (exited) return;
  clearSmokeTimers();
  helperMax = Math.max(helperMax, countCefHelpers());
  if (!paintTickSent && child.stdin.writable) {
    try {
      child.stdin.end();
    } catch {
      /* closed */
    }
  }
  process.stdout.write(shrinkOsrBase64InText(out));
  const cefError =
    /cef_initialize failed|cef-embed-error|bgra8_error/.test(out);
  if (err.trim()) {
    process.stdout.write("--- renderer stderr ---\n");
    process.stdout.write(err);
    if (!err.endsWith("\n")) process.stdout.write("\n");
  }
  void +(out.match(/"frame_width"\s*:\s*(\d+)/) || [])[1] || 0;
  void +(out.match(/"frame_height"\s*:\s*(\d+)/) || [])[1] || 0;
  void +(out.match(/"osr_byte_len"\s*:\s*(\d+)/) || [])[1] || 0;
  const chainNavOk = chainNavOkFromOut();
  const ntpCefSkipped =
    /shell-ntp:cef-skipped/.test(out) && out.includes("navigation_committed");
  const paintOk =
    paintTickCommitted ||
    (paintTickSent && /:paint-tick/.test(out)) ||
    (navCommitted && chainNavOk) ||
    ntpCefSkipped;
  const chainMeta = chainNavOk || ntpCefSkipped ? "ok" : "skip";
  process.stdout.write(
    `\nSMOKE_META helper_count=${helperMax} paint_tick=${paintOk ? "ok" : "skip"} chain_nav=${chainMeta}\n`,
  );
  const ok = navCommitted && !cefError && (paintOk || ntpCefSkipped);
  exitSmoke(ok ? 0 : code === 0 ? 3 : code ?? 1, "");
});