import { ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import type { PlatformDetail, PlatformUsage } from "./types";

export function usePlatformSync() {
  const platformCost = ref(0);
  const platformDetails = ref<PlatformDetail[]>([]);
  const platformSyncError = ref("");
  const loading = ref(true);

  async function syncPlatformData() {
    const now = new Date();
    const month = now.getMonth() + 1;
    const year = now.getFullYear();
    try {
      const result = await invoke<PlatformUsage>("sync_platform_usage", { month, year });
      platformCost.value = result.monthly_cost;
      platformDetails.value = result.details;
      platformSyncError.value = "";
    } catch (e) {
      console.error("[platform-sync] sync failed:", e);
      platformSyncError.value = String(e).slice(0, 60);
    }
    loading.value = false;
  }

  function aggregateByDay(days: number) {
    const now = new Date();
    const result: { date: string; label: string; tokens: number; cost: number }[] = [];
    for (let i = days - 1; i >= 0; i--) {
      const d = new Date(now);
      d.setDate(d.getDate() - i);
      const key = d.toISOString().slice(0, 10);
      const label = `${d.getMonth() + 1}/${d.getDate()}`;
      const dayDetails = platformDetails.value.filter(p => p.date && p.date.startsWith(key));
      const tokens = dayDetails.reduce((sum, p) => sum + p.total_tokens, 0);
      const cost = dayDetails.reduce((sum, p) => sum + p.cost, 0);
      result.push({ date: key, label, tokens, cost });
    }
    return result;
  }

  return {
    platformCost,
    platformDetails,
    platformSyncError,
    loading,
    syncPlatformData,
    aggregateByDay,
  };
}