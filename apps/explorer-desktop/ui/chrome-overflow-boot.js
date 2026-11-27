/**
 * ⋮ overflow menü — modül yüklenmeden önce bağlanır (Tauri/WebKit güvenilir tıklama).
 */
(function () {
  function positionMenu(menu, toggle) {
    const rect = toggle.getBoundingClientRect();
    menu.style.position = "fixed";
    menu.style.top = `${Math.round(rect.bottom + 6)}px`;
    menu.style.right = `${Math.round(window.innerWidth - rect.right)}px`;
    menu.style.left = "auto";
    menu.style.zIndex = "2147483647";
    menu.style.pointerEvents = "auto";
  }

  function wireOverflowMenu() {
    const toggle = document.getElementById("chrome-overflow-toggle");
    const menu = document.getElementById("chrome-overflow-menu");
    if (!toggle || !menu || toggle.dataset.overflowBoot === "1") return;
    toggle.dataset.overflowBoot = "1";

    if (menu.parentElement !== document.body) {
      document.body.appendChild(menu);
    }

    const close = () => {
      menu.classList.add("hidden");
      menu.setAttribute("data-menu-open", "false");
      toggle.setAttribute("aria-expanded", "false");
    };

    window.__lertivaCloseChromeOverflowMenu = close;

    const open = () => {
      window.__lertivaCloseChromeProfileMenu?.();
      menu.classList.remove("hidden");
      menu.setAttribute("data-menu-open", "true");
      toggle.setAttribute("aria-expanded", "true");
      positionMenu(menu, toggle);
      document
        .getElementById("chrome-overflow-default-browser-promo")
        ?.classList.remove("hidden");
      document.getElementById("chrome-overflow-default-browser-sep")?.classList.remove("hidden");
    };

    const onToggle = (event) => {
      if (event) {
        event.preventDefault();
        event.stopPropagation();
      }
      if (menu.classList.contains("hidden")) open();
      else close();
    };

    window.__lertivaToggleChromeOverflowMenu = onToggle;

    toggle.addEventListener("click", onToggle, { capture: true });
    toggle.addEventListener(
      "keydown",
      (event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        onToggle(event);
      },
      true,
    );

    menu.querySelectorAll("[data-shell-action]").forEach((item) => {
      item.addEventListener("click", (event) => {
        event.preventDefault();
        event.stopPropagation();
        const action = item.getAttribute("data-shell-action");
        if (action) window.__lertivaRunShellAction?.(action);
        close();
      });
    });

    menu.querySelectorAll("[data-overflow-vitrin]").forEach((item) => {
      item.addEventListener("click", (event) => {
        event.preventDefault();
        event.stopPropagation();
        const url = item.getAttribute("data-overflow-vitrin");
        if (url) window.open(url, "_blank", "noopener,noreferrer");
        close();
      });
    });

    window.addEventListener("resize", () => {
      if (!menu.classList.contains("hidden")) positionMenu(menu, toggle);
    });

    document.addEventListener("click", (event) => {
      if (menu.classList.contains("hidden")) return;
      const target = event.target;
      if (target instanceof Node && (menu.contains(target) || toggle.contains(target))) return;
      close();
    });

    document.addEventListener("keydown", (event) => {
      if (event.key !== "Escape" || menu.classList.contains("hidden")) return;
      close();
      toggle.focus();
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", wireOverflowMenu);
  } else {
    wireOverflowMenu();
  }
})();