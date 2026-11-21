/**
 * CPF-4 Chrome %100 — W15 sekme gelişmiş parity.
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
    {
      id: 2,
      title: "Music",
      location: "https://www.youtube.com/watch?v=test",
      is_active: false,
      pinned: false,
      audible: true,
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
          if (cmd === "shell_toggle_tab_audio_mute") {
            const id = args?.tabId ?? args?.tab_id;
            const row = shell.tabs.find((t) => t.id === id);
            if (row) {
              row.audio_muted = !row.audio_muted;
              row.audible = !row.audio_muted;
            }
            return shell;
          }
          if (cmd === "shell_detach_tab_to_new_window") {
            const id = args?.tabId ?? args?.tab_id;
            shell.tabs = shell.tabs.filter((t) => t.id !== id);
            if (shell.tabs.length) {
              shell.active_tab_id = shell.tabs[0].id;
              shell.tabs[0].is_active = true;
            }
            return { secondary_window_label: "secondary-1", shell };
          }
          if (cmd === "activate_tab") {
            const id = args?.tabId ?? args?.tab_id;
            shell.active_tab_id = id;
            for (const t of shell.tabs) t.is_active = t.id === id;
            return { shell };
          }
          return shell;
        },
      },
    };
  }, MOCK_SHELL);
});

test("CPF-4 Chrome 100 W15 tab advanced parity", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => document.documentElement.dataset.shellBootComplete === "1",
    null,
    { timeout: 45000 },
  );
  await expect(page.locator("#chrome-tab-search")).toBeAttached();
  await expect(page.locator("#chrome-tab-drag-new-window")).toBeAttached();
  await expect(page.locator(".tab-audio-indicator")).toHaveCount(1);
  await page.locator("#chrome-tab-search-toggle").click();
  await expect(page.locator("#chrome-tab-search")).not.toHaveClass(/hidden/);
  await page.locator("#chrome-tab-search-input").fill("Music");
  await expect(page.locator(".chrome-tab-search-result")).toHaveCount(1);
  const tab2 = page.locator('[data-tab-id="2"]');
  await tab2.hover();
  await page.waitForFunction(
    () =>
      document
        .getElementById("chrome-tab-hover-preview")
        ?.classList.contains("hidden") === false,
  );
  await page.locator(".tab-audio-indicator").click();
  await expect(page.locator(".tab-audio-indicator.muted")).toHaveCount(1);
  await page.evaluate(() => {
    window.__lertivaShellDetachTabToNewWindow(2);
  });
  await expect(page.locator('[data-tab-id="2"]')).toHaveCount(0);
  const pct = await page.evaluate(() =>
    document.documentElement.getAttribute("data-cpf4-shell-chrome-tab-advanced-parity-percent"),
  );
  expect(Number(pct)).toBeGreaterThanOrEqual(100);
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w15-contract",
    "cpf4-shell-chrome-100-w15-v1",
  );
});