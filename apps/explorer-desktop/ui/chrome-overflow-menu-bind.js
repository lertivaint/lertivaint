/**
 * Overflow menü eylemleri — tek delegasyon (boot + main çift tıklama önleme).
 */
(function () {
  function bindOverflowMenuActions(menu, close) {
    if (!menu || menu.dataset.overflowActionsBoot === "1") return;
    menu.dataset.overflowActionsBoot = "1";
    menu.addEventListener("click", (event) => {
      const target = event.target;
      if (!(target instanceof Element)) return;
      const actionItem = target.closest("[data-shell-action]");
      if (actionItem && menu.contains(actionItem) && !actionItem.disabled) {
        event.preventDefault();
        event.stopPropagation();
        const action = actionItem.getAttribute("data-shell-action");
        if (action) void window.__lertivaRunShellAction?.(action);
        close();
        return;
      }
      const vitrinItem = target.closest("[data-overflow-vitrin]");
      if (vitrinItem && menu.contains(vitrinItem)) {
        event.preventDefault();
        event.stopPropagation();
        const url = vitrinItem.getAttribute("data-overflow-vitrin");
        if (url) window.open(url, "_blank", "noopener,noreferrer");
        close();
      }
    });
  }

  window.__lertivaBindChromeOverflowMenuActions = bindOverflowMenuActions;
})();