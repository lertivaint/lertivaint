/**
 * Yer imi klasörü + sekme grubu — overflow, main.js yüklenmeden önce çalışır (WebKit prompt yok).
 */
(function () {
  if (document.documentElement.dataset.chromeLiteDialogBoot === "1") return;
  document.documentElement.dataset.chromeLiteDialogBoot = "1";

  function bindDialog(dialog) {
    if (!dialog || dialog.dataset.bound === "1") return;
    dialog.dataset.bound = "1";
    const sealHidden = () => dialog.setAttribute("hidden", "");
    dialog.addEventListener("close", sealHidden);
    dialog.addEventListener("cancel", sealHidden);
  }

  function openDialog(dialog, input) {
    window.__lertivaCloseChromeOverflowMenu?.();
    window.__lertivaCloseChromeProfileMenu?.();
    if (!dialog) return false;
    dialog.removeAttribute("hidden");
    document.documentElement.dataset.chromeLiteDialogOpen = "1";
    try {
      if (typeof dialog.showModal === "function") {
        dialog.showModal();
      } else if (typeof dialog.show === "function") {
        dialog.show();
      }
    } catch (err) {
      console.warn("chrome-lite-dialog showModal", err);
      try {
        dialog.show?.();
      } catch {
        /* non-modal fallback */
      }
    }
    dialog.style.zIndex = "2147483646";
    requestAnimationFrame(() => {
      input?.focus();
      input?.select();
    });
    return true;
  }

  function closeDialog(dialog) {
    if (!dialog) return;
    try {
      if (dialog.open) dialog.close();
    } catch {
      /* ignore */
    }
    dialog.setAttribute("hidden", "");
    delete document.documentElement.dataset.chromeLiteDialogOpen;
  }

  async function applyShell(shell) {
    if (shell && typeof window.__lertivaSyncShellChromeView === "function") {
      window.__lertivaSyncShellChromeView(shell);
      return;
    }
    if (shell && typeof window.__lertivaRenderShellChrome === "function") {
      window.__lertivaRenderShellChrome(shell);
      return;
    }
    document.documentElement.dataset.shellChromeRefreshPending = String(Date.now());
  }

  async function invokeShell(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok");
    }
    return fn(cmd, args);
  }

  const folderDialog = document.getElementById("bookmark-folder-dialog");
  const folderForm = document.getElementById("bookmark-folder-form");
  const folderInput = document.getElementById("bookmark-folder-input");
  const groupDialog = document.getElementById("tab-group-dialog");
  const groupForm = document.getElementById("tab-group-form");
  const groupInput = document.getElementById("tab-group-input");

  bindDialog(folderDialog);
  bindDialog(groupDialog);

  function defaultFolderLabel() {
    return (
      folderInput?.getAttribute("placeholder")?.trim() ||
      folderInput?.dataset?.i18nDefault ||
      "Yeni klasör"
    );
  }

  function defaultGroupLabel() {
    return groupInput?.getAttribute("placeholder")?.trim() || "Grup";
  }

  window.__lertivaOpenBookmarkFolderDialog = function lertivaOpenBookmarkFolderDialog() {
    if (folderInput) folderInput.value = defaultFolderLabel();
    return openDialog(folderDialog, folderInput);
  };

  window.__lertivaOpenTabGroupDialog = function lertivaOpenTabGroupDialog() {
    if (groupInput) groupInput.value = defaultGroupLabel();
    return openDialog(groupDialog, groupInput);
  };

  window.__lertivaOpenChromeLiteDialog = openDialog;

  if (folderForm) {
    folderForm.addEventListener("submit", async (event) => {
      const value = event.submitter?.value ?? "";
      if (value === "cancel") {
        event.preventDefault();
        closeDialog(folderDialog);
        return;
      }
      event.preventDefault();
      const title = folderInput?.value?.trim() ?? "";
      closeDialog(folderDialog);
      if (!title) return;
      try {
        if (typeof window.__lertivaShellCreateBookmarkFolder === "function") {
          await window.__lertivaShellCreateBookmarkFolder(title);
          return;
        }
        const shell = await invokeShell("shell_create_bookmark_folder", {
          title,
          parentId: null,
        });
        await applyShell(shell);
        window.__lertivaClearNavError?.();
        window.__lertivaShowChromeToast?.(
          document.documentElement.lang?.startsWith("tr")
            ? "Klasör oluşturuldu"
            : "Folder created",
        );
      } catch (err) {
        console.warn("shell_create_bookmark_folder", err);
        window.__lertivaShowNavError?.(String(err));
      }
    });
  }

  if (groupForm) {
    groupForm.addEventListener("submit", async (event) => {
      const value = event.submitter?.value ?? "";
      if (value === "cancel") {
        event.preventDefault();
        closeDialog(groupDialog);
        return;
      }
      event.preventDefault();
      const label = groupInput?.value?.trim() ?? "";
      closeDialog(groupDialog);
      if (!label) return;
      try {
        if (typeof window.__lertivaShellCreateTabGroup === "function") {
          await window.__lertivaShellCreateTabGroup(label);
          return;
        }
        const shell = await invokeShell("shell_create_tab_group", { label });
        await applyShell(shell);
        window.__lertivaClearNavError?.();
        window.__lertivaShowChromeToast?.(
          document.documentElement.lang?.startsWith("tr")
            ? "Sekme grubu oluşturuldu"
            : "Tab group created",
        );
      } catch (err) {
        console.warn("shell_create_tab_group", err);
        window.__lertivaShowNavError?.(String(err));
      }
    });
  }

  window.__lertivaRegisterShellAction?.(
    "createBookmarkFolder",
    window.__lertivaOpenBookmarkFolderDialog,
  );
  window.__lertivaRegisterShellAction?.("tabGroupAdd", window.__lertivaOpenTabGroupDialog);
})();