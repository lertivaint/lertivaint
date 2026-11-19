/**
 * main.js modülü gecikirse veya önbellekte kalırsa + / Cmd+T yine çalışsın (Big Sur vitrin).
 */
(function () {
  const HOME = "https://newtab.lertivaint/";
  const WAIT_MS = 16000;
  const SLOW_BOOT_MS = 42000;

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

  function shellMainActive() {
    return document.documentElement.dataset.shellMainModuleActive === "1";
  }

  function shellBootSettled() {
    return (
      document.documentElement.dataset.shellBootComplete === "1" ||
      typeof window.__lertivaShellActions?.newTab === "function"
    );
  }

  function showBootWarning(slowMain) {
    const err = document.getElementById("nav-error");
    if (!err || !err.classList.contains("hidden")) return;
    err.textContent = slowMain
      ? "Kabuk JS yavaş başlıyor (CEF/WK) — + Rust new_tab kullanır; tam kabuk birkaç saniye içinde gelir."
      : "Kabuk JS yüklenmedi — + acil Rust new_tab + sayfa yenileme kullanır.";
    err.classList.remove("hidden");
  }

  function onReady() {
    wireNewTab();
    window.setTimeout(() => {
      if (shellBootSettled()) return;
      if (shellMainActive()) {
        window.setTimeout(() => {
          if (!shellBootSettled()) showBootWarning(true);
        }, Math.max(0, SLOW_BOOT_MS - WAIT_MS));
        return;
      }
      showBootWarning(false);
    }, WAIT_MS);
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", onReady);
  } else {
    onReady();
  }
})();