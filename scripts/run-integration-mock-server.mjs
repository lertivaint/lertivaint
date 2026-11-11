#!/usr/bin/env node
/**
 * Build and run apps/integration-mock-server; prints env exports for desktop/dev.
 */
import { spawn } from "node:child_process";
import { execSync } from "node:child_process";

const port = process.env.LERTIVAINT_MOCK_SERVER_PORT ?? "9765";
const base = `http://127.0.0.1:${port}`;

execSync("cargo build -p integration-mock-server", { stdio: "inherit" });

console.log("");
console.log("# Point integrations at the local mock (file backend inside server process):");
console.log(`export LERTIVAINT_MOCK_SERVER_PORT=${port}`);
console.log(`export LERTIVAINT_ZIP_SERVICE_URL=${base}`);
console.log(`export LERTIVAINT_ARC_SERVICE_URL=${base}`);
console.log(`export LERTIVAINT_PAGE_SERVICE_URL=${base}`);
console.log("");

const child = spawn(
  "cargo",
  ["run", "-p", "integration-mock-server", "--quiet"],
  {
    stdio: "inherit",
    env: { ...process.env, LERTIVAINT_MOCK_SERVER_PORT: port },
  }
);

child.on("exit", (code) => process.exit(code ?? 0));
