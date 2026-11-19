#!/usr/bin/env node
/**
 * bundled-renderer-smoke stdout → chain_nav ok|skip (en iyi navigation_committed satırı).
 */
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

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

export function chainNavOkFromSmokeText(text, env = process.env) {
  const best = bestNavLineMetrics(text);
  if (!best) return false;
  const need = Math.floor(best.fw * best.fh * 4 * 0.85);
  const cefBackend =
    best.backend.includes("cef-embed") ||
    String(env.LERTIVAINT_PAINT_BACKEND || "").includes("cef-embed") ||
    /cef-embed/.test(text);
  return (
    best.fw >= 400 &&
    best.fh >= 300 &&
    best.blen >= need &&
    cefBackend &&
    !/cef-embed-error|cef_initialize failed|bgra8_error/.test(text)
  );
}

export function previewThumbnailFullFrame(text) {
  const best = bestNavLineMetrics(text);
  if (!best) return false;
  const pw = +(text.match(/"osr_preview_width"\s*:\s*(\d+)/) || [])[1] || 0;
  return best.fw >= 800 && pw > 0 && pw <= 200;
}

function main() {
  const text = process.argv[2]
    ? readFileSync(process.argv[2], "utf8")
    : readFileSync(0, "utf8");
  process.stdout.write(chainNavOkFromSmokeText(text) ? "ok" : "skip");
}

if (fileURLToPath(import.meta.url) === fileURLToPath(new URL(process.argv[1], "file:"))) {
  main();
}