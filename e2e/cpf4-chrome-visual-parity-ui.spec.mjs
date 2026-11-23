/**
 * CPF-4 Chrome görsel parity — overflow + ayarlar bootstrap işaretçileri.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Active",
      location: "https://active.example/",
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
  active_location: "https://active.example/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("Chrome visual parity markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-chrome-visual-parity", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-chrome-visual-parity-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-chrome-visual-parity-contract",
    "cpf4-chrome-visual-parity-v1",
  );
});

test("Chrome catalog overflow opens light menu", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  const menu = page.locator("#chrome-overflow-menu");
  await expect(menu).toBeVisible();
  await expect(menu.locator('[data-shell-action="newTab"]')).toBeVisible();
  await expect(menu.locator(".chrome-overflow-lertiva-only", { visible: true })).toHaveCount(0);
});

test("Settings sidebar shows one category at a time", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await expect(page.locator("#shell-settings-appearance-group")).toBeVisible();
  await expect(page.locator("#shell-settings-appearance-group")).toHaveAttribute(
    "data-settings-search-visible",
    "1",
  );
  await expect(page.locator("#shell-settings-system-group")).toBeHidden();
  await page.locator('#shell-settings-category-nav [data-settings-category="system"]').click();
  await expect(page.locator("#shell-settings-system-group")).toBeVisible();
  await expect(page.locator("#shell-settings-appearance-group")).toBeHidden();
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-settings-active-pane",
    "shell-settings-system-group",
  );
});

test("Overflow extensions opens extensions settings category", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openChromeExtensionsMenu"]').click();
  await expect(page.locator("#shell-settings-panel")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-settings-category",
    "extensions",
  );
});