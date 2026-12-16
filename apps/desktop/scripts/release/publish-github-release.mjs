#!/usr/bin/env node
/* global console, process */

import fs from "node:fs";
import path from "node:path";
import { spawnSync } from "node:child_process";
import { resolveRepository } from "./repository.mjs";

const root = process.cwd();
const dryRun = process.argv.includes("--dry-run");
const version = requiredEnv("RELEASE_VERSION");
const channel = requiredEnv("RELEASE_CHANNEL");
const tagName = process.env.RELEASE_TAG || `v${version}`;
const repo = resolveRepository();
const notesPath = process.env.RELEASE_NOTES_PATH || path.join(root, "dist", `release-notes-${version}.md`);
const artifactsDir = process.env.RELEASE_ARTIFACTS_DIR || path.join(root, "release-artifacts");
if (!["stable", "beta"].includes(channel)) {
  throw new Error(`RELEASE_CHANNEL must be stable or beta, got ${channel}`);
}
const requireExistingRelease = process.env.RELEASE_REQUIRE_EXISTING === "true";

const uploadAssets = collectAssets(artifactsDir).filter(shouldUploadPublicAsset);
if (!uploadAssets.length) {
  throw new Error(`No public release assets found in ${artifactsDir}`);
}

if (!dryRun) {
  upsertRelease();
  for (const asset of uploadAssets) {
    run("gh", ["release", "upload", tagName, "--repo", repo, "--clobber", `${asset.path}#${asset.name}`]);
  }
}

console.log(
  `${dryRun ? "Prepared" : "Published"} ${uploadAssets.length} public assets to ${repo}@${tagName} (${channel})`,
);

function requiredEnv(name) {
  const value = process.env[name]?.trim();
  if (!value) {
    throw new Error(`${name} is required`);
  }
  return value;
}

function collectAssets(dir) {
  return walk(dir)
    .filter((file) => !file.endsWith(".blockmap"))
    .map((file) => ({
      path: file,
      name: normalizeAssetName(path.relative(dir, file)),
      ext: path.extname(file),
    }));
}

function walk(dir) {
  if (!fs.existsSync(dir)) return [];
  const entries = fs.readdirSync(dir, { withFileTypes: true });
  return entries.flatMap((entry) => {
    const file = path.join(dir, entry.name);
    return entry.isDirectory() ? walk(file) : [file];
  });
}

function normalizeAssetName(relativePath) {
  return relativePath
    .split(path.sep)
    .join("-")
    .replace(/[ ()[\]{}]/g, ".")
    .replace(/\.\./g, ".")
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "");
}

function shouldUploadPublicAsset(asset) {
  const lower = asset.name.toLowerCase();
  if (lower.endsWith(".sha256") || lower.endsWith(".sig")) return false;
  if (lower.endsWith(".app.zip") || lower.endsWith(".zip")) return false;
  if (lower.includes("-debug")) return false;
  if (isVersionedUserInstallerAsset(lower)) return false;
  if (asset.ext === ".exe" && !lower.endsWith("-setup.exe")) return false;
  return [".dmg", ".exe", ".msi"].includes(asset.ext);
}

function isVersionedUserInstallerAsset(lowerName) {
  return (
    /^codux-\d+\.\d+\.\d+(?:-[a-z0-9.]+)?-macos-(?:aarch64|x86_64|universal)\.dmg$/.test(lowerName) ||
    /^codux-\d+\.\d+\.\d+(?:-[a-z0-9.]+)?-windows-x86_64-setup\.exe$/.test(lowerName)
  );
}

function run(command, args) {
  const result = spawnSync(command, args, { stdio: "inherit", env: process.env });
  if (result.status !== 0) {
    throw new Error(`${command} ${args.join(" ")} failed with exit code ${result.status}`);
  }
}

function upsertRelease() {
  const releaseFlag = channel === "beta" ? "--latest=false" : "--latest";
  const releaseExists =
    spawnSync("gh", ["release", "view", tagName, "--repo", repo], {
      stdio: "ignore",
      env: process.env,
    }).status === 0;
  if (!releaseExists && requireExistingRelease) {
    throw new Error(`Release ${tagName} does not exist.`);
  }
  const verb = releaseExists ? "edit" : "create";
  run("gh", [
    "release",
    verb,
    tagName,
    "--repo",
    repo,
    "--title",
    `Codux ${version}`,
    "--notes-file",
    notesPath,
    releaseFlag,
  ]);
}
