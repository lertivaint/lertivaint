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
        window.__lertivaRunShellAction?.("newTab");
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