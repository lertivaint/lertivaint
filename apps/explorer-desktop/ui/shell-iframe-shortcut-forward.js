/**
 * Yeni sekme (start.html) iframe — F12 / ⌥⌘* ve kabuk kısayollarını (Ctrl+L vb.) üst kabuğa iletir.
 */
(function () {
  const CONTRACT = "shell-iframe-shortcut-v1";
  const CHROME_CONTRACT = "shell-iframe-chrome-shortcut-v1";
  if (document.documentElement.dataset.shellIframeShortcutForward === "1") return;
  document.documentElement.dataset.shellIframeShortcutForward = "1";
  document.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    const chord = ev.altKey && ev.metaKey;
    const mod = ev.ctrlKey || ev.metaKey;
    if (ev.key === "F12" || chord) {
      ev.preventDefault();
      window.parent?.postMessage?.(
        {
          type: "lertivaint-shell-shortcut",
          contract: CONTRACT,
          key: ev.key,
          altKey: ev.altKey,
          metaKey: ev.metaKey,
          ctrlKey: ev.ctrlKey,
          shiftKey: ev.shiftKey,
        },
        "*",
      );
      return;
    }
    if ((mod && !ev.altKey) || (ev.altKey && ev.key === "Home")) {
      ev.preventDefault();
      window.parent?.postMessage?.(
        {
          type: "lertivaint-shell-chrome-shortcut",
          contract: CHROME_CONTRACT,
          key: ev.key,
          altKey: ev.altKey,
          metaKey: ev.metaKey,
          ctrlKey: ev.ctrlKey,
          shiftKey: ev.shiftKey,
        },
        "*",
      );
    }
  });
})();