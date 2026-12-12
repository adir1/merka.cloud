# ADR 0002: Desktop and service release artifacts

- **Status:** Accepted for the initial local-testing release pipeline
- **Date:** 2026-12-12

## Context

The desktop shell, `agent-core`, `inference-service`, and `memory-service` are in
one Bun workspace, but a first desktop install needs downloadable, versioned
artifacts for more than the UI. The service processes are currently health-check
scaffolds, and neither the installer nor background update manager is
implemented. Releases therefore establish a repeatable packaging contract for
local testing; they do not imply that setup or automatic updates are ready.

The repository distinguishes the fixed local services from future extensions.
The two additional baseline packages in this decision are services, not
third-party extensions.

## Decisions

1. **Version scheme.** Use Semantic Versioning 2.0.0. Keep the four initial
   release components on one compatible release-train version:
   `apps/desktop/package.json`, `apps/desktop/src-tauri/tauri.conf.json`, and
   the three service `package.json` files must have the same `X.Y.Z` version.
   The workflow validates this invariant. Pushes to `main` produce
   `X.Y.Z-<run-number>.<run-attempt>` prereleases; the release manifest records
   the `main` channel. Windows prereleases use NSIS only because Tauri's MSI
   bundler restricts prerelease version identifiers. A stable GitHub Release
   is produced only from a `vX.Y.Z` tag
   matching all four component versions.
   A maintainer chooses the next MAJOR, MINOR, or PATCH version based on the
   public contract; CI does not infer a compatibility bump from commit text.
   Keep the root Bun lockfile synchronized when versions change. The baseline
   services may split into independent SemVer streams once their compatibility
   contracts and update manager support it.
2. **Desktop platform targets.** Publish Tauri desktop installers for Windows
   x64 and ARM64 (NSIS on prereleases; MSI and NSIS on stable releases) and
   Apple Silicon macOS arm64 (DMG).
   Publish standalone Bun-compiled executables for `agent-core`,
   `inference-service`, and `memory-service` on those same OS/architecture
   combinations. Do not build Intel macOS or Linux artifacts in the initial
   workflow. Keep the desktop app separate from the per-user `~/merka/`
   service home.
3. **Mobile SDK targets.** The mobile app targets the latest stable iOS SDK
   supported by the selected Xcode release and the latest stable Android SDK
   (`compileSdk` and `targetSdk`) at release time. Pin the selected Xcode,
   Expo, Android SDK, and build-tool versions for each release to keep builds
   reproducible; update those pins deliberately when adopting newer stable
   SDKs. The minimum supported iOS and Android OS versions are separate
   decisions and are not set here. Do not publish mobile release artifacts
   until production build and signing/distribution configuration is defined.
4. **First-install order and ownership.** Bootstrap mode delivers and manages
   the desktop shell and the first required service, `agent-core`. The first
   startup gate prompts for and installs `agent-core`; launching and health
   verification before installing or starting its two managed subprocesses
   remains future work. `agent-core` will own their lifecycle and background
   reconciliation of approved services and extensions. The desktop bootstrap
   remains responsible for delivering or updating itself and `agent-core`;
   closing its window does not stop services.
5. **Updates.** An approved service or extension origin authorizes background
   updates to the latest compatible release without a per-version prompt.
   Stage downloads, verify publisher-signed release metadata and artifact
   digests, check compatibility, activate atomically, health-check, and retain
   a rollback path. Do not execute a package during discovery. This is a
   design requirement, not implemented behavior.
6. **Release integrity.** Each GitHub Release includes a machine-readable
   manifest with component, SemVer version, OS, architecture, artifact name,
   size, SHA-256 digest, source commit, and channel, plus a `SHA256SUMS` file.
   GitHub Actions also generates build-provenance attestations for the release
   assets. Checksums and provenance are useful verification evidence, but are
   not a substitute for the publisher-signed update metadata required by the
   bootstrapper. Do not enable unattended installation or updating from these
   releases until the signed-metadata format, trusted key, and verifier are
   implemented. Releases are immutable: CI refuses to replace assets under an
   existing tag; publish a new SemVer prerelease or stable version instead.
   The official release source is `worlddelights/merka.cloud`. The initial
   interactive first-start bootstrap accepts explicit user approval,
   downloads only the exact repository asset selected for the displayed
   release, and verifies its bytes against GitHub's HTTPS release API SHA-256
   digest. This authenticates the download path and detects corruption but is
   not a publisher signature; it is not sufficient for unattended
   installation or background updates.
7. **Unsigned local-testing builds.** The initial workflow does not code-sign
   or notarize desktop installers. Document and address OS warnings when
   testing; define publisher identity, signing-key custody, rotation, and
   notarization before production distribution.

## Consequences

- A merge to `main` creates a uniquely versioned GitHub prerelease containing
  the tested desktop and service binaries. A matching SemVer tag creates a
  stable release.
- The package set is staged as independent artifacts even though its baseline
  versions initially move together. The release manifest gives future
  installers and the agent a stable inventory to consume.
- The native desktop app can now interactively install `agent-core` and record
  its version, but it does not yet launch or supervise the agent, manage its
  subprocesses, reconcile installed package versions, or perform updates.
  These releases must not be presented as a completed setup wizard.
- Inference may later need platform-specific native dependencies and model
  runtime packaging; the current Bun-compiled scaffold does not solve those
  requirements.

## References

- [Semantic Versioning 2.0.0](https://semver.org/)
- [Tauri Windows prerelease version constraint](https://github.com/tauri-apps/tauri/issues/5286)
- [Desktop-first setup](../architecture/desktop-first-setup.md)
- [Extensibility and services](../architecture/extensibility.md)
- [File layout and installation](../architecture/file-layout.md)
- [Tauri Windows installer targets](https://v2.tauri.app/distribute/windows-installer/)
- [GitHub-hosted runner architectures](https://docs.github.com/actions/reference/runners/github-hosted-runners)
- [Bun executable targets](https://bun.com/docs/compiler/executables)
