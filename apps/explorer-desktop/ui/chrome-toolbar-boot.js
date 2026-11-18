/**
 * Araç çubuğu tıklamaları — modül hazır olunca shell-actions çağrılır.
 */
(function () {
  function wireToolbar() {
    document.getElementById("bookmark-add")?.addEventListener(
      "click",
      (event) => {
        event.preventDefault();
        event.stopPropagation();
        window.__lertivaRunShellAction?.("addBookmark");
      },
      true,
    );
    document.getElementById("new-tab")?.addEventListener(
      "click",
      (event) => {
        event.preventDefault();
        event.stopPropagation();
        if (window.__lertivaShellActions?.newTab) {
          Promise.resolve(window.__lertivaRunShellAction?.("newTab")).catch((err) => {
            console.warn("[chrome-toolbar] newTab", err);
          });
          return;
        }
        const invoke = window.__TAURI__?.core?.invoke;
        if (typeof invoke !== "function") {
          console.warn("[chrome-toolbar] newTab not ready");
          return;
        }
        invoke("new_tab", { url: "https://newtab.lertivaint/" }).catch((err) => {
          console.warn("[chrome-toolbar] new_tab", err);
        });
      },
      true,
    );
  }

  function wireShortcuts() {
    document.addEventListener(
      "keydown",
      (event) => {
        const mod = event.ctrlKey || event.metaKey;
        if (!mod || event.key.toLowerCase() !== "t") return;
        event.preventDefault();
        if (window.__lertivaShellActions?.newTab) {
          Promise.resolve(window.__lertivaRunShellAction?.("newTab")).catch((err) => {
            console.warn("[chrome-toolbar] newTab", err);
          });
          return;
        }
        const invoke = window.__TAURI__?.core?.invoke;
        if (typeof invoke !== "function") return;
        invoke("new_tab", { url: "https://newtab.lertivaint/" }).catch((err) => {
          console.warn("[chrome-toolbar] new_tab", err);
        });
      },
      true,
    );
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", () => {
      wireToolbar();
      wireShortcuts();
    });
  } else {
    wireToolbar();
    wireShortcuts();
  }
})();