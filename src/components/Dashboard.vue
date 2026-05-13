<script setup lang="ts">
import { ref, onMounted, computed } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { useRouter } from "vue-router";
import { useWindowControls } from "@/composables/useWindowControls";
import type { ModelUsage, BalanceResult } from "@/composables/types";

const router = useRouter();
const { closeWindow, minimizeWindow } = useWindowControls();

interface AccountInfo {
  id: string;
  platform: string;
  name: string;
  balance: number | null;
  currency: string;
  lastUpdated: string;
  status: "ok" | "warning" | "error" | "loading";
  errorMsg: string;
}

const accounts = ref<AccountInfo[]>([]);
const refreshing = ref(false);
const modelUsages = ref<ModelUsage[]>([]);

// Add account form
const newName = ref("");
const newApiKey = ref("");
const newBaseUrl = ref("");
const addingAccount = ref(false);
const addSuccess = ref("");
const showAddForm = ref(false);

// 计算总余额
const totalBalance = computed(() => {
  return accounts.value
    .filter(a => a.status === "ok" && a.balance !== null)
    .reduce((sum, a) => sum + (a.balance || 0), 0);
});

// 计算本月消费（从平台 API 同步）
const monthlyCost = ref(0);
const monthlyCostCurrency = ref("CNY"); // 空字符串表示 token 数量
const monthlyCostDetails = ref<{ model: string; cost: number }[]>([]);
const syncError = ref("");

async function syncMonthlyCost() {
  const now = new Date();
  const month = now.getMonth() + 1;
  const year = now.getFullYear();
  try {
    const result = await invoke<{ monthly_cost: number; currency: string; details: any[] }>("sync_platform_usage", { month, year });
    monthlyCost.value = result.monthly_cost;
    monthlyCostCurrency.value = result.currency;
    // 按模型汇总消费
    const modelMap = new Map<string, number>();
    for (const d of result.details) {
      modelMap.set(d.model, (modelMap.get(d.model) || 0) + d.cost);
    }
    monthlyCostDetails.value = Array.from(modelMap.entries())
      .map(([model, cost]) => ({ model, cost }))
      .sort((a, b) => b.cost - a.cost);
    syncError.value = "";
    console.log("[sync] platform usage:", result);
  } catch (e) {
    console.error("[sync] platform usage failed:", e);
    const errStr = String(e);
    // 给出更友好的错误提示
    if (errStr.includes("未配置") || errStr.includes("EMPTY")) {
      syncError.value = "请在设置中配置平台 Token";
    } else if (errStr.includes("40002") || errStr.includes("Missing Token")) {
      syncError.value = "Token 已过期，请重新获取";
    } else if (errStr.includes("40001") || errStr.includes("Unauthorized")) {
      syncError.value = "Token 无效，请重新获取";
    } else if (errStr.includes("Timeout") || errStr.includes("timeout")) {
      syncError.value = "请求超时，请检查网络";
    } else {
      syncError.value = errStr.slice(0, 80);
    }
    monthlyCostDetails.value = [];
    // fallback: 使用本地 model_usage 数据
    const monthStart = new Date(now.getFullYear(), now.getMonth(), 1);
    monthlyCost.value = modelUsages.value
      .filter(u => new Date(u.recorded_at) >= monthStart)
      .reduce((sum, u) => sum + u.cost, 0);
    monthlyCostCurrency.value = "CNY";
  }
}

// 模型配置
const MODEL_CONFIG: Record<string, { name: string; color: string; gradient: string; iconType: "flash" | "pro" }> = {
  "deepseek-v4-flash": { name: "V4 Flash", color: "blue", gradient: "from-blue-500 to-cyan-500", iconType: "flash" },
  "deepseek-v4-pro": { name: "V4 Pro", color: "purple", gradient: "from-purple-500 to-pink-500", iconType: "pro" },
};

// 模型统计
const modelStats = computed(() => {
  const stats = new Map<string, { tokens: number; cost: number; prompt: number; completion: number }>();
  for (const u of modelUsages.value) {
    const existing = stats.get(u.model) || { tokens: 0, cost: 0, prompt: 0, completion: 0 };
    stats.set(u.model, {
      tokens: existing.tokens + u.total_tokens,
      cost: existing.cost + u.cost,
      prompt: existing.prompt + u.prompt_tokens,
      completion: existing.completion + u.completion_tokens,
    });
  }
  const maxTokens = Math.max(...Array.from(stats.values()).map(s => s.tokens), 1);
  return Array.from(stats.entries()).map(([model, data]) => ({
    model,
    config: MODEL_CONFIG[model] || { name: model, color: "blue", gradient: "from-blue-500 to-cyan-500", iconType: "flash" as const },
    tokens: data.tokens,
    cost: data.cost,
    prompt: data.prompt,
    completion: data.completion,
    rate: data.tokens > 0 ? (data.tokens / 1000000 / Math.max(data.cost, 0.001)).toFixed(1) : "0",
    percent: Math.min(100, (data.tokens / maxTokens) * 100),
  }));
});

// 总token数
const totalTokens = computed(() => {
  return modelUsages.value.reduce((sum, u) => sum + u.total_tokens, 0);
});

async function addAccount() {
  if (!newName.value || !newApiKey.value) return;
  addingAccount.value = true;
  try {
    await invoke("add_account", {
      payload: {
        platform: "deepseek",
        name: newName.value,
        api_key: newApiKey.value,
        base_url: newBaseUrl.value || null,
      },
    });
    newName.value = "";
    newApiKey.value = "";
    newBaseUrl.value = "";
    addSuccess.value = "添加成功";
    setTimeout(() => (addSuccess.value = ""), 2000);
    await loadAccounts();
    await refreshAll();
  } catch (e) {
    console.error(e);
  }
  addingAccount.value = false;
}

async function loadAccounts() {
  try {
    const stored = await invoke<{ id: string; platform: string; name: string }[]>("list_accounts");
    accounts.value = stored.map((a) => ({
      id: a.id,
      platform: a.platform,
      name: a.name,
      balance: null,
      currency: "CNY",
      lastUpdated: "--",
      status: "loading" as const,
      errorMsg: "",
    }));
  } catch (e) {
    console.error("load accounts failed:", e);
  }
}

async function loadModelUsage() {
  try {
    const allUsage: ModelUsage[] = [];
    for (const acc of accounts.value) {
      const usage = await invoke<ModelUsage[]>("get_model_usage", { accountId: acc.id });
      allUsage.push(...usage);
    }
    modelUsages.value = allUsage;
  } catch (e) {
    console.error("load model usage failed:", e);
  }
}

async function refreshAll() {
  if (refreshing.value) return;
  refreshing.value = true;
  for (const acc of accounts.value) acc.status = "loading";
  try {
    const results = await invoke<BalanceResult[]>("refresh_all");
    for (const r of results) {
      const acc = accounts.value.find((a) => a.id === r.account_id);
      if (acc) {
        acc.balance = r.balance;
        acc.currency = r.currency;
        acc.lastUpdated = new Date().toLocaleTimeString();
        acc.status = r.error ? "error" : "ok";
        acc.errorMsg = r.error || "";
      }
    }
    // 刷新余额后同步更新 token 用量
    await loadModelUsage();
  } catch (e) {
    console.error("refresh failed:", e);
    for (const acc of accounts.value) {
      if (acc.status === "loading") acc.status = "error";
    }
  }
  refreshing.value = false;
}

onMounted(async () => {
  await loadAccounts();
  await Promise.all([refreshAll(), loadModelUsage(), syncMonthlyCost()]);
});

function formatTokens(n: number): string {
  if (n >= 1000000) return (n / 1000000).toFixed(1) + "M";
  if (n >= 1000) return (n / 1000).toFixed(1) + "K";
  return n.toString();
}

function openDetail(id: string) {
  router.push(`/account/${id}`);
}
</script>

<template>
  <div class="min-h-screen" style="padding: 12px 24px 24px; height: 100vh; overflow-y: auto;">
    <!-- 标题栏 -->
    <div class="flex items-center justify-between px-2" style="margin-bottom: 16px; -webkit-app-region: drag; user-select: none;">
      <div class="flex items-center gap-3" style="user-select: none;">
        <div class="w-8 h-8 rounded-lg bg-gradient-to-br from-blue-500 to-purple-600 flex items-center justify-center">
          <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M12 2L2 7l10 5 10-5-10-5z"/>
            <path d="M2 17l10 5 10-5"/>
            <path d="M2 12l10 5 10-5"/>
          </svg>
        </div>
        <h1 class="text-sm font-bold text-white">DeepSeek Monitor</h1>
      </div>
      <div class="flex items-center gap-2" style="-webkit-app-region: no-drag;">
        <button
          @click="refreshAll"
          :disabled="refreshing"
          class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 disabled:opacity-50 transition-all"
          title="刷新"
        >
          <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" :class="{ 'animate-spin': refreshing }">
            <path d="M21.5 2v6h-6M2.5 22v-6h6M2 11.5a10 10 0 0 1 18.8-4.3M22 12.5a10 10 0 0 1-18.8 4.2"/>
          </svg>
        </button>
        <router-link
          to="/settings"
          class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all"
          title="设置"
        >
          <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 0 1 0 2.83 2 2 0 0 1-2.83 0l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-2 2 2 2 0 0 1-2-2v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 0 1-2.83 0 2 2 0 0 1 0-2.83l.06-.06A1.65 1.65 0 0 0 4.68 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1-2-2 2 2 0 0 1 2-2h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 0 1 0-2.83 2 2 0 0 1 2.83 0l.06.06A1.65 1.65 0 0 0 9 4.68a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 2-2 2 2 0 0 1 2 2v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 0 1 2.83 0 2 2 0 0 1 0 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 2 2 2 2 0 0 1-2 2h-.09a1.65 1.65 0 0 0-1.51 1z"/>
          </svg>
        </router-link>
        <button
          @click="minimizeWindow"
          class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all"
          title="最小化"
        >
          <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <line x1="5" y1="12" x2="19" y2="12"/>
          </svg>
        </button>
        <button
          @click="closeWindow"
          class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-red-400 hover:bg-red-500/10 transition-all"
          title="关闭"
        >
          <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>
          </svg>
        </button>
      </div>
    </div>

    <!-- 添加账户按钮 -->
    <button
      @click="showAddForm = !showAddForm"
      class="w-full px-4 py-3 rounded-xl border border-dashed border-white/20 text-sm text-gray-400 hover:bg-white/5 hover:border-white/30 transition-all flex items-center justify-center gap-2"
      style="margin-bottom: 20px;"
    >
      <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="12" y1="5" x2="12" y2="19"/><line x1="5" y1="12" x2="19" y2="12"/></svg>
      {{ showAddForm ? "收起" : "添加 DeepSeek 账户" }}
    </button>

    <!-- 添加账户表单 -->
    <div v-if="showAddForm" class="card" style="margin-bottom: 20px;">
      <div style="display: flex; flex-direction: column; gap: 16px;">
        <input v-model="newName" placeholder="名称" class="w-full" />
        <input v-model="newApiKey" type="password" placeholder="API Key (sk-...)" class="w-full" />
        <input v-model="newBaseUrl" placeholder="Base URL（可选，默认 https://api.deepseek.com）" class="w-full" />
      </div>
      <div class="flex items-center gap-2 mt-4">
        <button
          @click="addAccount"
          :disabled="addingAccount || !newName || !newApiKey"
          class="btn-primary flex-1"
        >
          {{ addingAccount ? "添加中..." : "确认添加" }}
        </button>
        <button @click="showAddForm = false" class="btn-secondary">取消</button>
        <div v-if="addSuccess" class="text-xs text-green-400 ml-2">{{ addSuccess }}</div>
      </div>
    </div>

    <!-- 空状态 -->
    <div v-if="accounts.length === 0" class="text-center py-16 text-gray-500 text-sm">
      暂无账户，请在上方添加
    </div>

    <!-- 账户列表 -->
    <div v-if="accounts.length > 0" style="margin-bottom: 20px; display: flex; flex-direction: column; gap: 12px;">
      <!-- 总余额概览卡片 -->
      <div class="card">
        <div class="flex items-start justify-between">
          <div>
            <div class="flex items-center gap-2 text-gray-400 text-sm mb-2">
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <rect x="1" y="4" width="22" height="16" rx="2" ry="2"/><line x1="1" y1="10" x2="23" y2="10"/>
              </svg>
              总余额
            </div>
            <div class="text-3xl font-bold text-white">¥{{ totalBalance.toFixed(2) }}</div>
          </div>
          <div class="text-right">
            <div class="flex items-center gap-2 text-gray-400 text-sm mb-2 justify-end">
              <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <rect x="3" y="4" width="18" height="18" rx="2" ry="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/>
              </svg>
              本月消费
            </div>
            <div v-if="monthlyCostCurrency === ''" class="text-3xl font-bold text-orange-400">{{ formatTokens(monthlyCost) }} Tokens</div>
            <div v-else class="text-3xl font-bold text-orange-400">¥{{ monthlyCost.toFixed(2) }}</div>
            <div v-if="syncError" class="text-xs text-red-400 mt-1 max-w-[160px] truncate" :title="syncError">{{ syncError }}</div>
          </div>
        </div>
      </div>
      <!-- 各账户卡片 -->
      <div
        v-for="acc in accounts"
        :key="acc.id"
        class="card cursor-pointer"
        @click="openDetail(acc.id)"
      >
        <div class="flex items-center justify-between">
          <div class="flex items-center gap-3">
            <div class="w-10 h-10 rounded-xl bg-gradient-to-br from-blue-500 to-purple-600 flex items-center justify-center">
              <svg xmlns="http://www.w3.org/2000/svg" width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M12 2L2 7l10 5 10-5-10-5z"/>
                <path d="M2 17l10 5 10-5"/>
                <path d="M2 12l10 5 10-5"/>
              </svg>
            </div>
            <div>
              <div class="text-white font-medium">{{ acc.name }}</div>
              <div class="text-gray-400 text-sm">{{ acc.platform }}</div>
            </div>
          </div>
          <div class="text-right">
            <div class="text-white font-medium">
              <template v-if="acc.status === 'ok' && acc.balance !== null">
                ¥{{ acc.balance!.toFixed(2) }}
              </template>
              <template v-else-if="acc.status === 'loading'">
                <span class="text-gray-500">加载中...</span>
              </template>
              <template v-else-if="acc.status === 'error'">
                <span class="text-red-400" :title="acc.errorMsg">错误</span>
              </template>
              <template v-else>
                <span class="text-gray-500">--</span>
              </template>
            </div>
            <div class="flex items-center gap-1 text-xs">
              <span :class="acc.status === 'ok' ? 'text-green-400' : acc.status === 'error' ? 'text-red-400' : 'text-gray-500'">
                {{ acc.status === 'ok' ? '可用' : acc.status === 'loading' ? '刷新中' : acc.status === 'error' ? '异常' : '未知' }}
              </span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <!-- 模型使用卡片 -->
    <div v-if="modelStats.length > 0" style="margin-bottom: 20px; display: flex; flex-direction: column; gap: 12px;">
      <div
        v-for="stat in modelStats"
        :key="stat.model"
        class="card cursor-pointer"
        @click="openDetail(accounts[0]?.id)"
      >
        <div class="flex items-center justify-between mb-3">
          <div class="flex items-center gap-3">
            <!-- V4 Flash: 闪电图标 / V4 Pro: 大脑图标 -->
            <div :class="'w-10 h-10 rounded-xl bg-gradient-to-br ' + stat.config.gradient + ' flex items-center justify-center'">
              <!-- Flash 闪电 -->
              <svg v-if="stat.config.iconType === 'flash'" xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/>
              </svg>
              <!-- Pro 大脑 -->
              <svg v-else xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M12 2a4 4 0 0 0-4 4c0 .73.2 1.41.54 2A3.5 3.5 0 0 0 5 11.5C5 14 7 16 9 16h1v4h4v-4h1c2 0 4-2 4-4.5a3.5 3.5 0 0 0-3.54-3.5c.34-.59.54-1.27.54-2a4 4 0 0 0-4-4z"/>
              </svg>
            </div>
            <div>
              <div class="text-white font-medium">{{ stat.config.name }}</div>
              <div class="text-gray-400 text-sm">{{ formatTokens(stat.tokens) }} Tokens</div>
            </div>
          </div>
          <div class="text-right">
            <div class="text-white font-medium">¥{{ stat.cost.toFixed(2) }}</div>
            <div class="text-gray-400 text-sm">{{ stat.rate }}M T/¥</div>
          </div>
        </div>
        <div class="progress-bar">
          <div class="progress-bar-fill" :style="{ width: stat.percent + '%' }"></div>
        </div>
      </div>
    </div>

  </div>
</template>