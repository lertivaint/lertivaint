#!/usr/bin/env node
/**
 * Build and run integration-production-server (requires DATA_ROOT + Bearer token).
 */
import { spawn } from "node:child_process";
import { execSync } from "node:child_process";

const port = process.env.LERTIVAINT_PRODUCTION_SERVER_PORT ?? "9765";
const base = `http://127.0.0.1:${port}`;

execSync("cargo build -p integration-production-server", { stdio: "inherit" });

console.log("");
console.log("# Required:");
console.log("# export LERTIVAINT_DATA_ROOT=/path/to/integration fixtures");
console.log("# export LERTIVAINT_INTEGRATION_SERVER_TOKEN=<secret>");
console.log(`export LERTIVAINT_ZIP_SERVICE_URL=${base}`);
console.log(`export LERTIVAINT_ARC_SERVICE_URL=${base}`);
console.log(`export LERTIVAINT_PAGE_SERVICE_URL=${base}`);
console.log("");

const child = spawn(
  "cargo",
  ["run", "-p", "integration-production-server", "--quiet"],
  {
    stdio: "inherit",
    env: {
      ...process.env,
      LERTIVAINT_PRODUCTION_SERVER_PORT: port,
    },
  }
);

child.on("exit", (code) => process.exit(code ?? 0));
