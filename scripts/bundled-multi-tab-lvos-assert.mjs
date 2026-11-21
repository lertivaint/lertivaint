#!/usr/bin/env node
import { readFileSync } from "node:fs";
import {
  cpf2OsrMultiTabLvosOk,
  shrinkOsrBase64InText,
} from "./bundled-smoke-chain-nav-from-out.mjs";

const path = process.argv[2];
const tabIds = process.argv[3]
  ? process.argv[3].split(",").map((n) => Number(n))
  : [1, 2];
if (!path) {
  process.exit(2);
}
const text = shrinkOsrBase64InText(readFileSync(path, "utf8"));
if (!cpf2OsrMultiTabLvosOk(text, tabIds)) {
  process.exit(1);
}
process.exit(0);