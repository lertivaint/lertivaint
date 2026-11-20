#!/usr/bin/env node
/**
 * frame_width ≈ viewport_dip × device_scale (strict), or LVOS-primary when CEF
 * paint grid differs from hinted viewport (embedded / budget downscale).
 */
import { readFileSync } from "node:fs";
import {
  readLvosHeaderFromPath,
  smokeFieldFromText,
  shrinkOsrBase64InText,
} from "./bundled-smoke-chain-nav-from-out.mjs";

function paintPixelDims(vw, vh, scale) {
  const s = Math.min(3, Math.max(1, scale));
  return [
    Math.max(1, Math.round(vw * s)),
    Math.max(1, Math.round(vh * s)),
  ];
}

function frameMatchesViewport(fw, fh, vw, vh, scale, slack) {
  const [ew, eh] = paintPixelDims(vw, vh, scale);
  return Math.abs(fw - ew) <= slack && Math.abs(fh - eh) <= slack;
}

function lvosPrimaryViewportOk(fw, fh, vw, vh, scale) {
  const [ew, eh] = paintPixelDims(vw, vh, scale);
  if (!ew || !eh) return false;
  const areaRatio = (fw * fh) / (ew * eh);
  return (
    fw >= 400 &&
    fh >= 300 &&
    areaRatio >= 0.12 &&
    areaRatio <= 1.1 &&
    fw <= ew + 64 &&
    fh <= eh + 64
  );
}

const path = process.argv[2];
if (!path) {
  process.exit(2);
}
const text = shrinkOsrBase64InText(readFileSync(path, "utf8"));
const fw = Number(smokeFieldFromText(text, "frame_width")) || 0;
const fh = Number(smokeFieldFromText(text, "frame_height")) || 0;
let vw = Number(smokeFieldFromText(text, "osr_view_width_dip")) || 0;
let vh = Number(smokeFieldFromText(text, "osr_view_height_dip")) || 0;
let scale = Number(smokeFieldFromText(text, "osr_device_scale")) || 0;
if (!vw) vw = Number(process.env.LERTIVAINT_OSR_VIEW_WIDTH || 1280);
if (!vh) vh = Number(process.env.LERTIVAINT_OSR_VIEW_HEIGHT || 720);
if (scale < 1) {
  scale = Number(process.env.LERTIVAINT_OSR_DEVICE_SCALE || 2);
}
if (!fw || !fh || !vw || !vh) {
  process.stdout.write("0");
  process.exit(0);
}
const slack = Number(process.env.LERTIVAINT_OSR_DPR_SLACK_PX || 12);
const strictOk = frameMatchesViewport(fw, fh, vw, vh, scale, slack);

const shmPath = smokeFieldFromText(text, "osr_full_shm_path");
const lvos = shmPath ? readLvosHeaderFromPath(String(shmPath)) : null;
const lvosAligned =
  lvos && lvos.w === fw && lvos.h === fh && lvosPrimaryViewportOk(fw, fh, vw, vh, scale);

const ok = strictOk || lvosAligned;
if (!ok && lvosAligned === false && lvos && lvos.w === fw && lvos.h === fh) {
  console.error(
    "UYARI: LVOS frame viewport×DPR dışında — CEF gerçek ızgara; republish ile osr_view_* hizalanır",
  );
}
process.stdout.write(ok ? "1" : "0");
process.exit(ok ? 0 : 1);