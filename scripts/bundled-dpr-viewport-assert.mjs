#!/usr/bin/env node
/**
 * Son SHM navigation_committed: frame_width ≈ round(dip × device_scale).
 */
import { readFileSync } from "node:fs";
import { smokeFieldFromText, shrinkOsrBase64InText } from "./bundled-smoke-chain-nav-from-out.mjs";

const path = process.argv[2];
if (!path) {
  process.exit(2);
}
const text = shrinkOsrBase64InText(readFileSync(path, "utf8"));
const fw = Number(smokeFieldFromText(text, "frame_width")) || 0;
const fh = Number(smokeFieldFromText(text, "frame_height")) || 0;
const vw = Number(smokeFieldFromText(text, "osr_view_width_dip")) || 0;
const vh = Number(smokeFieldFromText(text, "osr_view_height_dip")) || 0;
let scale = Number(smokeFieldFromText(text, "osr_device_scale")) || 0;
if (scale < 1) {
  scale = Number(process.env.LERTIVAINT_OSR_DEVICE_SCALE || 2);
}
if (!fw || !fh || !vw || !vh) {
  process.stdout.write("0");
  process.exit(0);
}
const slack = Number(process.env.LERTIVAINT_OSR_DPR_SLACK_PX || 12);
const expW = Math.max(1, Math.round(vw * Math.min(3, Math.max(1, scale))));
const expH = Math.max(1, Math.round(vh * Math.min(3, Math.max(1, scale))));
const ok =
  Math.abs(fw - expW) <= slack &&
  Math.abs(fh - expH) <= slack &&
  fw >= 400 &&
  fh >= 300;
process.stdout.write(ok ? "1" : "0");
process.exit(ok ? 0 : 1);