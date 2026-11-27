#!/usr/bin/env node
/** Chrome-parity omnibox: nav cluster → white pill address bar → star inside. */
import { readFileSync } from "node:fs";

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const css = readFileSync("apps/explorer-desktop/ui/product-premium.css", "utf8");
const errors = [];

const order = html.indexOf("toolbar-nav-cluster");
const addr = html.indexOf('id="address-bar"');
const back = html.indexOf('id="nav-back"');
const omnibox = html.indexOf('id="omnibox"');
const star = html.indexOf('id="bookmark-add"');
if (order < 0 || addr < 0 || back < order || addr < back) {
  errors.push("DOM order: toolbar-nav-cluster → address-bar expected");
}
if (omnibox < addr || star < omnibox) {
  errors.push("address-bar should wrap omnibox then bookmark-add");
}
if (!html.includes("address-bar-bookmark")) {
  errors.push("bookmark-add missing address-bar-bookmark");
}
if (!html.includes("nav-go-compact visually-hidden")) {
  errors.push("Git submit should be visually hidden (Enter navigates)");
}
if (!css.includes(".address-bar:focus-within")) {
  errors.push("product-premium.css missing address-bar focus ring");
}
if (!html.includes("omnibox-placeholder")) {
  errors.push("omnibox placeholder i18n missing");
}
if (!html.includes('id="toolbar-trailing"')) {
  errors.push("toolbar-trailing wrapper missing (full-width address bar)");
}
if (!css.includes("flex-direction: column")) {
  errors.push("omnibox-row should stack primary + secondary toolbar rows");
}
if (!html.includes("toolbar-primary-row")) {
  errors.push("toolbar-primary-row missing");
}
if (!html.includes("chrome-overflow-menu")) {
  errors.push("chrome-overflow-menu missing");
}
if (!html.includes("chrome-overflow-toggle")) {
  errors.push("chrome-overflow-toggle missing");
}
if (!html.includes("shell-actions-registry.js")) {
  errors.push("shell-actions-registry.js script missing");
}
if (!html.includes("chrome-toolbar-boot.js")) {
  errors.push("chrome-toolbar-boot.js script missing");
}
if (!html.includes("chrome-overflow-boot.js")) {
  errors.push("chrome-overflow-boot.js script missing");
}
if (!html.includes('data-shell-action="openHistoryPanel"')) {
  errors.push("overflow menu missing openHistoryPanel shell action");
}
if (!html.includes("chrome-overflow-default-browser-promo")) {
  errors.push("overflow menu missing default browser promo row");
}
if (!html.includes('data-shell-action="openDefaultBrowserSettings"')) {
  errors.push("overflow menu missing openDefaultBrowserSettings shell action");
}
if (!html.includes("chrome-overflow-menu-bind.js")) {
  errors.push("chrome-overflow-menu-bind.js missing (single overflow action delegate)");
}
if (!html.includes('data-chrome-menu-accel="newTab"')) {
  errors.push("overflow menu missing Chrome-style keyboard accel hints");
}
if (!html.includes('id="bookmark-folder-dialog"')) {
  errors.push("bookmark-folder-dialog missing (Tauri-safe folder prompt)");
}
if (!html.includes('id="tab-group-dialog"')) {
  errors.push("tab-group-dialog missing (Tauri-safe tab group prompt)");
}
if (!html.includes("toolbar-omnibox-trailing")) {
  errors.push("toolbar-omnibox-trailing missing (profile + ⋮ outside address pill)");
}
if (!html.includes("shell-profile-badge-avatar")) {
  errors.push("shell-profile-badge-avatar missing (Chrome circular profile)");
}
if (!html.includes("chrome-overflow-toolbar")) {
  errors.push("chrome-overflow-toolbar class missing");
}
if (html.includes("address-bar-overflow")) {
  errors.push("profile/overflow must not use address-bar-overflow inside omnibox pill");
}
if (!css.includes("flex: 1 1 auto") && !css.includes("flex: 1 1 0%")) {
  errors.push("address-bar flex grow missing");
}
if (!css.includes("shell-profile-badge-toolbar #shell-profile-badge-label")) {
  errors.push("profile badge must not show default text in omnibox pill");
}
if (!css.includes("toolbar-omnibox-trailing")) {
  errors.push("toolbar-omnibox-trailing styles missing");
}

if (errors.length) {
  console.error("verify-omnibox-chrome-parity: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-omnibox-chrome-parity: ok");