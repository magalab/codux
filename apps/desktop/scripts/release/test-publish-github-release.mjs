#!/usr/bin/env node
/* global console, process */

import assert from "node:assert/strict";
import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { spawnSync } from "node:child_process";

const root = process.cwd();
const tempDir = fs.mkdtempSync(path.join(os.tmpdir(), "codux-release-publish-test-"));
const artifactsDir = path.join(tempDir, "release-artifacts");
const notesPath = path.join(tempDir, "release-notes.md");

fs.mkdirSync(artifactsDir, { recursive: true });
fs.writeFileSync(notesPath, "Release notes for 2.0.7\n", "utf8");

function writeAsset(name, content = "placeholder") {
  fs.writeFileSync(path.join(artifactsDir, name), content, "utf8");
}

try {
  writeAsset("codux-2.0.7-macos-aarch64.dmg", "versioned-dmg");
  writeAsset("codux-macos-aarch64.dmg", "stable-dmg");
  writeAsset("codux-2.0.7-macos-aarch64.dmg.sha256", "sha");
  writeAsset("codux-2.0.7-windows-x86_64-setup.exe", "versioned-exe");
  writeAsset("codux-windows-x86_64-setup.exe", "stable-exe");

  const result = spawnSync(
    "node",
    ["apps/desktop/scripts/release/publish-github-release.mjs", "--dry-run"],
    {
      cwd: root,
      encoding: "utf8",
      env: {
        ...process.env,
        RELEASE_VERSION: "2.0.7",
        RELEASE_CHANNEL: "stable",
        RELEASE_TAG: "v2.0.7",
        RELEASE_NOTES_PATH: notesPath,
        RELEASE_ARTIFACTS_DIR: artifactsDir,
      },
    },
  );

  assert.equal(result.status, 0, result.stderr || result.stdout);
  assert.match(result.stdout, /Prepared 2 public assets/);
  console.log("release publish test passed");
} finally {
  fs.rmSync(tempDir, { recursive: true, force: true });
}
