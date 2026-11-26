/**
 * Profil rozeti menüsü — overflow gibi modül yüklenmeden önce bağlanır.
 */
(function () {
  function chromeProfileParity() {
    return document.documentElement.getAttribute("data-chrome-visual-parity") === "1";
  }

  function positionMenu(menu, badge) {
    const rect = badge.getBoundingClientRect();
    menu.style.position = "fixed";
    menu.style.top = `${Math.round(rect.bottom + 6)}px`;
    menu.style.right = `${Math.round(window.innerWidth - rect.right)}px`;
    menu.style.left = "auto";
    menu.style.zIndex = "2147483646";
    menu.style.pointerEvents = "auto";
  }

  function wireProfileMenu() {
    const badge = document.getElementById("shell-profile-badge");
    const menu = document.getElementById("chrome-profile-menu");
    if (!badge || !menu || badge.dataset.profileMenuBoot === "1") return;
    if (!chromeProfileParity()) return;
    badge.dataset.profileMenuBoot = "1";

    if (menu.parentElement !== document.body) {
      document.body.appendChild(menu);
    }

    const close = () => {
      menu.classList.add("hidden");
      menu.setAttribute("data-menu-open", "false");
      badge.setAttribute("aria-expanded", "false");
    };

    const open = () => {
      window.__lertivaCloseChromeOverflowMenu?.();
      menu.classList.remove("hidden");
      menu.setAttribute("data-menu-open", "true");
      badge.setAttribute("aria-expanded", "true");
      positionMenu(menu, badge);
    };

    const onToggle = (event) => {
      if (event) {
        event.preventDefault();
        event.stopPropagation();
      }
      if (menu.classList.contains("hidden")) open();
      else close();
    };

    window.__lertivaCloseChromeProfileMenu = close;
    window.__lertivaToggleChromeProfileMenu = onToggle;

    badge.addEventListener("click", onToggle, { capture: true });
    badge.addEventListener(
      "keydown",
      (event) => {
        if (event.key !== "Enter" && event.key !== " ") return;
        event.preventDefault();
        onToggle(event);
      },
      true,
    );

    document.addEventListener("click", (event) => {
      if (menu.classList.contains("hidden")) return;
      const target = event.target;
      if (target instanceof Node && (menu.contains(target) || badge.contains(target))) return;
      close();
    });

    document.addEventListener("keydown", (event) => {
      if (event.key !== "Escape" || menu.classList.contains("hidden")) return;
      close();
      badge.focus();
    });

    window.addEventListener("resize", () => {
      if (!menu.classList.contains("hidden")) positionMenu(menu, badge);
    });
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", wireProfileMenu);
  } else {
    wireProfileMenu();
  }
})();