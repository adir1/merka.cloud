import "./style.css";
import { mountDesktopStartup } from "./startup";

const app = document.querySelector<HTMLDivElement>("#app");

if (!app) {
  throw new Error("Could not find the app mount point");
}

// Workspace mode requires verified service state, compatibility, and a secure session.
void mountDesktopStartup(app);
