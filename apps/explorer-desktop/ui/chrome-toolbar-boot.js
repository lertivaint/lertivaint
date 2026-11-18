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
          window.__lertivaRunShellAction?.("newTab");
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

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", wireToolbar);
  } else {
    wireToolbar();
  }
})();