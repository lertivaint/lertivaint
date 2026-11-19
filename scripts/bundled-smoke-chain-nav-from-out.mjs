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

export function previewThumbnailFullFrame(text) {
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
  const text = process.argv[2]
    ? readFileSync(process.argv[2], "utf8")
    : readFileSync(0, "utf8");
  process.stdout.write(chainNavOkFromSmokeText(text) ? "ok" : "skip");
}

if (fileURLToPath(import.meta.url) === fileURLToPath(new URL(process.argv[1], "file:"))) {
  main();
}