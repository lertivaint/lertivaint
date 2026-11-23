/**
 * CPF-7 program R6 — program saha kapanış satırı (mock).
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
  await page.addInitScript(() => {
    localStorage.setItem("lertivaint-shell-developer-surface", "1");
  });
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_extensions_parity_status") {
            return {
              extensions_cpf7_contract: "cpf7-extensions-v1",
              baseline_contract: "cpf7-extensions-baseline-v1",
              field_tier: "beta_daily",
              field_completeness_percent: 85,
              production_gate_ready: false,
              mvp_smoke_script_ready: true,
              runtime_host_ipc_ready: true,
              golden_five_manifests_ready: true,
            };
          }
          if (cmd === "shell_engine_status") {
            return { app_version: "0.0.94", content_mode: "iframe", smoke_urls: [] };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-7 program R6 signoff settings line", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf7-extensions-program-r6", "1", {
    timeout: 15_000,
  });

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("cpf7-extensions-program-signoff", { timeout: 10_000 });
  await expect(engine).toContainText("%85");
});