import { createHash } from "node:crypto";
import {
  copyFile,
  mkdir,
  readFile,
  readdir,
  writeFile,
} from "node:fs/promises";
import { basename, join, resolve } from "node:path";

function option(name) {
  const index = process.argv.indexOf(name);
  if (index < 0 || !process.argv[index + 1]) {
    throw new Error(`Missing required option ${name}`);
  }
  return process.argv[index + 1];
}

async function walk(directory) {
  const entries = await readdir(directory, { withFileTypes: true });
  const files = [];

  for (const entry of entries) {
    const entryPath = join(directory, entry.name);
    if (entry.isDirectory()) {
      files.push(...(await walk(entryPath)));
    } else if (entry.isFile()) {
      files.push(entryPath);
    } else {
      throw new Error(`Unsupported artifact entry: ${entryPath}`);
    }
  }

  return files;
}

const artifactsDirectory = resolve(option("--assets-dir"));
const version = option("--version");
const commit = option("--commit");
const channel = option("--channel");
const semver =
  /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)(?:-[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?(?:\+[0-9A-Za-z-]+(?:\.[0-9A-Za-z-]+)*)?$/;
if (!semver.test(version)) {
  throw new Error(`Invalid SemVer release version: ${version}`);
}
if (!/^[a-f\d]{40,64}$/i.test(commit)) {
  throw new Error(`Invalid source commit SHA: ${commit}`);
}
if (!["stable", "main", "pr", "preview"].includes(channel)) {
  throw new Error(`Invalid release channel: ${channel}`);
}

const publishDirectory = join(artifactsDirectory, "published");
const targetArchitectures = [
  ["windows", "x64"],
  ["windows", "arm64"],
  ["macos", "arm64"],
];
const expectedGroups = [
  ...targetArchitectures.map(([os, architecture]) => `desktop-${os}-${architecture}`),
  ...["agent-core", "inference-service", "memory-service"].flatMap((service) => [
    ...targetArchitectures.map(([os, architecture]) => `${service}-${os}-${architecture}`),
  ]),
];
const groups = (await readdir(artifactsDirectory, { withFileTypes: true }))
  .filter((entry) => entry.isDirectory() && entry.name !== "published")
  .map((entry) => entry.name);

for (const group of expectedGroups) {
  if (!groups.includes(group)) {
    throw new Error(`Required build artifact is missing: ${group}`);
  }
}

await mkdir(publishDirectory, { recursive: true });
const publishedNames = new Set();
const artifacts = [];

for (const group of expectedGroups) {
  const match =
    /^(desktop|agent-core|inference-service|memory-service)-(windows|macos)-(x64|arm64)$/.exec(group);
  if (!match) {
    throw new Error(`Invalid artifact group name: ${group}`);
  }

  const [, componentName, os, architecture] = match;
  const component = componentName === "desktop" ? "merka-desktop" : componentName;
  const files = await walk(join(artifactsDirectory, group));

  if (files.length === 0) {
    throw new Error(`Build artifact is empty: ${group}`);
  }
  if (component === "merka-desktop" && os === "windows") {
    const extensions = new Set(files.map((file) => file.slice(file.lastIndexOf(".")).toLowerCase()));
    const hasMsi = extensions.has(".msi");
    if (!extensions.has(".exe") || (channel === "stable") !== hasMsi) {
      throw new Error(
        channel === "stable"
          ? "Stable Windows desktop artifacts must contain both MSI and NSIS installers"
          : "Windows prerelease artifacts must contain an NSIS installer and must not contain an MSI",
      );
    }
  }
  if (component === "merka-desktop" && os === "macos" && !files.some((file) => file.endsWith(".dmg"))) {
    throw new Error("macOS desktop artifact must contain a DMG");
  }
  if (
    component !== "merka-desktop" &&
    os === "windows" &&
    files.some((file) => !file.toLowerCase().endsWith(".exe"))
  ) {
    throw new Error(`Windows service artifact must contain only .exe files: ${group}`);
  }

  for (const file of files) {
    const sourceName = basename(file);
    const name =
      component === "merka-desktop"
        ? `merka-desktop-${os}-${architecture}-${sourceName}`
        : sourceName;
    if (publishedNames.has(name)) {
      throw new Error(`Release asset filename collision: ${name}`);
    }
    publishedNames.add(name);
    const destination = join(publishDirectory, name);
    await copyFile(file, destination);
    const contents = await readFile(destination);
    const extension = name.slice(name.lastIndexOf(".")).toLowerCase();

    artifacts.push({
      component,
      version,
      os,
      architecture,
      kind:
        component === "merka-desktop"
          ? extension === ".dmg"
            ? "disk-image"
            : extension === ".msi"
              ? "msi-installer"
              : "nsis-installer"
          : "executable",
      name,
      sizeBytes: contents.length,
      sha256: createHash("sha256").update(contents).digest("hex"),
    });
  }
}

artifacts.sort((left, right) => left.name.localeCompare(right.name));

const manifest = {
  schemaVersion: 1,
  releaseVersion: version,
  channel,
  sourceCommit: commit,
  createdAt: new Date().toISOString(),
  artifacts,
};
const manifestPath = join(publishDirectory, "release-manifest.json");
await writeFile(manifestPath, `${JSON.stringify(manifest, null, 2)}\n`);

const checksumFiles = [...artifacts.map((artifact) => artifact.name), "release-manifest.json"];
const checksums = [];
for (const name of checksumFiles) {
  const contents = await readFile(join(publishDirectory, name));
  const hash = createHash("sha256").update(contents).digest("hex");
  checksums.push(`${hash}  ${name}`);
}
await writeFile(join(publishDirectory, "SHA256SUMS"), `${checksums.join("\n")}\n`);

console.log(`Prepared ${artifacts.length} release assets for ${version}`);
