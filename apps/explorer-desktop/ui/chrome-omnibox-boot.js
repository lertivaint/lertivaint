/**
 * Omnibox — main.js modülü gecikirse bile Enter ile Rust navigate (Big Sur vitrin).
 */
(function () {
  const form = document.getElementById("nav-form");
  const omnibox = document.getElementById("omnibox");
  if (!form || !omnibox) return;

  function invoke(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      return Promise.reject(new Error("Tauri invoke yok"));
    }
    return fn(cmd, args);
  }

  async function bootNavigate(raw) {
    const trimmed = String(raw ?? "").trim();
    if (!trimmed) return;
    if (typeof window.__lertivaShellNavigateUrl === "function") {
      await window.__lertivaShellNavigateUrl(trimmed);
      return;
    }
    try {
      const view = await invoke("navigate", { url: trimmed });
      if (view?.location) {
        const ntp = view.location.includes("newtab.lertivaint");
        omnibox.value = ntp ? "" : view.location;
      }
      if (typeof window.__lertivaApplyNavigateView === "function") {
        await window.__lertivaApplyNavigateView(view);
      }
    } catch (err) {
      console.error("bootNavigate", err);
      const el = document.getElementById("nav-error");
      if (el) {
        el.textContent = String(err);
        el.classList.remove("hidden");
      }
    }
  }

  form.addEventListener(
    "submit",
    (event) => {
      event.preventDefault();
      void bootNavigate(omnibox.value);
    },
    true,
  );
  document.documentElement.dataset.omniboxBootReady = "1";
})();