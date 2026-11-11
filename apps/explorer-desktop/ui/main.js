const { invoke } = window.__TAURI__.core;

const omnibox = document.getElementById("omnibox");
const frame = document.getElementById("content");
const form = document.getElementById("nav-form");
const newTab = document.getElementById("new-tab");
const renderStatus = document.getElementById("render-status");
const integrationPanel = document.getElementById("integration-panel");
const integrationJson = document.getElementById("integration-json");

function applyNavigateView(view) {
  omnibox.value = view.location;

  if (view.tab_kind === "lertiva") {
    frame.classList.add("hidden");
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
  frame.classList.remove("hidden");

  if (view.use_iframe) {
    frame.src = view.location;
  }

  if (view.render) {
    const r = view.render;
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
