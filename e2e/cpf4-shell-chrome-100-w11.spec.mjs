/**
 * CPF-4 Chrome %100 — W11 sekme bağlam menüsü.
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "One",
      location: "https://one.example/",
      is_active: true,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
    {
      id: 2,
      title: "Two",
      location: "https://two.example/",
      is_active: false,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
  ],
  active_tab_id: 1,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://one.example/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_current_window_label") return "main";
          if (cmd === "close_tab") {
            const id = args?.tabId ?? args?.tab_id;
            shell.tabs = shell.tabs.filter((t) => t.id !== id);
            if (shell.tabs.length && !shell.tabs.some((t) => t.id === shell.active_tab_id)) {
              shell.active_tab_id = shell.tabs[0].id;
            }
            return { shell };
          }
          if (cmd === "shell_toggle_pin_tab") {
            const id = args?.tabId ?? args?.tab_id;
            const row = shell.tabs.find((t) => t.id === id);
            if (row) row.pinned = !row.pinned;
            return shell;
          }
          if (cmd === "activate_tab") {
            const id = args?.tabId ?? args?.tab_id;
            shell.active_tab_id = id;
            for (const t of shell.tabs) t.is_active = t.id === id;
            return { shell };
          }
          if (cmd === "refresh_tab") return { shell };
          return shell;
        },
      },
    };
  }, MOCK_SHELL);
});

test("CPF-4 Chrome 100 W11 tab context menu", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W11Markers === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(() => window.__lertivaSyncChromeShellChrome100W11Markers());

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w11-contract",
    "cpf4-shell-chrome-100-w11-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-context-motion-operator-green",
    "1",
  );

  await page.evaluate(async () => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
  });

  const tab = page.locator("#tab-2");
  await tab.dispatchEvent("contextmenu", { button: 2, clientX: 320, clientY: 48 });
  const menu = page.locator("#chrome-tab-context-menu");
  await expect(menu).not.toHaveClass(/hidden/);
  await expect(menu).toHaveAttribute("data-tab-context-tab-id", "2");
  await expect(menu.locator('[data-tab-context-action="closeOthers"]')).toBeVisible();

  await page.evaluate(async () => {
    await window.__lertivaShellTabContextAction("closeOthers", 2);
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
  });
  await expect(page.locator("#tab-2")).toBeVisible();
  await expect(page.locator("#tab-1")).toHaveCount(0);
});