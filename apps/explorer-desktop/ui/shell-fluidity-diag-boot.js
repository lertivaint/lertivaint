/**
 * CPF-3 akıcılık diagnostik — main.js / Ayarlar beklemeden Tauri invoke.
 */
(function () {
  const CONTRACT = "shell-fluidity-diag-v1";
  /** Ship WKWebView — Inspector açılır ama konsol satırına yazı yok; invoke Hz panelinden. */
  const INSPECTOR_CONSOLE_READONLY_HINT =
    "Inspector konsolu salt okunur (Tauri/WebKit ship). invoke kullanmak için Durum veya Kopyala.";

  let lastDiagClipboard = "";

  function tauriInvoke(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok — Explorer kabuğu değil");
    }
    return fn(cmd, args);
  }

  async function copyLastDiagText(body) {
    const text = lastDiagClipboard.trim();
    if (!text) {
      if (body) body.textContent = "Önce Durum veya Baseline ile JSON alın.";
      return;
    }
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      } else {
        const ta = document.createElement("textarea");
        ta.value = text;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        ta.remove();
      }
      if (body) body.textContent += "\n\n(panoya kopyalandı)";
    } catch (err) {
      if (body) body.textContent += `\n\n(kopya hatası: ${err})`;
    }
  }

  function ensureOverlay() {
    let root = document.getElementById("shell-fluidity-diag-overlay");
    if (root) return root;

    root = document.createElement("div");
    root.id = "shell-fluidity-diag-overlay";
    root.className = "shell-fluidity-diag-overlay hidden";
    root.setAttribute("role", "dialog");
    root.setAttribute("aria-modal", "true");
    root.innerHTML =
      '<div class="shell-fluidity-diag-overlay-card">' +
      '<div class="shell-fluidity-diag-overlay-header">' +
      "<strong>CPF-3 akıcılık</strong>" +
      '<button type="button" id="shell-fluidity-diag-overlay-close" class="chrome-action">×</button>' +
      "</div>" +
      '<pre id="shell-fluidity-diag-overlay-body" class="shell-fluidity-diag-output"></pre>' +
      '<div class="shell-fluidity-diag-overlay-actions">' +
      '<button type="button" id="shell-fluidity-diag-overlay-runtime" class="chrome-action">Runtime</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-cursor" class="chrome-action">Cursor</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-devtools" class="chrome-action">DevTools %</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-engine" class="chrome-action">Motor</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-status" class="chrome-action">Akıcılık</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-baseline" class="chrome-action">Baseline</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-copy" class="chrome-action">Kopyala</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-page-devtools" class="chrome-action">Sayfa DevTools</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-shell-inspector" class="chrome-action">Kabuk inspector</button>' +
      "</div></div>";
    document.body.appendChild(root);

    const body = root.querySelector("#shell-fluidity-diag-overlay-body");
    const showJson = (title, data) => {
      const block = `${title}\n${JSON.stringify(data, null, 2)}`;
      lastDiagClipboard = block;
      if (body) body.textContent = block;
    };

    root.querySelector("#shell-fluidity-diag-overlay-close")?.addEventListener("click", () => {
      root.classList.add("hidden");
    });
    root.addEventListener("click", (ev) => {
      if (ev.target === root) root.classList.add("hidden");
    });

    root.querySelector("#shell-fluidity-diag-overlay-runtime")?.addEventListener("click", async () => {
      try {
        const runtime = await tauriInvoke("shell_runtime_diag");
        showJson("shell_runtime_diag", runtime);
        const path = await tauriInvoke("shell_export_runtime_diag_json");
        const suffix = `\n\n(dosya: ${path})`;
        lastDiagClipboard += suffix;
        if (body) body.textContent += suffix;
      } catch (err) {
        if (body) body.textContent = String(err);
      }
    });
    root.querySelector("#shell-fluidity-diag-overlay-cursor")?.addEventListener("click", async () => {
      let block = "";
      try {
        showJson("shell_developer_cursor_bundle", await tauriInvoke("shell_developer_cursor_bundle"));
        block = body?.textContent ?? "";
      } catch (err) {
        block = `shell_developer_cursor_bundle hata: ${err}\n`;
        if (body) body.textContent = block;
      }
      try {
        const path = await tauriInvoke("shell_export_developer_cursor_bundle_json");
        const suffix = `\n\n(dosya: ${path})`;
        lastDiagClipboard = block + suffix;
        if (body) body.textContent = block + suffix;
      } catch (err) {
        const suffix = `\n\n(export hata: ${err})`;
        lastDiagClipboard = block + suffix;
        if (body) body.textContent = block + suffix;
      }
    });
    root.querySelector("#shell-fluidity-diag-overlay-devtools")?.addEventListener("click", async () => {
      let block = "";
      try {
        showJson("shell_devtools_parity_status", await tauriInvoke("shell_devtools_parity_status"));
        block = body?.textContent ?? "";
      } catch (err) {
        block = `shell_devtools_parity_status hata: ${err}\n`;
        if (body) body.textContent = block;
      }
      try {
        const path = await tauriInvoke("shell_export_devtools_parity_status_json");
        const suffix = `\n\n(dosya: ${path})`;
        lastDiagClipboard = block + suffix;
        if (body) body.textContent = block + suffix;
      } catch (err) {
        const suffix = `\n\n(export hata: ${err})`;
        lastDiagClipboard = block + suffix;
        if (body) body.textContent = block + suffix;
      }
    });
    root.querySelector("#shell-fluidity-diag-overlay-engine")?.addEventListener("click", async () => {
      try {
        showJson("shell_engine_status", await tauriInvoke("shell_engine_status"));
      } catch (err) {
        if (body) body.textContent = String(err);
      }
    });
    root.querySelector("#shell-fluidity-diag-overlay-status")?.addEventListener("click", async () => {
      try {
        const ex = await tauriInvoke("shell_export_osr_fluidity_status_json");
        const st = ex?.status ?? ex;
        showJson("shell_osr_fluidity_status", st);
        const suffix =
          `\n\n(dosya: ${ex.path})\n` +
          `(yazılan live=${ex.live_frame_sample_count} fused=${ex.fused_hz_estimate})`;
        lastDiagClipboard += suffix;
        if (body) body.textContent += suffix;
      } catch (err) {
        if (body) body.textContent = String(err);
      }
    });
    root.querySelector("#shell-fluidity-diag-overlay-baseline")?.addEventListener("click", async () => {
      try {
        showJson(
          "shell_osr_fluidity_baseline_snapshot",
          await tauriInvoke("shell_osr_fluidity_baseline_snapshot"),
        );
      } catch (err) {
        if (body) body.textContent = String(err);
      }
    });
    root.querySelector("#shell-fluidity-diag-overlay-copy")?.addEventListener("click", () => {
      copyLastDiagText(body);
    });
    root.querySelector("#shell-fluidity-diag-overlay-shell-inspector")?.addEventListener("click", async () => {
      try {
        if (typeof window.__lertivaOpenShellWebInspector === "function") {
          await window.__lertivaOpenShellWebInspector();
        } else {
          await tauriInvoke("shell_open_web_inspector");
        }
        if (body) {
          body.textContent += `\n\n${INSPECTOR_CONSOLE_READONLY_HINT}`;
          lastDiagClipboard += `\n\n${INSPECTOR_CONSOLE_READONLY_HINT}`;
        }
      } catch (err) {
        if (body) body.textContent = String(err);
      }
    });
    root.querySelector("#shell-fluidity-diag-overlay-page-devtools")?.addEventListener("click", async () => {
      try {
        if (typeof window.__lertivaOpenFluidityPageDevTools === "function") {
          await window.__lertivaOpenFluidityPageDevTools();
        } else if (body) {
          body.textContent += "\n\n(sayfa DevTools henüz hazır değil — inspector portunu açın)";
        }
      } catch (err) {
        if (body) body.textContent = String(err);
      }
    });

    return root;
  }

  const FLUIDITY_MEASURE_HINT =
    "Saha Hz (2 sn pencere): Hub kapalıyken https://example.com üzerinde 30 sn scroll → bu panelde Akıcılık.\n" +
    "Terminal cpf3-fluidity-status-last.json yalnızca son Akıcılık export’unu gösterir; ölçüm sırası: scroll → Akıcılık → python3.\n" +
    "Ship: strings …/explorer-desktop | grep presentOsrLiveFrameFromCachedShmFast";

  function openOverlay(preferRuntime = false) {
    const root = ensureOverlay();
    root.classList.remove("hidden");
    const body = root.querySelector("#shell-fluidity-diag-overlay-body");
    if (body && !body.textContent?.trim()) {
      body.textContent = FLUIDITY_MEASURE_HINT;
    }
    if (preferRuntime) {
      root.querySelector("#shell-fluidity-diag-overlay-runtime")?.click();
    }
  }

  function operatorSurfaceEnabled() {
    return document.documentElement.dataset.shellDeveloperSurface === "1";
  }

  function syncToolbarVisibility(btn) {
    if (!btn) return;
    if (!operatorSurfaceEnabled()) {
      btn.classList.add("hidden");
      btn.setAttribute("aria-hidden", "true");
      return;
    }
    btn.classList.remove("hidden");
    btn.removeAttribute("aria-hidden");
  }

  function wireToolbar() {
    const wire = (btn) => {
      if (!btn) return;
      if (btn.dataset.wired !== "1") {
        btn.dataset.wired = "1";
        btn.addEventListener("click", (ev) => {
          ev.preventDefault();
          ev.stopPropagation();
          openOverlay();
        });
      }
      syncToolbarVisibility(btn);
    };
    wire(document.getElementById("shell-fluidity-diag-toolbar"));
    wire(document.getElementById("shell-fluidity-diag-overflow"));
  }

  document.documentElement.dataset.shellFluidityDiagContract = CONTRACT;

  document.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    if (!ev.altKey || !ev.metaKey) return;
    if (ev.key.toLowerCase() === "i") {
      ev.preventDefault();
      const tryPage = window.__lertivaTryPageDevToolsShortcut;
      if (typeof tryPage === "function") {
        tryPage().then((opened) => {
          if (!opened) openOverlay(true);
        });
      } else {
        openOverlay(true);
      }
      return;
    }
    if (ev.key.toLowerCase() === "f") {
      ev.preventDefault();
      openOverlay();
    }
  });

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", wireToolbar);
  } else {
    wireToolbar();
  }

  window.__lertivaOpenFluidityDiag = openOverlay;
  window.__lertivaWireFluidityDiagToolbar = wireToolbar;
})();