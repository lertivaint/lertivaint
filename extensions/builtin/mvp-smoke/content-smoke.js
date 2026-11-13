// C+.10.2 — content script smoke (enterprise sideload; host inject stub).
(function () {
  if (typeof window === "undefined") return;
  window.__lertivaintContentSmoke = "content-script-ready";
})();
