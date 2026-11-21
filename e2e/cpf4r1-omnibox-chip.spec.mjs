/**
 * CPF-4R-1 — omnibox güvenlik / arama chip (mock Tauri).
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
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
  settings: {},
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_session_restore_snapshot") {
            return { tab_count: 1, persist_version: 39 };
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
          if (cmd === "shell_current_navigate_view") {
            return {
              location: "https://example.com/",
              document_title: "Example",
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

test("CPF-4R-1 omnibox chips", async ({ page }) => {
  await page.goto("/index.html");
  const chip = page.locator("#omnibox-page-info");
  const omnibox = page.locator("#omnibox");

  await omnibox.fill("https://example.com/");
  await expect(chip).toHaveClass(/omnibox-page-info-secure/);

  await omnibox.fill("http://insecure.example/");
  await expect(chip).toHaveClass(/omnibox-page-info-insecure/);

  await omnibox.fill("lertiva explorer");
  await expect(chip).toHaveClass(/omnibox-page-info-search/);
});