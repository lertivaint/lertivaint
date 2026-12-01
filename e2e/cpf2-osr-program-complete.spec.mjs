/**
 * CPF-2R-10 — OSR program-complete bootstrap.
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
          if (cmd === "shell_cpf2_osr_program_parity_status") {
            return {
              cpf2_osr_program_complete_contract: "cpf2-osr-program-complete-v1",
              program_complete_ready: true,
              aggregates_r0_through_r9_ready: true,
              c5_osr_competitor_ready: true,
              p100_parity_percent: 100,
              platform_roster_percent: 100,
              chain_contract_percent: 100,
              felt_chain_target_percent: 98,
              cpf2_osr_program_ready: true,
              cpf2_osr_phase_count: 10,
              multi_tab_fluidity_bridge_ready: true,
              cpf2_osr_multi_tab_lvos_contract: "cpf2-osr-multi-tab-lvos-v1",
              cpf3_fluidity_tab_sync_bridge_contract: "cpf3-fluidity-tab-sync-v1",
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-2 OSR program-complete markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf2-osr-program-complete-contract",
    "cpf2-osr-program-complete-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf2-osr-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf2-osr-phase-count", "10");
  await expect(page.locator("html")).toHaveAttribute("data-cpf2-osr-p100-parity-percent", "100");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf2-osr-platform-roster-percent",
    "100",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf2-osr-chain-contract-percent", "100");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf2-osr-multi-tab-lvos-contract",
    "cpf2-osr-multi-tab-lvos-v1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf2-osr-multi-tab-lvos-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf2-osr-tab-sync-bridge-contract",
    "cpf3-fluidity-tab-sync-v1",
  );
});