import { getCurrentWindow } from "@tauri-apps/api/window";

export function useWindowControls() {
  async function closeWindow() {
    await getCurrentWindow().close();
  }

  async function minimizeWindow() {
    await getCurrentWindow().minimize();
  }

  return {
    closeWindow,
    minimizeWindow,
  };
}