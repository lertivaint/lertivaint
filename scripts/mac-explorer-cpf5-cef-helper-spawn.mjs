#!/usr/bin/env node
/**
 * Tek seferlik CEF subprocess helper execute (parent yok — hızlı çıkış beklenir).
 * mac-explorer-cpf5-cef-helper-smoke.sh tarafından çağrılır.
 */
import { spawn } from "node:child_process";

const helper = process.env.HELPER_PATH;
if (!helper) {
  console.error("HELPER_PATH missing");
  process.exit(2);
}

const timeoutMs = Number(process.env.CPF5_HELPER_SPAWN_TIMEOUT_MS ?? 25_000);

const child = spawn(helper, [], {
  env: { ...process.env },
  stdio: ["ignore", "pipe", "pipe"],
});

let stderrTail = "";
child.stderr?.on("data", (chunk) => {
  stderrTail = (stderrTail + String(chunk)).slice(-2000);
});

const result = await new Promise((resolve) => {
  const timer = setTimeout(() => {
    child.kill("SIGTERM");
    setTimeout(() => child.kill("SIGKILL"), 500);
    resolve({ timed_out: true, exit_code: null, signal: "SIGTERM" });
  }, timeoutMs);
  child.on("error", (err) => {
    clearTimeout(timer);
    resolve({ timed_out: false, exit_code: null, spawn_error: err.message });
  });
  child.on("close", (code, signal) => {
    clearTimeout(timer);
    resolve({
      timed_out: false,
      exit_code: code,
      signal: signal ?? null,
      stderr_tail: stderrTail.trim() || undefined,
    });
  });
});

process.stdout.write(`${JSON.stringify(result)}\n`);