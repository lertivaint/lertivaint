/**
 * CPF Intel saha program kapanışı — bootstrap + operatör diagnostik.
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
          if (cmd === "shell_cpf_intel_field_program_parity_status") {
            return {
              cpf_intel_field_program_contract: "cpf-intel-field-program-signoff-v1",
              intel_field_program_chain_contract: "cpf-intel-field-program-chain-v1",
              cpf_intel_field_program_ready: true,
              cpf12_intel_field_ready: true,
              consumer_surface_program_ready: true,
              cpf_program_r7_ready: true,
              program_parity_gate_ready: true,
              program_signoff_contract: "cpfprogramr7-signoff-v1",
              consumer_surface_contract: "cpf-consumer-surface-program-v1",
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

test("CPF Intel field program bootstrap markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf-intel-field-program-contract",
    "cpf-intel-field-program-signoff-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf-intel-field-program-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf-intel-field-program-chain",
    "cpf-intel-field-program-chain-v1",
  );
});

test("CPF Intel field program operator settings line", async ({ page }) => {
  await page.goto("/");
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("CPF Intel saha programı", { timeout: 10_000 });
  await expect(engine).toContainText("intel-field-technical");
  await expect(engine).toContainText("consumer=1");
});