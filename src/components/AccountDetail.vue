<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRoute, useRouter } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { useWindowControls } from "@/composables/useWindowControls";
import { usePlatformSync } from "@/composables/usePlatformSync";
import type { Snapshot, AccountInfo, ModelUsage, PlatformDetail } from "@/composables/types";

const route = useRoute();
const router = useRouter();
const accountId = route.params.id as string;
const { closeWindow, minimizeWindow } = useWindowControls();
const { platformCost, platformDetails, platformSyncError, loading: platformLoading, syncPlatformData, aggregateByDay } = usePlatformSync();

const account = ref<AccountInfo | null>(null);
const snapshots = ref<Snapshot[]>([]);
const loading = ref(true);
const refreshing = ref(false);
const errorMsg = ref("");

const modelUsages = ref<ModelUsage[]>([]);
const currentBalance = ref(0); // 实时余额（从API获取）

const MODELS = [
  { id: "deepseek-v4-pro", name: "V4 Pro", price: 2, icon: "purple", color: "from-purple-500 to-pink-500" },
  { id: "deepseek-v4-flash", name: "V4 Flash", price: 0.5, icon: "blue", color: "from-blue-500 to-cyan-500" },
];

// ---- 设置模态框 ----
const showSettings = ref(false);
const editName = ref("");
const editApiKey = ref("");
const editBaseUrl = ref("");
const saving = ref(false);
const saveError = ref("");

// ---- Token 消耗柱状图 ----
const dailyTokenStats5Days = computed(() => aggregateByDay(5));

function openSettings() {
  if (!account.value) return;
  editName.value = account.value.name;
  editApiKey.value = account.value.api_key;
  editBaseUrl.value = account.value.base_url || "";
  saveError.value = "";
  showSettings.value = true;
}

function closeSettings() {
  showSettings.value = false;
  saveError.value = "";
}

async function saveAccount() {
  if (!account.value) return;
  if (!editName.value.trim()) {
    saveError.value = "名称不能为空";
    return;
  }
  if (!editApiKey.value.trim()) {
    saveError.value = "API Key 不能为空";
    return;
  }
  saving.value = true;
  saveError.value = "";
  try {
    const updated = await invoke<AccountInfo>("update_account", {
      payload: {
        id: account.value.id,
        name: editName.value.trim(),
        api_key: editApiKey.value.trim(),
        base_url: editBaseUrl.value.trim() || null,
      },
    });
    account.value = updated;
    showSettings.value = false;
  } catch (e) {
    saveError.value = String(e).slice(0, 80);
  } finally {
    saving.value = false;
  }
}

// 从平台 API 同步消费数据 + 实时余额
async function syncPlatformDataWithBalance() {
  await syncPlatformData();
  try {
    const balanceResult = await invoke<{ balance: number | null; currency: string; error: string | null }>("refresh_balance", { accountId });
    if (balanceResult.balance !== null) {
      currentBalance.value = balanceResult.balance;
    }
    // 同步后刷新快照列表
    await loadSnapshots();
  } catch (e) {
    console.error("[detail] balance refresh failed:", e);
    // fallback 到本地数据
    platformCost.value = modelUsages.value.reduce((s, u) => s + u.cost, 0);
    platformDetails.value = modelUsages.value.map(u => ({
      date: u.recorded_at,
      model: u.model,
      prompt_tokens: u.prompt_tokens,
      completion_tokens: u.completion_tokens,
      total_tokens: u.total_tokens,
      cost: u.cost,
    }));
  }
}

// 每个模型的 token 用量（基于平台消费数据 + 实时余额）
const modelTokenUsage = computed(() => {
  return MODELS.map(m => {
    const modelCost = platformDetails.value.filter(d => d.model === m.id).reduce((sum, d) => sum + d.cost, 0);
    const promptTokens = platformDetails.value.filter(d => d.model === m.id).reduce((sum, d) => sum + d.prompt_tokens, 0);
    const completionTokens = platformDetails.value.filter(d => d.model === m.id).reduce((sum, d) => sum + d.completion_tokens, 0);
    const totalTokens = promptTokens + completionTokens;
    // token = 消耗金额 / 单价(每百万token) * 1000000
    const tokensUsed = totalTokens > 0 ? totalTokens : Math.round(modelCost / m.price * 1000000);
    // 可用总量 = (已消耗金额 + 剩余余额) / 单价 * 1000000
    const availableCost = modelCost + currentBalance.value;
    const tokensTotal = availableCost > 0
      ? Math.round(availableCost / m.price * 1000000)
      : Math.round(modelCost / m.price * 1000000); // 余额也为 0 时，总量 = 已消耗
    const percent = tokensTotal > 0 ? (tokensUsed / tokensTotal) * 100 : 0;
    return {
      id: m.id,
      name: m.name,
      icon: m.icon,
      color: m.color,
      price: m.price,
      cost: modelCost,
      tokensUsed,
      tokensTotal,
      percent: Math.min(100, percent),
    };
  });
});

// 总消费金额
const totalCost = computed(() => {
  return platformDetails.value.reduce((sum, d) => sum + d.cost, 0);
});

async function loadAccount() {
  try {
    const accounts = await invoke<AccountInfo[]>("list_accounts");
    account.value = accounts.find(a => a.id === accountId) || null;
  } catch (e) {
    console.error(e);
  }
}

async function loadSnapshots() {
  try {
    const all = await invoke<Snapshot[]>("get_snapshots", { accountId });
    snapshots.value = all.slice(-30);
  } catch (e) {
    console.error(e);
  }
  loading.value = false;
}

async function refreshBalance() {
  refreshing.value = true;
  errorMsg.value = "";
  try {
    const result = await invoke<{ balance: number | null; currency: string; error: string | null }>("refresh_balance", { accountId });
    if (result.error) {
      errorMsg.value = result.error;
    }
    if (result.balance !== null) {
      currentBalance.value = result.balance;
    }
    await loadSnapshots();
  } catch (e) {
    errorMsg.value = String(e);
  }
  refreshing.value = false;
}

async function loadModelUsage() {
  try {
    const all = await invoke<ModelUsage[]>("get_model_usage", { accountId });
    modelUsages.value = all.slice(-20);
  } catch (e) { console.error(e); }
}

function formatDate(iso: string): string {
  try {
    const d = new Date(iso);
    return d.toLocaleString("zh-CN", { month: "2-digit", day: "2-digit", hour: "2-digit", minute: "2-digit" });
  } catch { return iso; }
}

onMounted(async () => {
  await loadAccount();
  await loadSnapshots();
  await loadModelUsage();
  await syncPlatformDataWithBalance();
});
</script>

<template>
  <div class="min-h-screen" style="padding: 12px 24px 24px; height: 100vh; overflow-y: auto;">
    <!-- ========== 设置全屏 ========== -->
    <template v-if="showSettings">
      <div class="flex items-center justify-between px-2" style="margin-bottom: 16px; -webkit-app-region: drag; user-select: none;">
        <div class="flex items-center gap-3" style="user-select: none;">
          <button @click="closeSettings" class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all" style="-webkit-app-region: no-drag;">
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/>
            </svg>
          </button>
          <h1 class="text-lg font-bold text-white">账户设置</h1>
        </div>
        <div class="flex items-center gap-2" style="-webkit-app-region: no-drag;">
          <button @click="minimizeWindow" class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all" title="最小化">
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <line x1="5" y1="12" x2="19" y2="12"/>
            </svg>
          </button>
          <button @click="closeWindow" class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-red-400 hover:bg-red-500/10 transition-all" title="关闭">
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>
            </svg>
          </button>
        </div>
      </div>

      <!-- 错误提示 -->
      <div v-if="saveError" class="card border-red-500/30 bg-red-500/10" style="margin-bottom: 16px;">
        <div class="text-sm text-red-400">{{ saveError }}</div>
      </div>

      <!-- 平台信息 -->
      <h2 class="text-sm font-medium text-gray-400 px-2" style="margin-bottom: 10px;">平台信息</h2>
      <div style="margin-bottom: 24px; display: flex; flex-direction: column; gap: 12px;">
        <div class="card">
          <label class="block text-sm font-medium text-gray-300 mb-2">平台</label>
          <input
            type="text"
            :value="account?.platform"
            disabled
            class="w-full"
          />
        </div>
        <div class="card">
          <label class="block text-sm font-medium text-gray-300 mb-2">账户名称</label>
          <input
            v-model="editName"
            type="text"
            placeholder="账户名称"
            class="w-full"
          />
        </div>
      </div>

      <!-- API 配置 -->
      <h2 class="text-sm font-medium text-gray-400 px-2" style="margin-bottom: 10px;">API 配置</h2>
      <div style="margin-bottom: 24px; display: flex; flex-direction: column; gap: 12px;">
        <div class="card">
          <label class="block text-sm font-medium text-gray-300 mb-2">API Key</label>
          <input
            v-model="editApiKey"
            type="password"
            placeholder="sk-..."
            class="w-full font-mono"
          />
        </div>
        <div class="card">
          <label class="block text-sm font-medium text-gray-300 mb-2">Base URL <span class="text-gray-500 font-normal">(可选)</span></label>
          <input
            v-model="editBaseUrl"
            type="text"
            placeholder="https://api.deepseek.com"
            class="w-full"
          />
        </div>
      </div>

      <!-- 操作按钮 -->
      <div class="flex gap-3 px-2 mt-2">
        <button @click="closeSettings" class="btn-secondary flex-1">
          取消
        </button>
        <button
          @click="saveAccount"
          :disabled="saving"
          class="btn-primary flex-1"
        >
          {{ saving ? "保存中..." : "保存" }}
        </button>
      </div>
    </template>

    <!-- ========== 主内容 ========== -->
    <template v-else>
      <!-- 标题栏 -->
      <div class="flex items-center justify-between px-2" style="margin-bottom: 16px; -webkit-app-region: drag; user-select: none;">
        <div class="flex items-center gap-3" style="user-select: none;">
          <button @click="router.push('/')" class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all" style="-webkit-app-region: no-drag;">
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/>
            </svg>
          </button>
          <h1 class="text-lg font-bold text-white">{{ account?.name || "账户详情" }}</h1>
        </div>
        <div class="flex items-center gap-2" style="-webkit-app-region: no-drag;">
          <button
            @click="refreshBalance"
            :disabled="refreshing"
            class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 disabled:opacity-50 transition-all"
            title="刷新余额"
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" :class="{ 'animate-spin': refreshing }">
              <path d="M21.5 2v6h-6M2.5 22v-6h6M2 11.5a10 10 0 0 1 18.8-4.3M22 12.5a10 10 0 0 1-18.8 4.2"/>
            </svg>
          </button>
          <button
            @click="openSettings"
            class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all"
            title="账户设置"
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>
            </svg>
          </button>
          <button
            @click="minimizeWindow"
            class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all"
            title="最小化"
          >
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <line x1="5" y1="12" x2="19" y2="12"/>
            </svg>
          </button>
          <button @click="closeWindow" class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-red-400 hover:bg-red-500/10 transition-all" title="关闭">
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>
            </svg>
          </button>
        </div>
      </div>

      <!-- 余额和消费概览 -->
      <div v-if="account" class="grid grid-cols-3" style="gap: 12px; margin-bottom: 12px;">
        <div class="card" style="display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center;">
          <div class="text-xs text-gray-500 mb-1">当前余额</div>
          <div class="text-xl font-bold text-white">
            <template v-if="currentBalance > 0">
              ¥{{ currentBalance.toFixed(2) }}
            </template>
            <template v-else-if="snapshots.length > 0 && snapshots[snapshots.length - 1].balance !== null">
              {{ snapshots[snapshots.length - 1].currency === "USD" ? "$" : "¥" }}{{ snapshots[snapshots.length - 1].balance!.toFixed(2) }}
            </template>
            <template v-else>
              <span class="text-gray-500 text-base">--</span>
            </template>
          </div>
        </div>
        <div class="card" style="display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center;">
          <div class="text-xs text-gray-500 mb-1">本月消费</div>
          <div class="text-xl font-bold text-white">¥{{ totalCost.toFixed(2) }}</div>
        </div>
        <div class="card" style="display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center;">
          <div class="text-xs text-gray-500 mb-1">平台</div>
          <div class="text-xl font-bold text-white capitalize">{{ account.platform }}</div>
        </div>
      </div>

      <!-- 错误提示 -->
      <div v-if="errorMsg" class="card border-red-500/30 bg-red-500/10" style="margin-bottom: 16px;">
        <div class="text-sm text-red-400">{{ errorMsg }}</div>
      </div>

      <!-- 当前套餐用量 -->
      <div v-if="modelTokenUsage.length > 0" style="margin-bottom: 20px; display: flex; flex-direction: column; gap: 12px;">
        <div v-for="m in modelTokenUsage" :key="m.id" class="card">
          <div class="flex items-center justify-between mb-3">
            <div class="flex items-center gap-3">
              <div :class="'w-8 h-8 rounded-lg bg-gradient-to-br ' + m.color + ' flex items-center justify-center'">
                <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                  <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/>
                </svg>
              </div>
              <div>
                <div class="text-white font-medium text-sm">{{ m.name }}</div>
                <div class="text-gray-500 text-xs">¥{{ m.price }}/百万 tokens</div>
              </div>
            </div>
            <div class="text-right">
              <div class="text-white font-medium text-sm">¥{{ m.cost.toFixed(2) }}</div>
            </div>
          </div>
          <!-- 进度条 -->
          <div class="flex items-center justify-between text-xs text-gray-500 mb-2">
            <span>已使用</span>
          </div>
          <div class="w-full bg-white/10 rounded-full h-2.5 overflow-hidden">
            <div class="h-full rounded-full transition-all duration-500"
                 :class="m.icon === 'purple' ? 'bg-gradient-to-r from-purple-500 to-pink-500' : 'bg-gradient-to-r from-blue-500 to-cyan-500'"
                 :style="{ width: m.percent + '%' }"></div>
          </div>
          <div class="flex items-center justify-between text-xs text-gray-500 mt-2">
            <span title="Token 用量为根据消费金额计算的估算值，并非平台真实数据">{{ m.tokensUsed.toLocaleString() }} / {{ m.tokensTotal.toLocaleString() }}</span>
            <span class="font-medium" :class="m.icon === 'purple' ? 'text-purple-400' : 'text-blue-400'">已使用 {{ m.percent.toFixed(1) }}%</span>
          </div>
        </div>
      </div>

      <!-- 五天金额消耗柱状图 -->
      <div class="card" style="margin-bottom: 20px;">
        <div class="flex items-center justify-between mb-3">
          <div class="text-sm font-medium text-gray-300">近 5 天金额消耗</div>
          <button
            @click="router.push(`/account/${accountId}/cost-detail`)"
            class="text-xs text-blue-400 hover:text-blue-300 transition-all"
          >
            查看详情 →
          </button>
        </div>
        <div v-if="dailyTokenStats5Days.some(d => d.cost > 0)" class="flex items-end justify-between" style="height: 100px; gap: 8px;">
          <div
            v-for="day in dailyTokenStats5Days"
            :key="day.date"
            class="flex-1 flex flex-col items-center justify-end"
            style="height: 100%;"
          >
            <div
              class="w-full rounded-t transition-all duration-500"
              :class="day.cost > 0 ? 'bg-gradient-to-t from-orange-600 to-yellow-400' : 'bg-white/10'"
              :style="{ height: day.cost > 0 ? Math.max(4, (day.cost / Math.max(...dailyTokenStats5Days.map(d => d.cost), 0.01)) * 80) + 'px' : '4px' }"
              :title="'¥' + day.cost.toFixed(2)"
            ></div>
            <div class="text-xs text-gray-500 mt-1">{{ day.label }}</div>
            <div class="text-xs text-gray-400" style="font-size: 10px;">{{ day.cost > 0 ? '¥' + (day.cost >= 1 ? day.cost.toFixed(2) : day.cost.toFixed(2)) : '--' }}</div>
          </div>
        </div>
        <div v-else class="text-center py-6 text-gray-500 text-sm">暂无数据</div>
      </div>

      <!-- 历史记录 -->
      <div v-if="snapshots.length > 0" style="display: flex; flex-direction: column; gap: 10px;">
        <div
          v-for="(snap, i) in snapshots.slice().reverse()"
          :key="i"
          class="card px-4 py-3 flex items-center justify-between"
        >
          <div class="text-xs text-gray-500">{{ formatDate(snap.queried_at) }}</div>
          <div class="text-sm font-medium text-white">
            <template v-if="snap.balance !== null">
              {{ snap.currency === "USD" ? "$" : "¥" }}{{ snap.balance.toFixed(2) }}
            </template>
            <template v-else>
              <span class="text-gray-500">--</span>
            </template>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
