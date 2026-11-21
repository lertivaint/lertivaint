/**
 * CPF-4.3 — bookmark bar reorder + drop into folder.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Tab",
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
    {
      bar_index: 0,
      id: 10,
      kind: "folder",
      title: "Work",
      url: null,
      child_count: 0,
    },
    {
      bar_index: 1,
      id: 11,
      kind: "url",
      title: "Docs",
      url: "https://docs.example/",
      child_count: 0,
    },
  ],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: { bookmark_bar_visible: true },
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    let bookmarkBar = shell.bookmark_bar.map((x) => ({ ...x }));
    const folderChildren = new Map([[10, []]]);
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          if (cmd === "shell_bookmark_dnd_parity_status") {
            return {
              cpf4_bookmark_dnd_contract: "cpf4-3-bookmark-dnd-v1",
              bar_reorder_ready: true,
              drop_into_folder_ready: true,
              shell_bookmark_dnd_ipc_ready: true,
            };
          }
          if (cmd === "shell_move_bookmark_to_folder") {
            const item = bookmarkBar.splice(args.barIndex, 1)[0];
            const folder = bookmarkBar.find((b) => b.id === args.folderId);
            if (folder) folder.child_count = (folder.child_count ?? 0) + 1;
            const kids = folderChildren.get(args.folderId) ?? [];
            kids.push({
              id: item.id,
              kind: "url",
              title: item.title,
              url: item.url,
            });
            folderChildren.set(args.folderId, kids);
            return { ...shell, bookmark_bar: bookmarkBar, settings: shell.settings };
          }
          if (cmd === "shell_bookmark_folder_children") {
            return folderChildren.get(args.folderId) ?? [];
          }
          if (cmd === "shell_reorder_bookmark_bar") {
            const item = bookmarkBar.splice(args.fromIndex, 1)[0];
            bookmarkBar.splice(args.toIndex, 0, item);
            bookmarkBar = bookmarkBar.map((b, i) => ({ ...b, bar_index: i }));
            return { ...shell, bookmark_bar: bookmarkBar, settings: shell.settings };
          }
          if (cmd === "shell_snapshot") {
            return { ...shell, bookmark_bar: bookmarkBar, settings: shell.settings };
          }
          if (cmd === "shell_session_restore_snapshot") {
            return { tab_count: 1, persist_version: 39 };
          }
          if (cmd === "shell_chrome_parity_status") {
            return {
              chrome_parity_contract: "cpf4-r5-v1",
              cpf4r0_daily_contract: "cpf4r0-daily-v1",
              daily_driver_contract_ready: true,
              daily_driver_mac_ready: false,
              daily_driver_golden_flows: [],
            };
          }
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-4.3 bookmark drag into folder", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-bookmark-folder-drop-ready",
    "1",
    { timeout: 15_000 },
  );
  const docs = page.locator('.bookmark-chip-wrap[data-bookmark-bar-index="1"]');
  const folder = page.locator(".bookmark-chip.bookmark-folder").first();
  await expect(docs).toBeVisible();
  await expect(folder).toBeVisible();
  await docs.dragTo(folder);
  await expect(page.locator(".bookmark-chip-wrap")).toHaveCount(1);
  await folder.click();
  await expect(page.locator(".bookmark-folder-row")).toHaveCount(1);
});