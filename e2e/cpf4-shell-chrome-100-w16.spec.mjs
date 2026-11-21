/**
 * CPF-4 Chrome %100 — W16 omnibox gelişmiş parity.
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
          if (cmd === "shell_omnibox_advanced_status") {
            return {
              contract: "chrome-omnibox-advanced-v1",
              sync_history_depth: 512,
              rich_search_ready: true,
              lens_entity_ready: true,
            };
          }
          if (cmd === "shell_omnibox_suggestions") {
            const query = args?.query ?? "";
            const items = [];
            if (String(query).toLowerCase().includes("lens")) {
              items.push({
                source: "lens",
                url: "https://duckduckgo.com/?q=lens+pizza+images",
                title: "Lens — pizza",
              });
            }
            if (String(query).length >= 3) {
              items.push({
                source: "rich_search",
                url: "https://duckduckgo.com/?q=pizza",
                title: 'Top hit — "pizza"',
              });
            }
            return { query, items };
          }
          return shell;
        },
      },
    };
  }, MOCK_SHELL);
});

test("CPF-4 Chrome 100 W16 omnibox advanced parity", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => document.documentElement.dataset.shellBootComplete === "1",
    null,
    { timeout: 45000 },
  );
  await expect(page.locator("#omnibox-lens-chip")).toBeAttached();
  await page.locator("#omnibox-lens-chip").click();
  await expect(page.locator("#omnibox")).toHaveValue(/lens/i);
  await page.locator("#omnibox").fill("pizza");
  await page.locator("#omnibox").dispatchEvent("input");
  await page.waitForFunction(
    () =>
      document.getElementById("omnibox-suggestions")?.classList.contains("hidden") === false,
  );
  await expect(page.locator(".omnibox-suggestion-rich_search")).toHaveCount(1);
  await page.locator("#omnibox").fill("lens pizza");
  await page.locator("#omnibox").dispatchEvent("input");
  await page.waitForSelector(".omnibox-suggestion-lens");
  const pct = await page.evaluate(() =>
    document.documentElement.getAttribute("data-cpf4-shell-chrome-omnibox-advanced-parity-percent"),
  );
  expect(Number(pct)).toBeGreaterThanOrEqual(100);
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w16-contract",
    "cpf4-shell-chrome-100-w16-v1",
  );
});