/**
 * CPF-4.4 — download shelf progress + cancel.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Tab",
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
  bookmark_bar: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: {
    item_count: 1,
    items: [
      {
        id: 1,
        url: "https://example.com/file.bin",
        filename: "file.bin",
        state: "in_progress",
        path: null,
        bytes_written: 500,
        total_bytes: 1000,
        error: null,
        tab_id: 1,
      },
    ],
  },
  settings: { bookmark_bar_visible: false },
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

test.beforeEach(async ({ page }) => {
  let downloads = BASE_SHELL.downloads.items.map((x) => ({ ...x }));
  await page.addInitScript((shell) => {
    let items = shell.downloads.items.map((x) => ({ ...x }));
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          if (cmd === "shell_download_shelf_parity_status") {
            return {
              cpf4_download_shelf_contract: "cpf4-4-download-shelf-v1",
              progress_bar_ready: true,
              open_complete_ready: true,
              cancel_in_flight_ready: true,
              shell_download_ipc_ready: true,
            };
          }
          if (cmd === "shell_cancel_download") {
            const row = items.find((d) => d.id === args.id);
            if (row) {
              row.state = "cancelled";
              row.error = "cancelled";
            }
            return {
              ...shell,
              downloads: { item_count: items.length, items },
              settings: shell.settings,
            };
          }
          if (cmd === "shell_snapshot") {
            return {
              ...shell,
              downloads: { item_count: items.length, items },
              settings: shell.settings,
            };
          }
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
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-4.4 download cancel button", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-download-cancel-ready", "1", {
    timeout: 15_000,
  });
  const cancel = page.locator(".download-cancel").first();
  await expect(cancel).toBeVisible();
  await cancel.click();
  await expect(page.locator(".download-row.download-cancelled")).toBeVisible();
});