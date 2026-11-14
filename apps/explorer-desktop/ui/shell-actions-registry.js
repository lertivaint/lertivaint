/**
 * Shell eylemleri — overflow menü ve araç çubuğu main.js yüklenmeden önce çağırabilir.
 */
(function () {
  const actions = {};
  window.__lertivaShellActions = actions;

  window.__lertivaRegisterShellAction = function (name, fn) {
    if (typeof fn === "function") actions[name] = fn;
  };

  window.__lertivaRunShellAction = function (name, ...args) {
    const fn = actions[name];
    if (typeof fn === "function") {
      return fn(...args);
    }
    console.warn("[shell-actions] not ready:", name);
    return undefined;
  };
})();