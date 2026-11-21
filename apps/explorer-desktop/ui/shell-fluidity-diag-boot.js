/**
 * CPF-3 akıcılık diagnostik — main.js / Ayarlar beklemeden Tauri invoke.
 */
(function () {
  const CONTRACT = "shell-fluidity-diag-v1";

  function tauriInvoke(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok — Explorer kabuğu değil");
    }
    return fn(cmd, args);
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
      '<button type="button" id="shell-fluidity-diag-overlay-status" class="chrome-action">Durum</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-baseline" class="chrome-action">Baseline</button>' +
      '<button type="button" id="shell-fluidity-diag-overlay-inspector" class="chrome-action">Konsol</button>' +
      "</div></div>";
    document.body.appendChild(root);

    const body = root.querySelector("#shell-fluidity-diag-overlay-body");
    const showJson = (title, data) => {
      if (body) body.textContent = `${title}\n${JSON.stringify(data, null, 2)}`;
    };

    root.querySelector("#shell-fluidity-diag-overlay-close")?.addEventListener("click", () => {
      root.classList.add("hidden");
    });
    root.addEventListener("click", (ev) => {
      if (ev.target === root) root.classList.add("hidden");
    });

    root.querySelector("#shell-fluidity-diag-overlay-status")?.addEventListener("click", async () => {
      try {
        const st = await tauriInvoke("shell_osr_fluidity_status");
        showJson("shell_osr_fluidity_status", st);
        const path = await tauriInvoke("shell_export_osr_fluidity_status_json");
        if (body) body.textContent += `\n\n(dosya: ${path})`;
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
    root.querySelector("#shell-fluidity-diag-overlay-inspector")?.addEventListener("click", async () => {
      try {
        await tauriInvoke("shell_open_web_inspector");
      } catch (err) {
        if (body) body.textContent = String(err);
      }
    });

    return root;
  }

  function openOverlay() {
    const root = ensureOverlay();
    root.classList.remove("hidden");
    root.querySelector("#shell-fluidity-diag-overlay-status")?.click();
  }

  function wireToolbar() {
    const wire = (btn) => {
      if (!btn || btn.dataset.wired === "1") return;
      btn.dataset.wired = "1";
      btn.addEventListener("click", (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        openOverlay();
      });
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
      tauriInvoke("shell_open_web_inspector").catch(() => openOverlay());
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
})();