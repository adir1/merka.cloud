import { appendFile, readFile } from "node:fs/promises";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const components = [
  "apps/desktop",
  "modules/agent-core",
  "modules/inference-service",
  "modules/memory-service",
];
const stableSemver = /^(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$/;

async function readJson(path) {
  return JSON.parse(await readFile(resolve(root, path), "utf8"));
}

const packageVersions = await Promise.all(
  components.map(async (component) => {
    const manifest = await readJson(`${component}/package.json`);
    return [component, manifest.version];
  }),
);
const tauriVersion = (await readJson("apps/desktop/src-tauri/tauri.conf.json")).version;
const versions = [...packageVersions, ["apps/desktop/src-tauri/tauri.conf.json", tauriVersion]];
const baseVersion = versions[0][1];

if (!stableSemver.test(baseVersion)) {
  throw new Error(`Expected a stable SemVer X.Y.Z version, got ${baseVersion}`);
}

for (const [component, version] of versions) {
  if (version !== baseVersion) {
    throw new Error(`${component} is ${version}; all initial release components must match ${baseVersion}`);
  }
}

const refType = process.env.GITHUB_REF_TYPE;
const refName = process.env.GITHUB_REF_NAME;
const eventName = process.env.GITHUB_EVENT_NAME;
let channel;
let version;

if (refType === "tag") {
  if (!/^v(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)\.(?:0|[1-9]\d*)$/.test(refName ?? "")) {
    throw new Error(`Stable releases require a vX.Y.Z tag, got ${refName}`);
  }

  version = refName.slice(1);
  if (version !== baseVersion) {
    throw new Error(`Tag ${refName} does not match component version ${baseVersion}`);
  }
  channel = "stable";
} else {
  channel = eventName === "pull_request" ? "pr" : refName === "main" ? "main" : "preview";
  const runNumber = process.env.GITHUB_RUN_NUMBER;
  const runAttempt = process.env.GITHUB_RUN_ATTEMPT;

  if (!/^[1-9]\d*$/.test(runNumber ?? "") || !/^[1-9]\d*$/.test(runAttempt ?? "")) {
    throw new Error("GITHUB_RUN_NUMBER and GITHUB_RUN_ATTEMPT must be positive integers");
  }

  version = `${baseVersion}-${runNumber}.${runAttempt}`;
}

const outputs = {
  version,
  tag: `v${version}`,
  channel,
};
const outputFile = process.env.GITHUB_OUTPUT;

if (!outputFile) {
  throw new Error("GITHUB_OUTPUT is required");
}

await appendFile(
  outputFile,
  Object.entries(outputs).map(([name, value]) => `${name}=${value}`).join("\n") + "\n",
);
console.log(`Resolved ${channel} release version ${version}`);
