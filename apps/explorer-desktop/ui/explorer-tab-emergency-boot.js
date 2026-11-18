/**
 * main.js modülü gecikirse veya önbellekte kalırsa + / Cmd+T yine çalışsın (Big Sur vitrin).
 */
(function () {
  const HOME = "https://newtab.lertivaint/";
  const WAIT_MS = 6000;

  function invoke(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      return Promise.reject(new Error("Tauri invoke yok"));
    }
    return fn(cmd, args);
  }

  async function emergencyNewTab() {
    try {
      if (typeof window.__lertivaShellActions?.newTab === "function") {
        await window.__lertivaRunShellAction("newTab");
        return;
      }
      await invoke("new_tab", { url: HOME });
      document.documentElement.dataset.emergencyNewTab = "1";
      window.location.reload();
    } catch (err) {
      console.error("emergencyNewTab", err);
      const el = document.getElementById("nav-error");
      if (el) {
        el.textContent = String(err);
        el.classList.remove("hidden");
      }
    }
  }

  function wireNewTab() {
    const btn = document.getElementById("new-tab");
    if (!btn || btn.dataset.emergencyWired === "1") return;
    btn.dataset.emergencyWired = "1";
    btn.addEventListener(
      "click",
      (event) => {
        if (typeof window.__lertivaShellActions?.newTab === "function") return;
        event.preventDefault();
        event.stopPropagation();
        void emergencyNewTab();
      },
      true,
    );
  }

  function scheduleFallback() {
    window.setTimeout(() => {
      if (document.documentElement.dataset.shellBootComplete === "1") return;
      if (typeof window.__lertivaShellActions?.newTab === "function") return;
      wireNewTab();
      const err = document.getElementById("nav-error");
      if (err && err.classList.contains("hidden")) {
        err.textContent =
          "Kabuk JS geç yükleniyor — + ile acil sekme denenecek (6s). main.js?v= önbelleği temizleyin.";
        err.classList.remove("hidden");
      }
    }, WAIT_MS);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", scheduleFallback);
  } else {
    scheduleFallback();
  }
})();