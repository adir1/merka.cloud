import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { mountBootstrap } from "./bootstrap";

interface AgentCoreRelease {
  version: string;
  channel: "stable" | "prerelease";
  assetName: string;
  releaseUrl: string;
}

interface InstallProgress {
  phase: "downloading" | "verifying" | "installing" | "complete";
  downloadedBytes: number;
  totalBytes: number;
  progress: number;
}

function renderLoading(app: HTMLDivElement, message: string): void {
  app.innerHTML = `
    <main class="first-start">
      <section class="first-start-card" aria-live="polite">
        <p class="eyebrow">MERKA DESKTOP</p>
        <h1>Getting things ready.</h1>
        <p class="lead startup-message"></p>
      </section>
    </main>
  `;
  const status = app.querySelector<HTMLElement>(".startup-message");
  if (status) status.textContent = message;
}

function renderInstallPrompt(app: HTMLDivElement, release: AgentCoreRelease): void {
  app.innerHTML = `
    <main class="first-start">
      <section class="first-start-card" role="dialog" aria-modal="true" aria-labelledby="first-start-title">
        <p class="eyebrow">FIRST-TIME SETUP</p>
        <h1 id="first-start-title">Install the Merka agent?</h1>
        <p class="lead">Merka Desktop needs the local agent to continue. It runs in your user account and keeps working when this window is closed.</p>
        <p class="release-version">Available release <strong></strong><span></span></p>
        <p class="release-integrity">Downloaded from GitHub and checked against its published SHA-256 digest.</p>
        <p class="setup-error" role="alert" hidden></p>
        <section class="install-progress" aria-live="polite" hidden>
          <label for="agent-install-progress"></label>
          <progress id="agent-install-progress" max="100" value="0"></progress>
          <p class="progress-detail"></p>
        </section>
        <div class="first-start-actions">
          <button class="button button-primary" type="button" data-action="install">Install Merka agent</button>
          <button class="button button-quiet" type="button" data-action="exit">Exit</button>
        </div>
        <p class="install-location">Installed to the standard Merka folder in your user profile.</p>
      </section>
    </main>
  `;

  const version = app.querySelector<HTMLElement>(".release-version strong");
  if (version) version.textContent = release.version;
  const channel = app.querySelector<HTMLElement>(".release-version span");
  if (channel) channel.textContent = release.channel === "prerelease" ? " · prerelease" : " · stable";
}

function formatBytes(bytes: number): string {
  if (bytes < 1024 * 1024) return `${Math.max(1, Math.round(bytes / 1024))} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
}

export async function mountDesktopStartup(app: HTMLDivElement): Promise<void> {
  if (!isTauri()) {
    mountBootstrap(app);
    return;
  }

  renderLoading(app, "Checking this user's Merka service folder.");
  let release: AgentCoreRelease | undefined;

  const checkForRelease = async (): Promise<void> => {
    renderLoading(app, "Checking the latest Merka agent release.");
    try {
      release = await invoke<AgentCoreRelease>("latest_agent_core_release");
      renderInstallPrompt(app, release);
    } catch (error) {
      app.innerHTML = `
        <main class="first-start">
          <section class="first-start-card" role="alertdialog" aria-modal="true" aria-labelledby="first-start-title">
            <p class="eyebrow">FIRST-TIME SETUP</p>
            <h1 id="first-start-title">The Merka agent isn't installed.</h1>
            <p class="lead setup-error"></p>
            <div class="first-start-actions">
              <button class="button button-primary" type="button" data-action="retry">Try again</button>
              <button class="button button-quiet" type="button" data-action="exit">Exit</button>
            </div>
          </section>
        </main>
      `;
      const errorText = app.querySelector<HTMLElement>(".setup-error");
      if (errorText) errorText.textContent = String(error);
    }
  };

  try {
    const installed = await invoke<boolean>("agent_core_is_installed");
    if (installed) {
      mountBootstrap(app);
      return;
    }
  } catch (error) {
    app.innerHTML = `
      <main class="first-start">
        <section class="first-start-card" role="alertdialog" aria-modal="true" aria-labelledby="first-start-title">
          <p class="eyebrow">FIRST-TIME SETUP</p>
          <h1 id="first-start-title">Couldn't check the Merka folder.</h1>
          <p class="lead setup-error"></p>
          <div class="first-start-actions">
            <button class="button button-primary" type="button" data-action="check">Try again</button>
            <button class="button button-quiet" type="button" data-action="exit">Exit</button>
          </div>
        </section>
      </main>
    `;
    const errorText = app.querySelector<HTMLElement>(".setup-error");
    if (errorText) errorText.textContent = String(error);
    const retryStartup = async (event: Event): Promise<void> => {
      if (!(event.target instanceof Element)) return;
      const action = event.target.closest<HTMLButtonElement>("button[data-action]")?.dataset.action;
      if (action === "exit") await invoke("exit_application");
      if (action === "check") {
        app.removeEventListener("click", retryStartup);
        await mountDesktopStartup(app);
      }
    };
    app.addEventListener("click", retryStartup);
    return;
  }

  await checkForRelease();

  app.addEventListener("click", async (event) => {
    if (!(event.target instanceof Element)) return;
    const button = event.target.closest<HTMLButtonElement>("button[data-action]");
    const action = button?.dataset.action;
    if (!action) return;

    if (action === "exit") {
      await invoke("exit_application");
      return;
    }
    if (action === "retry" || action === "check") {
      await checkForRelease();
      return;
    }
    if (action !== "install" || !release) return;

    const actions = app.querySelector<HTMLElement>(".first-start-actions");
    const progressSection = app.querySelector<HTMLElement>(".install-progress");
    const progress = app.querySelector<HTMLProgressElement>("#agent-install-progress");
    const progressLabel = app.querySelector<HTMLLabelElement>(".install-progress label");
    const progressDetail = app.querySelector<HTMLElement>(".progress-detail");
    const error = app.querySelector<HTMLElement>(".setup-error");
    if (!actions || !progressSection || !progress || !progressLabel || !progressDetail) return;

    if (error) error.hidden = true;
    actions.querySelectorAll("button").forEach((actionButton) => {
      actionButton.disabled = true;
    });
    progressSection.hidden = false;
    progressLabel.textContent = "Preparing download…";

    let unlisten: (() => void) | undefined;
    try {
      unlisten = await listen<InstallProgress>("agent-core-install-progress", (message) => {
        const update = message.payload;
        progress.value = update.progress;
        progress.setAttribute("aria-valuenow", String(update.progress));
        progressLabel.textContent =
          update.phase === "downloading"
            ? "Downloading Merka agent…"
            : update.phase === "verifying"
              ? "Verifying release integrity…"
              : update.phase === "installing"
                ? "Installing Merka agent…"
                : "Installation complete";
        progressDetail.textContent =
          update.totalBytes > 0
            ? `${formatBytes(update.downloadedBytes)} of ${formatBytes(update.totalBytes)}`
            : "";
      });
      await invoke("install_agent_core", { expectedVersion: release.version });
      mountBootstrap(app);
    } catch (installError) {
      if (unlisten) unlisten();
      if (error) {
        error.textContent = String(installError);
        error.hidden = false;
      }
      actions.querySelectorAll("button").forEach((actionButton) => {
        actionButton.disabled = false;
      });
      progressSection.hidden = true;
    } finally {
      if (unlisten) unlisten();
    }
  });
}
