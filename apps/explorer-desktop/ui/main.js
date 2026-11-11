const { invoke } = window.__TAURI__.core;

const omnibox = document.getElementById("omnibox");
const frame = document.getElementById("content");
const osrCanvas = document.getElementById("osr-canvas");
const osrStage = document.getElementById("osr-stage");
const osrCaption = document.getElementById("osr-caption");
const form = document.getElementById("nav-form");
const newTab = document.getElementById("new-tab");
const renderStatus = document.getElementById("render-status");
const integrationPanel = document.getElementById("integration-panel");
const integrationJson = document.getElementById("integration-json");

function layoutOsrStage(render) {
  const maxW = 960;
  const maxH = 540;
  const fw = render.frame_width || 1;
  const fh = render.frame_height || 1;
  const scale = Math.min(1, maxW / fw, maxH / fh);
  const stageW = Math.max(1, Math.round(fw * scale));
  const stageH = Math.max(1, Math.round(fh * scale));
  osrStage.style.width = `${stageW}px`;
  osrStage.style.height = `${stageH}px`;
  osrCaption.textContent = `Çerçeve ${fw}×${fh} · önizleme ${render.osr_preview_width}×${render.osr_preview_height} · ${render.osr_pixel_format}`;
}

function paintBgraPreview(canvas, base64, width, height) {
  const raw = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d");
  const imageData = ctx.createImageData(width, height);
  const pixels = width * height;
  for (let i = 0; i < pixels; i++) {
    const s = i * 4;
    imageData.data[s] = raw[s + 2];
    imageData.data[s + 1] = raw[s + 1];
    imageData.data[s + 2] = raw[s];
    imageData.data[s + 3] = raw[s + 3];
  }
  ctx.putImageData(imageData, 0, 0);
}

function applyNavigateView(view) {
  omnibox.value = view.location;

  if (view.tab_kind === "lertiva") {
    frame.classList.add("hidden");
    osrStage.classList.add("hidden");
    osrCanvas.classList.add("hidden");
    integrationPanel.classList.remove("hidden");
    renderStatus.classList.add("hidden");
    try {
      const pretty = JSON.stringify(JSON.parse(view.preview_json ?? "{}"), null, 2);
      integrationJson.textContent = pretty;
    } catch {
      integrationJson.textContent = view.preview_json ?? "";
    }
    return;
  }

  integrationPanel.classList.add("hidden");

  const r = view.render;
  const hasOsr =
    r &&
    r.osr_preview_bgra_base64 &&
    r.osr_preview_width > 0 &&
    r.osr_preview_height > 0;

  if (hasOsr) {
    layoutOsrStage(r);
    paintBgraPreview(
      osrCanvas,
      r.osr_preview_bgra_base64,
      r.osr_preview_width,
      r.osr_preview_height
    );
    osrStage.classList.remove("hidden");
    osrCanvas.classList.remove("hidden");
    frame.classList.add("hidden");
  } else {
    osrStage.classList.add("hidden");
    osrCanvas.classList.add("hidden");
    frame.classList.remove("hidden");
    if (view.use_iframe) {
      frame.src = view.location;
    }
  }

  if (r) {
    const hash =
      r.cef_api_hash != null ? ` · cef_hash=${r.cef_api_hash}` : "";
    const osr = `OSR ${r.osr_pixel_format} ${r.osr_byte_len}B #${r.osr_checksum_hex.slice(0, 8)}`;
    renderStatus.textContent = `Renderer: ${r.paint_backend} · ${r.frame_width}×${r.frame_height} · ${osr} · pid#${r.renderer_id}${hash}`;
    renderStatus.classList.remove("hidden");
  } else {
    renderStatus.classList.add("hidden");
  }
}

async function navigate(raw) {
  const view = await invoke("navigate", { url: raw });
  applyNavigateView(view);
}

form.addEventListener("submit", (e) => {
  e.preventDefault();
  navigate(omnibox.value);
});

newTab.addEventListener("click", async () => {
  const view = await invoke("new_tab", { url: "https://example.com/" });
  applyNavigateView(view);
});
