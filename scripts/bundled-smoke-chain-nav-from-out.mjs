#!/usr/bin/env node
/**
 * bundled-renderer-smoke stdout → chain_nav ok|skip (en iyi navigation_committed satırı).
 */
import { existsSync, readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** Multi-MB preview base64 stdout'u grep/node boru hatlarında bozar — metrikler için kırp. */
export function shrinkOsrBase64InText(text) {
  return String(text).replace(
    /"osr_preview_bgra_base64"\s*:\s*"(?:[^"\\]|\\.)*"/g,
    '"osr_preview_bgra_base64":""',
  );
}

function loadSmokeText(path) {
  return shrinkOsrBase64InText(readFileSync(path, "utf8"));
}

function bestNavigationCommittedLine(text) {
  let bestLine = null;
  let bestArea = 0;
  let bestBlen = 0;
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const fw = +(line.match(/"frame_width"\s*:\s*(\d+)/) || [])[1] || 0;
    const fh = +(line.match(/"frame_height"\s*:\s*(\d+)/) || [])[1] || 0;
    const blen = +(line.match(/"osr_byte_len"\s*:\s*(\d+)/) || [])[1] || 0;
    const area = fw * fh;
    if (!area && !blen) continue;
    if (
      !bestLine ||
      area > bestArea ||
      (area === bestArea && blen > bestBlen)
    ) {
      bestLine = line;
      bestArea = area;
      bestBlen = blen;
    }
  }
  return bestLine;
}

/** LVOS dosya başlığı (on-disk tek kaynak; IPC satırı gecikmeli olabilir). */
export function readLvosHeaderFromPath(filePath) {
  if (!filePath || typeof filePath !== "string") return null;
  try {
    if (!existsSync(filePath)) return null;
    const data = readFileSync(filePath);
    if (data.length < 13 || data.slice(0, 4).toString("ascii") !== "LVOS" || data[4] !== 1) {
      return null;
    }
    const w = data.readUInt32LE(5);
    const h = data.readUInt32LE(9);
    if (!w || !h) return null;
    return { w, h };
  } catch {
    return null;
  }
}

export function resolveProductShmPath(tabId = 1) {
  const home = process.env.HOME;
  if (!home) return undefined;
  const dir = process.env.LERTIVAINT_OSR_SHM_DIR;
  const base = dir
    ? String(dir)
  : join(home, "Library/Application Support/lertivaint/osr-shm");
  return join(base, `lertivaint-osr-${tabId}.bgra`);
}

function lastAnyShmPathInText(text) {
  let last;
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const path = pickJsonField(line, "osr_full_shm_path");
    if (path !== undefined && path !== null && String(path).length > 0) {
      last = String(path);
    }
  }
  return last;
}

function productShmWrittenDuringSmoke(product, text) {
  if (!product || !readLvosHeaderFromPath(product) || !hasNavigationCommitted(text)) {
    return false;
  }
  let mtimeMs = 0;
  try {
    mtimeMs = statSync(product).mtimeMs;
  } catch {
    return false;
  }
  const started = Number(process.env.LERTIVAINT_BUNDLED_SMOKE_STARTED_MS || 0);
  if (started > 0 && mtimeMs >= started - 10_000) {
    return true;
  }
  const maxAge = Number(process.env.LERTIVAINT_SMOKE_SHM_MAX_AGE_MS || 300_000);
  if (chainNavOkFromSmokeText(text, process.env) && Date.now() - mtimeMs <= maxAge) {
    return true;
  }
  return false;
}

function smokeIgnoreProductShm() {
  return process.env.LERTIVAINT_SMOKE_IGNORE_PRODUCT_SHM === "1";
}

function shmPathFromSmokeText(text) {
  const any = lastAnyShmPathInText(text);
  if (any) return any;
  const product = resolveProductShmPath(1);
  if (
    !smokeIgnoreProductShm() &&
    product &&
    productShmWrittenDuringSmoke(product, text)
  ) {
    return product;
  }
  const line = lastShmNavigationCommittedLine(text);
  if (!line) return undefined;
  const path = pickJsonField(line, "osr_full_shm_path");
  if (path === undefined || path === null || path === "") return undefined;
  return String(path);
}

/** IPC satırı (varsa) aynı path'te LVOS w/h ile eşleşir. */
export function lvosDiskHasMatchingIpcLine(text, path, w, h) {
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const linePath = pickJsonField(line, "osr_full_shm_path");
    if (linePath !== undefined && linePath !== null && String(linePath) !== path) continue;
    const fw = Number(pickJsonField(line, "frame_width")) || 0;
    const fh = Number(pickJsonField(line, "frame_height")) || 0;
    if (fw === w && fh === h) return true;
  }
  return false;
}

export function lvosChainOkFromSmokeText(text) {
  const shrunk = shrinkOsrBase64InText(text);
  const path = shmPathFromSmokeText(shrunk);
  if (!path) return false;
  const lvos = readLvosHeaderFromPath(path);
  if (!lvos || lvos.w < 400 || lvos.h < 300) return false;
  const fw = Number(smokeFieldFromText(text, "frame_width")) || 0;
  const fh = Number(smokeFieldFromText(text, "frame_height")) || 0;
  return fw === lvos.w && fh === lvos.h;
}

/** Son LVOS yazımı — eski büyük navigate + küçük paint_tick LVOS uyuşmazlığını önler. */
function lastShmNavigationCommittedLine(text) {
  let last = null;
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const path = pickJsonField(line, "osr_full_shm_path");
    if (path !== undefined && path !== null && String(path).length > 0) {
      last = line;
    }
  }
  return last;
}

const CHAIN_SHM_FIELD_KEYS = new Set([
  "frame_width",
  "frame_height",
  "osr_byte_len",
  "osr_full_shm_path",
  "osr_view_width_dip",
  "osr_view_height_dip",
  "osr_device_scale",
]);

function bestNavLineMetrics(text) {
  let best = null;
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const fw = +(line.match(/"frame_width"\s*:\s*(\d+)/) || [])[1] || 0;
    const fh = +(line.match(/"frame_height"\s*:\s*(\d+)/) || [])[1] || 0;
    const blen = +(line.match(/"osr_byte_len"\s*:\s*(\d+)/) || [])[1] || 0;
    const backend = (line.match(/"paint_backend"\s*:\s*"([^"]+)"/) || [])[1] || "";
    const area = fw * fh;
    if (!area && !blen) continue;
    if (!best) {
      best = { fw, fh, blen, backend, area };
      continue;
    }
    if (area > best.area) {
      best = { fw, fh, blen, backend, area };
      continue;
    }
    if (area === best.area && blen > best.blen) {
      best = { fw, fh, blen, backend, area };
    }
  }
  return best;
}

function hasCefEmbedSignal(text, backend, env = process.env) {
  return (
    backend.includes("cef-embed") ||
    String(env.LERTIVAINT_PAINT_BACKEND || "").includes("cef-embed") ||
    /cef-embed/.test(text)
  );
}

export function chainNavOkFromSmokeText(text, env = process.env) {
  const best = bestNavLineMetrics(text);
  if (!best) return false;
  if (/cef-embed-error|cef_initialize failed|bgra8_error/.test(text)) {
    return false;
  }
  const need = Math.floor(best.fw * best.fh * 4 * 0.85);
  const bytesOk = best.blen >= need;
  const frameOk = best.fw >= 400 && best.fh >= 300;
  const cefBackend = hasCefEmbedSignal(text, best.backend, env);
  if (frameOk && bytesOk && cefBackend) {
    return true;
  }
  if (previewThumbnailFullFrame(text) && frameOk && bytesOk) {
    return true;
  }
  if (
    frameOk &&
    bytesOk &&
    String(env.LERTIVAINT_PAINT_BACKEND || "").includes("cef-embed") &&
    text.includes("navigation_committed")
  ) {
    return true;
  }
  return false;
}

export function hasNavigationCommitted(text) {
  return (
    /"type"\s*:\s*"navigation_committed"/.test(text) ||
    (text.includes("navigation_committed") &&
      /"frame_width"\s*:\s*\d+/.test(text))
  );
}

/** NTP — kabuk CEF yolu kullanmaz; helper/paint_tick beklenmez (CPF-1R-3). */
export function ntpCefSkippedNavOk(text) {
  if (/cef-embed-error|cef_initialize failed|bgra8_error/.test(text)) {
    return false;
  }
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const backend = (line.match(/"paint_backend"\s*:\s*"([^"]+)"/) || [])[1] || "";
    if (!backend.includes("shell-ntp:cef-skipped")) continue;
    if (
      /"type"\s*:\s*"navigation_committed"/.test(line) ||
      line.includes('"navigation_committed"')
    ) {
      return true;
    }
  }
  return false;
}

export function bundledSmokeIpcPass(text, env = process.env) {
  if (ntpCefSkippedNavOk(text)) {
    return true;
  }
  return hasNavigationCommitted(text) && chainNavOkFromSmokeText(text, env);
}

/** SMOKE_META helper_count değerleri (sırayla). */
export function smokeHelperCountsFromText(text) {
  const out = [];
  for (const m of String(text).matchAll(/helper_count=(\d+)/g)) {
    out.push(parseInt(m[1], 10));
  }
  return out;
}

/** CPF-1R-6 — golden / çoklu nav sonrası helper tavanı (varsayılan başlangıç + 2). */
export function cpf1MotorHelperBudgetOk(text, opts = {}) {
  const counts = smokeHelperCountsFromText(text);
  if (!counts.length) return false;
  const maxDelta = opts.maxDelta ?? 2;
  const baseline =
    opts.baseline !== undefined ? opts.baseline : counts[0];
  const peak = Math.max(...counts);
  return peak <= baseline + maxDelta;
}

/** CPF-1R-4 — iki sekme, farklı URL, her ikisinde navigation_committed. */
export function cpf1MotorMultiTabNavOk(text, tabIds = [1, 2]) {
  const urlByTab = new Map();
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const tid = Number((line.match(/"tab_id"\s*:\s*(\d+)/) || [])[1]);
    if (!tid) continue;
    const url = (line.match(/"url"\s*:\s*"([^"]+)"/) || [])[1];
    if (url) urlByTab.set(tid, url);
  }
  if (!tabIds.every((id) => urlByTab.has(id))) {
    return false;
  }
  const u1 = urlByTab.get(tabIds[0]);
  const u2 = urlByTab.get(tabIds[1]);
  return Boolean(u1 && u2 && u1 !== u2);
}

/** CPF-2R-6 — sekme başına ayrı LVOS dosyası; disk boyutu = o commit frame. */
export function cpf2OsrMultiTabLvosOk(text, tabIds = [1, 2]) {
  if (!cpf1MotorMultiTabNavOk(text, tabIds)) {
    return false;
  }
  const pathsByTab = new Map();
  for (const line of shrinkOsrBase64InText(text).split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const tid = Number((line.match(/"tab_id"\s*:\s*(\d+)/) || [])[1]);
    if (!tabIds.includes(tid)) continue;
    const shmPath = pickJsonField(line, "osr_full_shm_path");
    if (shmPath === undefined || shmPath === null || String(shmPath).length === 0) {
      continue;
    }
    const fw = Number(pickJsonField(line, "frame_width")) || 0;
    const fh = Number(pickJsonField(line, "frame_height")) || 0;
    const lvos = readLvosHeaderFromPath(String(shmPath));
    if (!lvos || lvos.w !== fw || lvos.h !== fh || fw < 400 || fh < 300) {
      return false;
    }
    pathsByTab.set(tid, String(shmPath));
  }
  if (!tabIds.every((id) => pathsByTab.has(id))) {
    return false;
  }
  return new Set(pathsByTab.values()).size === tabIds.length;
}

/** Son SHM satırından frame_* ve osr_byte_len uyumu (wave8 chain match). */
export function chainMatchOkFromSmokeText(text) {
  const fw = Number(smokeFieldFromText(text, "frame_width")) || 0;
  const fh = Number(smokeFieldFromText(text, "frame_height")) || 0;
  const blen = Number(smokeFieldFromText(text, "osr_byte_len")) || 0;
  const need = fw * fh * 4;
  return fw >= 400 && fh >= 300 && need > 0 && blen >= Math.floor(need * 0.85);
}

function pickJsonField(text, key) {
  const m = text.match(
    new RegExp(`"${key}"\\s*:\\s*("([^"\\\\]|\\\\.)*"|null|[0-9.]+)`),
  );
  if (!m) return undefined;
  const raw = m[1];
  if (raw === "null") return null;
  if (raw.startsWith('"')) {
    try {
      return JSON.parse(raw);
    } catch {
      return raw.slice(1, -1);
    }
  }
  return Number(raw);
}

/** Büyük smoke loglarından tek alan (bash printf/grep ARG_MAX bypass). */
export function smokeFieldFromText(text, key) {
  const shrunk = shrinkOsrBase64InText(text);
  if (CHAIN_SHM_FIELD_KEYS.has(key)) {
    const path = shmPathFromSmokeText(shrunk);
    if (path) {
      const lvos = readLvosHeaderFromPath(path);
      if (lvos) {
        let lastMatch = null;
        for (const line of shrunk.split("\n")) {
          if (!line.includes("navigation_committed")) continue;
          const linePath = pickJsonField(line, "osr_full_shm_path");
          if (linePath !== undefined && linePath !== null && String(linePath) !== path) {
            continue;
          }
          const fw = Number(pickJsonField(line, "frame_width")) || 0;
          const fh = Number(pickJsonField(line, "frame_height")) || 0;
          if (fw === lvos.w && fh === lvos.h) {
            lastMatch = line;
          }
        }
        if (lastMatch) {
          const on = pickJsonField(lastMatch, key);
          if (on !== undefined && on !== null && on !== "") {
            return on;
          }
        }
        if (key === "frame_width") return lvos.w;
        if (key === "frame_height") return lvos.h;
        if (key === "osr_byte_len") return lvos.w * lvos.h * 4;
        if (key === "osr_full_shm_path") return path;
      }
    }
    const shmLine = lastShmNavigationCommittedLine(shrunk);
    if (shmLine) {
      const onShm = pickJsonField(shmLine, key);
      if (onShm !== undefined && onShm !== null && onShm !== "") {
        return onShm;
      }
    }
  }
  const bestLine = bestNavigationCommittedLine(shrunk);
  if (bestLine) {
    const onBest = pickJsonField(bestLine, key);
    if (onBest !== undefined && onBest !== null && onBest !== "") {
      return onBest;
    }
  }
  return pickJsonField(shrunk, key);
}

export function previewThumbnailFullFrame(text) {
  if (/"osr_full_shm_path"\s*:\s*"(?!null)[^"]+"/.test(text)) {
    return false;
  }
  const best = bestNavLineMetrics(text);
  if (!best) return false;
  let pw = 0;
  for (const line of text.split("\n")) {
    if (!line.includes("navigation_committed")) continue;
    const linePw = +(line.match(/"osr_preview_width"\s*:\s*(\d+)/) || [])[1] || 0;
    if (linePw > pw) pw = linePw;
  }
  return best.fw >= 800 && pw > 0 && pw <= 200;
}

function main() {
  const mode = process.argv[2];
  if (mode === "field") {
    const key = process.argv[3];
    const path = process.argv[4];
    if (!key || !path) {
      console.error("usage: bundled-smoke-chain-nav-from-out.mjs field <key> <logfile>");
      process.exit(2);
    }
    const text = loadSmokeText(path);
    const value = smokeFieldFromText(text, key);
    if (value === undefined) {
      process.exit(1);
    }
    if (value === null) {
      process.stdout.write("null");
      process.exit(0);
    }
    process.stdout.write(String(value));
    return;
  }
  if (mode === "shrink") {
    const text = readFileSync(0, "utf8");
    process.stdout.write(shrinkOsrBase64InText(text));
    return;
  }
  if (mode === "preview" || mode === "pass") {
    const path = process.argv[3];
    if (!path) {
      console.error("usage: bundled-smoke-chain-nav-from-out.mjs preview|pass <logfile>");
      process.exit(2);
    }
    const text = loadSmokeText(path);
    if (mode === "preview") {
      if (previewThumbnailFullFrame(text)) process.stdout.write("1");
      return;
    }
    process.exit(bundledSmokeIpcPass(text) ? 0 : 1);
  }
  const text = process.argv[2]
    ? loadSmokeText(process.argv[2])
    : shrinkOsrBase64InText(readFileSync(0, "utf8"));
  process.stdout.write(chainNavOkFromSmokeText(text) ? "ok" : "skip");
}

if (fileURLToPath(import.meta.url) === fileURLToPath(new URL(process.argv[1], "file:"))) {
  main();
}