<script setup lang="ts">
import { ref, onMounted } from "vue";
import { useRouter } from "vue-router";
import { invoke } from "@tauri-apps/api/core";
import { useWindowControls } from "@/composables/useWindowControls";
import type { AppConfig, AccountInfo } from "@/composables/types";

const router = useRouter();
const { closeWindow, minimizeWindow } = useWindowControls();

const config = ref<AppConfig>({ poll_interval_secs: 60, alert_threshold: 10, minimize_to_tray: true, platform_token: "" });
const accounts = ref<AccountInfo[]>([]);
const deleting = ref<string | null>(null);
const showTokenHelp = ref(false);
const tokenSaved = ref(false);
const tokenCleared = ref(false);

async function loadConfig() {
  try {
    const loaded = await invoke<AppConfig>("get_config");
    config.value = loaded;
  } catch (e) { console.error(e); }
}

async function loadAccounts() {
  try { accounts.value = await invoke("list_accounts"); } catch (e) { console.error(e); }
}

async function saveConfig() {
  try {
    config.value = await invoke("set_config", {
      payload: {
        poll_interval_secs: config.value.poll_interval_secs,
        alert_threshold: config.value.alert_threshold,
        minimize_to_tray: config.value.minimize_to_tray,
        platform_token: config.value.platform_token,
      },
    });
    tokenSaved.value = true;
    setTimeout(() => (tokenSaved.value = false), 2000);
  } catch (e) { console.error(e); }
}

async function clearToken() {
  try {
    config.value.platform_token = "";
    await saveConfig();
    tokenCleared.value = true;
    setTimeout(() => (tokenCleared.value = false), 2000);
  } catch (e) { console.error(e); }
}

async function removeAccount(id: string) {
  deleting.value = id;
  try {
    await invoke("remove_account", { id });
    await loadAccounts();
  } catch (e) { console.error(e); }
  deleting.value = null;
}

onMounted(() => { loadConfig(); loadAccounts(); });
</script>

<template>
  <div class="min-h-screen" style="padding: 12px 24px 24px; height: 100vh; overflow-y: auto;">
    <!-- 标题栏 -->
    <div class="flex items-center justify-between px-2" style="margin-bottom: 16px; -webkit-app-region: drag; user-select: none;">
      <div class="flex items-center gap-3" style="user-select: none;">
        <button @click="router.push('/')" class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all" style="-webkit-app-region: no-drag;">
          <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/>
          </svg>
        </button>
        <h1 class="text-lg font-bold text-white">设置</h1>
      </div>
      <div class="flex items-center gap-2" style="-webkit-app-region: no-drag;">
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

    <!-- DeepSeek 平台 Token -->
    <h2 class="text-sm font-medium text-gray-400 px-2" style="margin-bottom: 10px;">DeepSeek 平台同步</h2>
    <div style="margin-bottom: 24px; display: flex; flex-direction: column; gap: 12px;">
      <div class="card">
        <label class="block text-sm font-medium text-gray-300 mb-2">平台 Token</label>
        <input
          v-model="config.platform_token"
          type="password"
          placeholder="粘贴从浏览器抓取的 Bearer Token"
          class="w-full"
        />
        <div class="flex items-center gap-2 mt-3">
          <button @click="saveConfig" class="btn-primary text-sm">
            {{ tokenSaved ? "已保存" : "保存 Token" }}
          </button>
          <button @click="clearToken" class="text-sm text-red-400 hover:text-red-300 px-3 py-1.5 rounded-lg hover:bg-red-500/10 transition-all">
            {{ tokenCleared ? "已清除" : "清除 Token" }}
          </button>
          <button @click="showTokenHelp = !showTokenHelp" class="text-xs text-gray-500 hover:text-gray-300 transition-all">
            {{ showTokenHelp ? "收起说明" : "如何获取？" }}
          </button>
        </div>
        <div v-if="showTokenHelp" class="mt-3 p-3 rounded-lg bg-black/30 text-xs text-gray-400 space-y-1.5">
          <p>1. 浏览器打开 <a href="https://platform.deepseek.com/usage" target="_blank" class="text-blue-400 hover:underline">platform.deepseek.com/usage</a></p>
          <p>2. 登录后按 F12 打开开发者工具</p>
          <p>3. 切换到「网络」(Network) 标签，点击 <code class="text-blue-300">Fetch/XHR</code> 筛选</p>
          <p>4. 刷新页面，点击名称为 <code class="text-blue-300">current</code> 的请求</p>
          <p>5. 在右侧「请求标头」中找到 <code class="text-blue-300">Authorization</code> 字段</p>
          <p>6. 复制其完整值（<code class="text-blue-300">Bearer</code> 开头）粘贴到上方</p>
        </div>
      </div>
    </div>

    <!-- 轮询配置 -->
    <h2 class="text-sm font-medium text-gray-400 px-2" style="margin-bottom: 10px;">轮询配置</h2>
    <div style="margin-bottom: 24px; display: flex; flex-direction: column; gap: 12px;">
      <div class="card">
        <label class="block text-sm font-medium text-gray-300 mb-2">轮询间隔（秒）</label>
        <input v-model.number="config.poll_interval_secs" @change="saveConfig" type="number" min="10" class="w-full" />
      </div>
      <div class="card">
        <label class="block text-sm font-medium text-gray-300 mb-2">余额预警阈值</label>
        <input v-model.number="config.alert_threshold" @change="saveConfig" type="number" min="0" class="w-full" />
      </div>
    </div>

    <!-- 账户管理 -->
    <h2 class="text-sm font-medium text-gray-400 px-2" style="margin-bottom: 10px;">账户管理</h2>
    <div style="display: flex; flex-direction: column; gap: 12px;">
      <div v-for="acc in accounts" :key="acc.id" class="card flex items-center justify-between">
        <div>
          <div class="text-sm font-medium text-white">{{ acc.name }}</div>
          <div class="text-xs text-gray-500">DeepSeek · sk-***{{ acc.api_key.slice(-4) }}</div>
        </div>
        <button
          @click="removeAccount(acc.id)"
          :disabled="deleting === acc.id"
          class="text-xs text-red-400 hover:text-red-300 px-3 py-1.5 rounded-lg hover:bg-red-500/10 disabled:opacity-50 transition-all"
        >
          {{ deleting === acc.id ? "删除中..." : "删除" }}
        </button>
      </div>
      <div v-if="accounts.length === 0" class="text-center py-8 text-gray-500 text-sm">
        暂无已绑定的账户
      </div>
    </div>
  </div>
</template>
