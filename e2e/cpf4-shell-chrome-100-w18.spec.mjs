/**
 * CPF-4 Chrome %100 — W18 a11y advanced parity.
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
      audible: false,
      audio_muted: false,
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
  settings: {},
};

const MOCK_A11Y_ADVANCED = {
  contract: "chrome-a11y-advanced-v1",
  wcag_audit_ready: true,
  voiceover_tour_ready: true,
  side_panel_a11y_ready: true,
  focus_visible_map_ready: true,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_a11y_advanced_status") {
            return {
              contract: "chrome-a11y-advanced-v1",
              wcag_audit_ready: true,
              voiceover_tour_ready: true,
              side_panel_a11y_ready: true,
              focus_visible_map_ready: true,
            };
          }
          if (cmd === "shell_current_window_label") return "main";
          return shell;
        },
      },
    };
  }, MOCK_SHELL);
});

test("CPF-4 Chrome 100 W18 a11y advanced parity", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => document.documentElement.dataset.shellBootComplete === "1",
    null,
    { timeout: 45000 },
  );
  await expect(page.locator("#chrome-a11y-audit-status")).toBeAttached();
  await expect(page.locator("#omnibox")).toHaveClass(/shell-a11y-focus-ring/);
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-shell-chrome-a11y-wcag-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-a11y-focus-map-ready",
    "1",
  );
  const pct = await page.evaluate(() =>
    document.documentElement.getAttribute("data-cpf4-shell-chrome-a11y-advanced-parity-percent"),
  );
  expect(Number(pct)).toBeGreaterThanOrEqual(100);
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w18-contract",
    "cpf4-shell-chrome-100-w18-v1",
  );
});