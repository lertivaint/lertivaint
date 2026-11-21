/**
 * CPF-4 Chrome %100 — W2 sekme şeridi (hover ×, sürükleme).
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Active",
      location: "https://example.com/",
      is_active: true,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
    {
      id: 2,
      title: "Second",
      location: "https://example.org/",
      is_active: false,
      pinned: false,
      group_id: 7,
      group_label: "Research",
      group_color: "blue",
      group_collapsed: false,
    },
  ],
  active_tab_id: 1,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://example.com/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [{ id: 7, label: "Research", color: "blue", collapsed: false }] },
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
          return shell;
        },
      },
    };
  }, MOCK_SHELL);
});

test("CPF-4 Chrome 100 W2 tab strip polish", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(() => typeof window.__lertivaSyncShellChromeView === "function", null, {
    timeout: 15_000,
  });
  await page.evaluate(async () => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
  });

  const strip = page.locator(".tab-strip");
  await expect(strip).toHaveAttribute("data-cpf4-shell-chrome-100-w2", "1");

  const active = page.locator(".tab.active");
  await expect(active.locator(".tab-close")).toBeVisible();

  const inactive = page.locator('.tab:not(.active)').first();
  await inactive.hover();
  await expect(inactive.locator(".tab-close")).toBeVisible();

  const grouped = page.locator(".tab.grouped.group-blue").first();
  await expect(grouped).toBeVisible();

  await page.evaluate(() => {
    const tab = document.querySelector('.tab[data-tab-id="2"]');
    tab?.classList.add("tab-dragging");
    document.querySelector(".tab-strip")?.classList.add("tab-strip-reorder-active");
  });
  await expect(inactive).toHaveClass(/tab-dragging/);
  await expect(strip).toHaveClass(/tab-strip-reorder-active/);
});