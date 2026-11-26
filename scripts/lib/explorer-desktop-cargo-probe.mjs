/** True when pkg-config can resolve GTK stack required by explorer-desktop on Linux. */
import { spawnSync, execFileSync } from "node:child_process";

export function explorerDesktopCargoProbeOk() {
  if (process.platform === "darwin" || process.platform === "win32") {
    return true;
  }
  if (process.env.LERTIVAINT_EXPLORER_DESKTOP_CARGO_SKIP === "1") {
    return false;
  }
  const probe = spawnSync(
    "pkg-config",
    ["--exists", "gdk-3.0", "cairo", "pango"],
    { stdio: "ignore" },
  );
  return probe.status === 0;
}

/** Run filtered explorer-desktop unit test or skip when GTK / probe unavailable. */
export function runExplorerDesktopTestOrSkip(label, testFilter, cwd, options = {}) {
  if (!explorerDesktopCargoProbeOk()) {
    console.log(`${label}: skip explorer-desktop cargo (no GTK / LERTIVAINT_EXPLORER_DESKTOP_CARGO_SKIP)`);
    return;
  }
  const cargoArgs = ["test", "-p", "explorer-desktop", testFilter, "--quiet"];
  if (options.testThreads === 1) {
    cargoArgs.push("--", "--test-threads=1");
  }
  const testOut = execFileSync("cargo", cargoArgs, { cwd, encoding: "utf8" });
  if (!testOut.includes("test result: ok")) {
    console.error(`${label}: FAIL rust test ${testFilter}`);
    process.exit(1);
  }
}