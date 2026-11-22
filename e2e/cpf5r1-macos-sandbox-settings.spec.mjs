/**
 * CPF-5R-1 — macOS helper + seatbelt IPC yüzeyi (mock).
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
          if (cmd === "shell_sandbox_parity_status") {
            return {
              sandbox_cpf5_contract: "cpf5-sandbox-v1",
              cpf5r0_platform_contract: "cpf5r0-platform-v1",
              cpf5r1_macos_contract: "cpf5r1-macos-v1",
              platform_phase: "linux-capability-matrix",
              linux_seccomp_profile: "capability-only",
              sandbox_enforcement_enabled: false,
              platform_stub_gate_ready: true,
              linux_capability_matrix_ready: true,
              seccomp_profile_ready: true,
              capability_row_count: 6,
              cef_runtime_ready: false,
              macos_cef_helper_runtime: false,
              cef_subprocess_helper_ready: true,
              macos_seatbelt_renderer: false,
              macos_seatbelt_profile_ready: true,
              site_permission_override_count: 0,
              tab_count: 1,
              field_tier: "beta_daily",
              field_completeness_percent: 48,
              sandbox_enforce_effective: false,
              macos_seatbelt_effective: false,
              macos_desktop_beta: true,
              macos_embedded_cef_in_app: true,
              cef_subprocess_helper_path:
                "/Applications/Lertivaint Explorer.app/Contents/MacOS/cef_subprocess_helper",
              windows_stub_roadmap_ready: false,
              active_site_slots: 0,
              permission_kind_count: 3,
              sdl_audit_strict: false,
              sdl_deny_strict: false,
              sdl_threat_review_recorded: false,
              sdl_bounty_sla_acknowledged: false,
              sdl_production_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.89",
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

test("CPF-5R-1 macOS sandbox markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf5r1-macos-contract",
    "cpf5r1-macos-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-cef-helper-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-macos-seatbelt-profile-ready", "1");

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("seatbelt-profile");
  await expect(engine).toContainText("helper=1");
  await expect(engine).toContainText("48%");
  await expect(engine).toContainText("cef_subprocess_helper");
  await expect(engine).toContainText("günlük beta");
  await expect(engine).toContainText("Saha kapsamı");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-field-tier", "beta_daily");
  await expect(page.locator("html")).toHaveAttribute("data-cpf5-field-completeness", "48");
});