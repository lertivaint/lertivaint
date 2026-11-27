/**
 * Yeni sekme (start.html) iframe — F12 / ⌥⌘* kısayollarını üst kabuğa iletir.
 */
(function () {
  const CONTRACT = "shell-iframe-shortcut-v1";
  if (document.documentElement.dataset.shellIframeShortcutForward === "1") return;
  document.documentElement.dataset.shellIframeShortcutForward = "1";
  document.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    const chord = ev.altKey && ev.metaKey;
    if (ev.key !== "F12" && !chord) return;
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
  });
})();