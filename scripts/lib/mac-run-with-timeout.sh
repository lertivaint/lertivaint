#!/usr/bin/env bash
# Portable timeout for subprocesses (Big Sur has no GNU timeout).
mac_run_with_timeout() {
  local secs="$1"
  shift
  if command -v timeout >/dev/null 2>&1; then
    timeout "$secs" "$@"
    return $?
  fi
  if command -v gtimeout >/dev/null 2>&1; then
    gtimeout "$secs" "$@"
    return $?
  fi
  "$@" &
  local child=$!
  (
    sleep "$secs"
    kill -TERM "$child" 2>/dev/null
  ) &
  local timer=$!
  wait "$child" 2>/dev/null
  local rc=$?
  kill "$timer" 2>/dev/null
  wait "$timer" 2>/dev/null || true
  return "$rc"
}