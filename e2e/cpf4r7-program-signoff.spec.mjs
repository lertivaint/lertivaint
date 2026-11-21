/**
 * CPF-4R-7 — tüm CPF-4R alt sözleşmeleri bootstrap işaretleri.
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
          if (cmd === "shell_cpf4r_program_parity_status") {
            return {
              cpf4r7_signoff_contract: "cpf4r7-signoff-v1",
              program_parity_gate_ready: true,
              aggregates_r0_through_r6_ready: true,
              cpf4r0_daily_ready: true,
              cpf4r1_omnibox_ready: true,
              cpf4r2_tabs_ready: true,
              cpf4r3_session_ready: true,
              cpf4r4_profiles_ready: true,
              cpf4r5_ui_ready: true,
              cpf4r6_windows_ready: true,
              cpf4_3_bookmark_dnd_ready: true,
              cpf4_4_download_shelf_ready: true,
              real_competitor_r5_ready: true,
              cpf4r_program_ready: true,
              cpf4r_phase_count: 7,
              cpf4r_program_last_wave: "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
            };
          }
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_multi_window_parity_status") {
            return {
              cpf4r6_windows_contract: "cpf4r6-windows-v1",
              keyboard_new_window_shortcut_ready: true,
              window_count: 1,
              current_window_label: "main",
            };
          }
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-4R-7 program signoff markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4r7-signoff-contract",
    "cpf4r7-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r-phase-count", "7");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4r-program-last-wave",
    "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf43-bookmark-dnd-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf44-download-shelf-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-real-competitor-r5-ready", "1");
});