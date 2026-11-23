/**
 * CPF-5 Intel günlük sürücü — bootstrap + operatör diagnostik.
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
  await page.addInitScript(({ shell }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_cpf5_intel_field_signoff_parity_status") {
            return {
              cpf5_intel_field_signoff_contract: "cpf5-intel-field-signoff-v1",
              cpf5_intel_field_chain_contract: "cpf5-intel-field-chain-v1",
              cpf5_intel_field_signoff_ready: true,
              cpf4_intel_field_signoff_ready: true,
              sandbox_field_signoff_ready: true,
              cpf5_sandbox_security_ready: true,
              cpf5r7_program_ready: true,
              program_parity_gate_ready: true,
              depends_on: "cpf4-intel-field-signoff-v1",
              sandbox_field_contract: "cpf5-sandbox-field-100-signoff-v1",
              program_signoff_contract: "cpf5-sandbox-r6-program-v1",
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-12",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, { shell: BASE_SHELL });
});

test("CPF-5 Intel field signoff bootstrap markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf5-intel-field-signoff-contract",
    "cpf5-intel-field-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-intel-field-signoff-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf5-intel-field-chain",
    "cpf5-intel-field-chain-v1",
  );
});

test("CPF-5 Intel field signoff operator settings line", async ({ page }) => {
  await page.goto("/");
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("CPF-5 Intel", { timeout: 10_000 });
  await expect(engine).toContainText("cpf5-intel-field-technical");
  await expect(engine).toContainText("cpf4=1");
});