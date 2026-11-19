import assert from "node:assert/strict";
import { chainNavOkFromSmokeText, previewThumbnailFullFrame } from "./bundled-smoke-chain-nav-from-out.mjs";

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

console.log("test-bundled-smoke-chain-nav: ok");