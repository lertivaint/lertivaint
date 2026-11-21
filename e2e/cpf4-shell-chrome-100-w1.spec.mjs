/**
 * CPF-4 Chrome %100 — W1 masaüstü panel toggle görünürlüğü.
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Example",
      location: "https://example.com/",
      is_active: true,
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
  active_location: "https://example.com/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {
    history_keyboard_shortcut: true,
    site_permissions_keyboard_shortcut: true,
    shell_settings_keyboard_shortcut: true,
  },
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, MOCK_SHELL);
});

test("CPF-4 Chrome 100 W1 desktop panel toggles", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("#history-panel-toggle")).toBeVisible();
  await expect(page.locator("#site-permissions-toggle")).toBeVisible();
  await expect(page.locator("#shell-settings-toggle")).toBeVisible();
  await expect(page.locator("#toolbar-trailing")).toHaveAttribute("aria-hidden", "false");
});