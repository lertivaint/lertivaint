/**
 * CPF-4 Chrome %100 — W12 kenar durum toast + bağlam koruması.
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Only",
      location: "https://only.example/",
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
  active_location: "https://only.example/",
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

test("CPF-4 Chrome 100 W12 edge toast and tab context guards", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W12Markers === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(async () => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
    window.__lertivaSyncChromeShellChrome100W12Markers();
  });

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w12-contract",
    "cpf4-shell-chrome-100-w12-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-edge-operator-green",
    "1",
  );

  const tab = page.locator("#tab-1");
  await tab.dispatchEvent("contextmenu", { button: 2, clientX: 220, clientY: 44 });
  await expect(page.locator("#chrome-tab-context-menu")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-tab-count",
    "1",
  );
  await expect(
    page.locator('[data-tab-context-action="close"][data-cpf4-shell-chrome-100-edge-disabled="1"]'),
  ).toBeVisible();

  await page.evaluate(() => {
    window.__lertivaShowNavError?.("cannot close the last tab");
  });
  await expect(page.locator("#nav-error")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-edge-kind",
    "last_tab",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-edge-active",
    "1",
  );
});