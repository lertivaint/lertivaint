// C10 D100 — content script ping stub (MV3 parity smoke).
chrome.runtime.onMessage.addListener((_msg, _sender, sendResponse) => {
  sendResponse({ ok: true, source: "content-smoke.js" });
});
