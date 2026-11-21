/**
 * CPF-4 Chrome %100 — W13 ince UI cilası.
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
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_current_window_label") return "main";
          return shell;
        },
      },
    };
  }, MOCK_SHELL);
});

test("CPF-4 Chrome 100 W13 UI depth polish", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W13Markers === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(async () => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
    window.__lertivaSyncChromeShellChrome100W13Markers();
  });

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w13-contract",
    "cpf4-shell-chrome-100-w13-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-ui-operator-green",
    "1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-toolbar-density",
    "compact-v1",
  );
  await expect(page.locator("#chrome-side-panel-scrim")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w13-scrim",
    "1",
  );
  await expect(page.locator(".tab-strip")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-ui-polish",
    "1",
  );

  await page.evaluate(() => {
    const el = document.getElementById("omnibox");
    if (!el) return;
    el.value = "https://example.com/path";
    window.__lertivaHighlightOmniboxUrlForEdit?.(el);
  });
  await expect(page.locator("#omnibox")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-omnibox-focus-select",
    "1",
  );
});