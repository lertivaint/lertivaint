#!/usr/bin/env node
/**
 * Parse bundled-renderer-smoke navigation_committed JSON from stdin or file.
 * Reports preview/shm blank ratios and UI reject heuristics (0.0.33+).
 */
import { readFileSync } from "node:fs";

function blankRatio(bgra) {
  const pixels = Math.floor(bgra.length / 4);
  if (!pixels) return 1;
  const step = pixels > 40_000 ? 16 : 1;
  let blank = 0;
  let sampled = 0;
  for (let i = 0; i < pixels; i += step) {
    const s = i * 4;
    const b = bgra[s];
    const g = bgra[s + 1];
    const r = bgra[s + 2];
    const a = bgra[s + 3];
    sampled += 1;
    if (a < 8 || (r < 12 && g < 12 && b < 12)) blank += 1;
  }
  return sampled ? blank / sampled : 1;
}

function parseNavCommitted(text) {
  const idx = text.indexOf('"type":"navigation_committed"');
  if (idx < 0) {
    const line = text
      .split("\n")
      .find((l) => l.includes("navigation_committed") && l.trim().startsWith("{"));
    if (!line) return null;
    return JSON.parse(line);
  }
  const start = text.lastIndexOf("{", idx);
  const end = text.indexOf("}", idx);
  if (start < 0 || end < 0) return null;
  const slice = text.slice(start, end + 1);
  try {
    return JSON.parse(slice);
  } catch {
    const line = text
      .split("\n")
      .find((l) => l.includes("navigation_committed") && l.includes("paint_backend"));
    if (!line) return null;
    return JSON.parse(line.trim());
  }
}

const input = process.argv[2]
  ? readFileSync(process.argv[2], "utf8")
  : readFileSync(0, "utf8");

const root = parseNavCommitted(input);
if (!root?.payload) {
  console.log(JSON.stringify({ ok: false, error: "navigation_committed JSON not found" }, null, 2));
  process.exit(1);
}

const p = root.payload;
let previewBlank = null;
let previewBytes = 0;
if (p.osr_preview_bgra_base64) {
  const raw = Buffer.from(p.osr_preview_bgra_base64, "base64");
  previewBytes = raw.length;
  previewBlank = blankRatio(raw);
}

const report = {
  ok: true,
  url: p.url,
  paint_backend: p.paint_backend,
  frame_width: p.frame_width,
  frame_height: p.frame_height,
  osr_preview_width: p.osr_preview_width,
  osr_preview_height: p.osr_preview_height,
  osr_preview_byte_len: previewBytes,
  osr_preview_blank_ratio: previewBlank,
  ui_would_reject_preview_old: previewBlank != null && previewBlank > 0.92,
  osr_full_shm_path: p.osr_full_shm_path ?? null,
};

console.log(JSON.stringify(report, null, 2));
if (previewBlank != null && previewBlank > 0.92) {
  console.log(
    "NOT: preview blank_ratio>0.92 — eski UI boyamazdı; 0.0.33-osr-live-paint önizlemeyi yine boyar + paint_tick bekler",
  );
}
process.exit(0);