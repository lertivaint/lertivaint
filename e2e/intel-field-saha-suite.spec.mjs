/**
 * Intel saha suite — bootstrap + operatör diagnostik.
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
          if (cmd === "shell_intel_field_saha_suite_parity_status") {
            return {
              intel_field_saha_suite_contract: "intel-field-saha-suite-v1",
              intel_field_saha_suite_ready: true,
              shell_intel_field_program_ready: true,
              fast_chain_ready: true,
              suite_script_ready: true,
              program_parity_gate_ready: true,
              depends_on: "shell-intel-field-program-chain-v1",
              suite_modes: ["fast", "full", "mac"],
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

test("Intel field saha suite bootstrap markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-intel-field-saha-suite-contract",
    "intel-field-saha-suite-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-intel-field-saha-suite-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-intel-field-saha-suite-modes",
    "fast,full,mac",
  );
});

test("Intel field saha suite operator settings line", async ({ page }) => {
  await page.goto("/");
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("Intel saha suite", { timeout: 10_000 });
  await expect(engine).toContainText("intel-field-saha-technical");
  await expect(engine).toContainText("fast_chain=1");
});