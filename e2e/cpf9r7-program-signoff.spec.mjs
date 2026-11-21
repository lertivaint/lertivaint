/**
 * CPF-9R-7 — Sync/PWA program signoff bootstrap.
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

const WAVE = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_cpf9r_program_parity_status") {
            return {
              cpf9r7_signoff_contract: "cpf9r7-signoff-v1",
              program_parity_gate_ready: true,
              aggregates_r0_ready: true,
              cpf9r0_roundtrip_ready: true,
              cpf9_sync_pwa_ready: true,
              c13_sync_competitor_ready: true,
              cpf9r_program_ready: true,
              cpf9r_phase_count: 1,
              cpf9r_program_last_wave: "0.0.126-cpfshellrealcompetitorprogram-program-signoff",
            };
          }
          if (cmd === "shell_sync_pwa_parity_status") {
            return {
              local_first_default: true,
              two_device_roundtrip_ready: true,
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-9R-7 program signoff markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf9r7-signoff-contract",
    "cpf9r7-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf9r-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf9r-phase-count", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf9r-program-last-wave", WAVE);
  await expect(page.locator("html")).toHaveAttribute("data-cpf9-sync-pwa-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-c13-sync-competitor-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf9r0-roundtrip-ready", "1");
});