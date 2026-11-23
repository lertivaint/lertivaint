/**
 * CPF-5R-4 — SDL gate markers (mock).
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
          if (cmd === "shell_sandbox_parity_status") {
            return {
              sandbox_cpf5_contract: "cpf5-sandbox-v1",
              cpf5r0_platform_contract: "cpf5r0-platform-v1",
              cpf5r1_macos_contract: "cpf5r1-macos-v1",
              cpf5r2_windows_contract: "cpf5r2-windows-v1",
              cpf5r3_security_contract: "cpf5r3-security-v1",
              cpf5r4_sdl_contract: "cpf5r4-sdl-v1",
              platform_phase: "linux-capability-matrix",
              linux_seccomp_profile: "capability-only",
              platform_stub_gate_ready: true,
              linux_capability_matrix_ready: true,
              seccomp_profile_ready: true,
              cef_subprocess_helper_ready: true,
              macos_seatbelt_profile_ready: true,
              windows_stub_roadmap_ready: true,
              active_site_slots: 0,
              site_permission_catalog_ready: true,
              permission_kind_count: 3,
              sdl_audit_strict: true,
              sdl_deny_strict: true,
              sdl_threat_review_recorded: true,
              sdl_bounty_sla_acknowledged: true,
              sdl_production_ready: true,
              site_permission_override_count: 0,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.92",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-5",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-5R-4 SDL bootstrap and settings row", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf5r4-sdl-contract",
    "cpf5r4-sdl-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-sdl-production-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-sdl-threat-review", "1");

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#settings-engine-status")).toContainText("SDL=", {
    timeout: 10_000,
  });
  await expect(page.locator("#settings-engine-status")).toContainText("prod=1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5r4-sdl-settings-surface", "1");
});