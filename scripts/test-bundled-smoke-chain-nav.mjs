import assert from "node:assert/strict";
import { mkdtempSync, writeFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import {
  bundledSmokeIpcPass,
  ntpCefSkippedNavOk,
  cpf1MotorMultiTabNavOk,
  cpf2OsrMultiTabLvosOk,
  cpf1MotorHelperBudgetOk,
  smokeHelperCountsFromText,
  chainNavOkFromSmokeText,
  chainMatchOkFromSmokeText,
  lvosChainOkFromSmokeText,
  previewThumbnailFullFrame,
  readLvosHeaderFromPath,
  resolveProductShmPath,
  shrinkOsrBase64InText,
  smokeFieldFromText,
} from "./bundled-smoke-chain-nav-from-out.mjs";

const fullNav = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: 2560,
    frame_height: 1440,
    osr_byte_len: 14745600,
    osr_preview_width: 160,
  },
});

const paintTickSkew = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:paint-tick",
    frame_width: 2560,
    frame_height: 1440,
    osr_byte_len: 0,
    osr_preview_width: 160,
  },
});

const oldFirstMatchTrap = `${paintTickSkew}\n${fullNav}`;
assert.equal(
  chainNavOkFromSmokeText(oldFirstMatchTrap, { LERTIVAINT_PAINT_BACKEND: "cef-embed" }),
  true,
  "best line must ignore leading zero-byte_len paint_tick commit",
);

const onlyTick = paintTickSkew;
assert.equal(
  chainNavOkFromSmokeText(onlyTick, { LERTIVAINT_PAINT_BACKEND: "cef-embed" }),
  false,
  "zero-byte_len only tick should not pass",
);

const ntpSkip = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    url: "https://newtab.lertivaint/",
    paint_backend: "shell-ntp:cef-skipped",
    frame_width: 0,
    frame_height: 0,
    osr_byte_len: 0,
  },
});
assert.equal(ntpCefSkippedNavOk(ntpSkip), true, "NTP cef-skipped passes without frame");
assert.equal(bundledSmokeIpcPass(ntpSkip), true, "bundled ipc pass includes NTP skip");

const multiTab = `${JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    tab_id: 1,
    url: "https://example.com/",
    paint_backend: "mock",
    frame_width: 800,
    frame_height: 600,
    osr_byte_len: 1920000,
  },
})}\n${JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    tab_id: 2,
    url: "https://httpbin.org/html",
    paint_backend: "mock",
    frame_width: 800,
    frame_height: 600,
    osr_byte_len: 1920000,
  },
})}`;
assert.equal(cpf1MotorMultiTabNavOk(multiTab), true, "multi-tab two urls committed");

const lvosDir = mkdtempSync(join(tmpdir(), "cpf2-lvos-"));
const p1 = join(lvosDir, "lertivaint-osr-1.bgra");
const p2 = join(lvosDir, "lertivaint-osr-2.bgra");
writeFileSync(
  p1,
  (() => {
    const header = Buffer.alloc(13);
    header.write("LVOS", 0, 4, "ascii");
    header.writeUInt8(1, 4);
    header.writeUInt32LE(800, 5);
    header.writeUInt32LE(600, 9);
    return Buffer.concat([header, Buffer.alloc(800 * 600 * 4, 0)]);
  })(),
);
writeFileSync(
  p2,
  (() => {
    const header = Buffer.alloc(13);
    header.write("LVOS", 0, 4, "ascii");
    header.writeUInt8(1, 4);
    header.writeUInt32LE(640, 5);
    header.writeUInt32LE(480, 9);
    return Buffer.concat([header, Buffer.alloc(640 * 480 * 4, 0)]);
  })(),
);
const multiTabLvos = `${JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    tab_id: 1,
    url: "https://example.com/",
    frame_width: 800,
    frame_height: 600,
    osr_full_shm_path: p1,
  },
})}\n${JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    tab_id: 2,
    url: "https://httpbin.org/html",
    frame_width: 640,
    frame_height: 480,
    osr_full_shm_path: p2,
  },
})}`;
assert.equal(cpf2OsrMultiTabLvosOk(multiTabLvos), true, "cpf2 multi-tab per-tab lvos");

assert.equal(
  previewThumbnailFullFrame(oldFirstMatchTrap),
  true,
  "preview thumbnail full frame hint",
);

assert.equal(
  chainNavOkFromSmokeText(oldFirstMatchTrap, { LERTIVAINT_PAINT_BACKEND: "cef-embed" }),
  true,
  "preview thumbnail path counts as chain ok",
);

const hugeB64 = "A".repeat(500_000);
const hugeOut = `${JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: 2560,
    frame_height: 1440,
    osr_byte_len: 14745600,
    osr_preview_width: 160,
    osr_preview_bgra_base64: hugeB64,
    osr_full_shm_path: "/tmp/lertivaint-osr-1.bgra",
  },
})}\nSMOKE_META helper_count=0 paint_tick=skip chain_nav=skip\n`;
assert.equal(
  smokeFieldFromText(shrinkOsrBase64InText(hugeOut), "osr_full_shm_path"),
  "/tmp/lertivaint-osr-1.bgra",
  "field parse from huge stdout",
);
assert.equal(
  chainNavOkFromSmokeText(shrinkOsrBase64InText(hugeOut), { LERTIVAINT_PAINT_BACKEND: "cef-embed" }),
  true,
  "shrink base64 before metrics",
);
assert.equal(bundledSmokeIpcPass(shrinkOsrBase64InText(hugeOut), { LERTIVAINT_PAINT_BACKEND: "cef-embed" }), true);

const shrinkCli = execFileSync(
  "node",
  [join(dirname(fileURLToPath(import.meta.url)), "bundled-smoke-chain-nav-from-out.mjs"), "shrink"],
  { input: hugeOut, encoding: "utf8" },
);
assert.ok(
  shrinkCli.includes('"osr_preview_bgra_base64":""'),
  "shrink mode stdin strips preview base64",
);
assert.equal(smokeFieldFromText(shrinkCli, "osr_full_shm_path"), "/tmp/lertivaint-osr-1.bgra");

const logDir = mkdtempSync(join(tmpdir(), "bundled-smoke-"));
const logPath = join(logDir, "out.log");
writeFileSync(logPath, hugeOut);
const repoRoot = join(dirname(fileURLToPath(import.meta.url)), "..");
execFileSync(
  "node",
  [join(repoRoot, "scripts/bundled-smoke-chain-nav-from-out.mjs"), "pass", logPath],
  { stdio: "pipe" },
);
const fieldShm = execFileSync(
  "node",
  [join(repoRoot, "scripts/bundled-smoke-chain-nav-from-out.mjs"), "field", "osr_full_shm_path", logPath],
  { encoding: "utf8" },
).trim();
assert.equal(fieldShm, "/tmp/lertivaint-osr-1.bgra", "field CLI from log file");

const earlyFull = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: 2560,
    frame_height: 1440,
    osr_byte_len: 14745600,
    osr_full_shm_path: "/tmp/lertivaint-osr-1.bgra",
  },
});
const laterPaintTickShm = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:paint-tick",
    frame_width: 1200,
    frame_height: 598,
    osr_byte_len: 2870400,
    osr_full_shm_path: "/tmp/lertivaint-osr-1.bgra",
  },
});
const resizeLog = `${earlyFull}\n${laterPaintTickShm}`;
assert.equal(
  smokeFieldFromText(resizeLog, "frame_width"),
  1200,
  "chain fields follow last shm write not max-area navigate",
);
assert.equal(smokeFieldFromText(resizeLog, "frame_height"), 598);

const dprNav = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: 2560,
    frame_height: 1440,
    osr_byte_len: 14745600,
    osr_full_shm_path: "/tmp/lertivaint-osr-1.bgra",
    osr_view_width_dip: 1280,
    osr_view_height_dip: 720,
    osr_device_scale: 2,
  },
});
assert.equal(smokeFieldFromText(dprNav, "osr_view_width_dip"), 1280);

assert.equal(chainMatchOkFromSmokeText(dprNav), true, "chain match on aligned commit");

function packLvos(w, h) {
  const header = Buffer.alloc(13);
  header.write("LVOS", 0, 4, "ascii");
  header.writeUInt8(1, 4);
  header.writeUInt32LE(w, 5);
  header.writeUInt32LE(h, 9);
  return Buffer.concat([header, Buffer.alloc(w * h * 4, 0xff)]);
}

const skewPath = join(logDir, "skew.bgra");
writeFileSync(skewPath, packLvos(1200, 598));
const staleIpcShm = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: 2560,
    frame_height: 1440,
    osr_byte_len: 14745600,
    osr_full_shm_path: skewPath,
  },
});
assert.equal(
  smokeFieldFromText(staleIpcShm, "frame_width"),
  1200,
  "on-disk LVOS overrides stale IPC frame dims",
);
assert.equal(smokeFieldFromText(staleIpcShm, "frame_height"), 598);
assert.equal(lvosChainOkFromSmokeText(staleIpcShm), true);
assert.deepEqual(readLvosHeaderFromPath(skewPath), { w: 1200, h: 598 });

const ipcNoPath = JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: 1200,
    frame_height: 598,
    osr_byte_len: 2870400,
  },
});
process.env.LERTIVAINT_OSR_SHM_DIR = logDir;
process.env.LERTIVAINT_BUNDLED_SMOKE_STARTED_MS = String(Date.now() - 1000);
const tab1 = resolveProductShmPath(1);
writeFileSync(tab1, packLvos(640, 400));
assert.equal(
  smokeFieldFromText(ipcNoPath, "osr_full_shm_path"),
  tab1,
  "product tab-1 LVOS when IPC omits path",
);

const dprLogPath = join(logDir, "dpr.log");
const dprBody = `${JSON.stringify({
  version: 1,
  from: "renderer",
  payload: {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: 2560,
    frame_height: 1440,
    osr_byte_len: 14745600,
    osr_view_width_dip: 1280,
    osr_view_height_dip: 720,
    osr_device_scale: 2,
  },
})}\n`;
writeFileSync(dprLogPath, dprBody);
writeFileSync(tab1, packLvos(1200, 598));
process.env.LERTIVAINT_BUNDLED_SMOKE_STARTED_MS = String(Date.now() - 1000);
const dprOut = execFileSync(
  "node",
  [join(repoRoot, "scripts/bundled-dpr-viewport-assert.mjs"), dprLogPath],
  { encoding: "utf8", env: process.env },
).trim();
assert.equal(dprOut, "1", "DPR lvos-primary accepts 1200×598 vs 1280×720@2 hint");

const helperMeta =
  "line1\nSMOKE_META helper_count=1 paint_tick=ok\nline2\nSMOKE_META helper_count=2 paint_tick=ok\n";
assert.deepEqual(smokeHelperCountsFromText(helperMeta), [1, 2]);
assert.equal(cpf1MotorHelperBudgetOk(helperMeta), true);
assert.equal(
  cpf1MotorHelperBudgetOk("SMOKE_META helper_count=0\nSMOKE_META helper_count=5\n"),
  false,
);

console.log("test-bundled-smoke-chain-nav: ok");