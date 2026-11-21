/**
 * CPF-4 Chrome %100 — W7 indirme rafı + bookmark saha cilası.
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Example",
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
  bookmark_bar: [
    { id: 10, kind: "folder", title: "Reading", bar_index: 0 },
    { id: 11, kind: "url", title: "Docs", url: "https://docs.example/", bar_index: 1 },
  ],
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
        bytes_written: 400,
        total_bytes: 1000,
        error: null,
        tab_id: 1,
      },
    ],
  },
  settings: { bookmark_bar_visible: true },
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

const MOCK_DOWNLOAD_PARITY = {
  cpf4_download_shelf_contract: "cpf4-4-download-shelf-v1",
  progress_bar_ready: true,
  open_complete_ready: true,
  cancel_in_flight_ready: true,
  shell_download_ipc_ready: true,
};

const MOCK_BOOKMARK_PARITY = {
  cpf4_bookmark_dnd_contract: "cpf4-3-bookmark-dnd-v1",
  bar_reorder_ready: true,
  drop_into_folder_ready: true,
  shell_bookmark_dnd_ipc_ready: true,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(({ shell, downloadParity, bookmarkParity }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_download_shelf_parity_status") return downloadParity;
          if (cmd === "shell_bookmark_dnd_parity_status") return bookmarkParity;
          if (cmd === "shell_current_window_label") return "main";
          return shell;
        },
      },
    };
  }, {
    shell: MOCK_SHELL,
    downloadParity: MOCK_DOWNLOAD_PARITY,
    bookmarkParity: MOCK_BOOKMARK_PARITY,
  });
});

test("CPF-4 Chrome 100 W7 download shelf and bookmark field polish", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W7Markers === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(async () => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
  });

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w7-contract",
    "cpf4-shell-chrome-100-w7-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-field-operator-green",
    "1",
  );

  await expect(page.locator("#download-shelf")).toHaveAttribute("data-cpf4-shell-chrome-100-w7", "1");
  await expect(page.locator("#download-shelf")).toHaveClass(/chrome-download-shelf-polish/);
  await expect(page.locator(".download-progress-percent")).toBeVisible();

  await expect(page.locator("#bookmark-bar")).toHaveAttribute("data-cpf4-shell-chrome-100-bookmark-dnd", "1");
  await expect(page.locator("#bookmark-bar")).toHaveClass(/chrome-bookmark-field-polish/);
  await expect(page.locator(".bookmark-folder")).toBeVisible();
});