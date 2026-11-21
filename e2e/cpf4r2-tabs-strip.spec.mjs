/**
 * CPF-4R-2 — sekme şeridi: sabitlenmiş genişlik, grup çipi, orta tık kapat.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Pinned",
      location: "https://pinned.example/",
      is_active: false,
      pinned: true,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
    {
      id: 2,
      title: "Grouped",
      location: "https://grouped.example/",
      is_active: true,
      pinned: false,
      group_id: 7,
      group_label: "Research",
      group_color: "blue",
      group_collapsed: false,
    },
  ],
  active_tab_id: 2,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://grouped.example/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: {
    groups: [
      {
        id: 7,
        label: "Research",
        color: "blue",
        collapsed: false,
        tab_ids: [2],
      },
    ],
  },
  downloads: { item_count: 0, items: [] },
  settings: {},
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_session_restore_snapshot") {
            return { tab_count: shell.tabs.length, persist_version: 39 };
          }
          if (cmd === "shell_tab_group_parity_status") {
            return {
              cpf4r2_tabs_contract: "cpf4r2-tabs-v1",
              group_color_strip_ready: true,
              group_collapse_ready: true,
              pinned_strip_ready: true,
              middle_click_close_ready: true,
              horizontal_wheel_ready: true,
              middle_click_button: 1,
              group_colors: ["blue", "pink", "green", "orange", "purple"],
            };
          }
          if (cmd === "shell_chrome_parity_status") {
            return {
              chrome_parity_contract: "cpf4-r5-v1",
              cpf4r0_daily_contract: "cpf4r0-daily-v1",
              daily_driver_contract_ready: true,
              daily_driver_mac_ready: false,
              daily_driver_golden_flows: [],
            };
          }
          if (cmd === "shell_omnibox_parity_status") {
            return {
              cpf4r1_omnibox_contract: "cpf4r1-omnibox-v1",
              ranking_ready: true,
              chip_modes_ready: true,
            };
          }
          if (cmd === "shell_toggle_tab_group_collapsed") {
            const gid = args.groupId;
            const next = {
              ...shell,
              tab_groups: {
                groups: shell.tab_groups.groups.map((g) =>
                  g.id === gid ? { ...g, collapsed: !g.collapsed } : g,
                ),
              },
              tabs: shell.tabs.map((t) =>
                t.group_id === gid ? { ...t, group_collapsed: !t.group_collapsed } : t,
              ),
            };
            Object.assign(shell, next);
            return next;
          }
          if (cmd === "shell_current_navigate_view") {
            return {
              location: shell.active_location,
              document_title: "Grouped",
              tab_kind: "web",
              use_iframe: true,
            };
          }
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-4R-2 tab strip polish", async ({ page }) => {
  await page.goto("/");
  const pinned = page.locator('.tab[data-tab-id="1"]');
  await expect(pinned).toBeVisible({ timeout: 15_000 });
  await expect(pinned).toHaveClass(/pinned/);
  await expect(pinned.locator(".tab-close")).toBeHidden();

  const chip = page.locator('.tab-group-chip[data-group-id="7"]');
  await expect(chip).toHaveCount(1);
  await expect(chip).toHaveClass(/group-blue/);

  const grouped = page.locator('.tab[data-tab-id="2"]');
  await expect(grouped.locator(".tab-group-color-dot")).toHaveCount(1);

  const tabsStrip = page.locator("#tabs");
  await expect(tabsStrip).toHaveAttribute("data-cpf4r2-pin-strip", "1");
  await expect(tabsStrip).toHaveAttribute("data-cpf4r2-wheel-bound", "1");

  await expect(page.locator("html")).toHaveAttribute("data-cpf4r2-middle-click-ready", "1");

  await chip.click();
  await expect(chip).toHaveClass(/collapsed/);
});