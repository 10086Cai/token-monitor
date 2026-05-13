<script setup lang="ts">
import { ref, computed, onMounted } from "vue";
import { useRoute, useRouter } from "vue-router";
import { useWindowControls } from "@/composables/useWindowControls";
import { usePlatformSync } from "@/composables/usePlatformSync";

const route = useRoute();
const router = useRouter();
const accountId = route.params.id as string;
const { closeWindow, minimizeWindow } = useWindowControls();
const { platformCost, platformDetails, platformSyncError, loading, syncPlatformData, aggregateByDay } = usePlatformSync();

const dailyTokenStats10Days = computed(() => aggregateByDay(10));

const totalCost = computed(() => {
  return platformDetails.value.reduce((sum, d) => sum + d.cost, 0);
});

// 按模型汇总（排除 deepseek-chat 和 deepseek-reasoner）
function isExcludedModel(model: string): boolean {
  const m = model.toLowerCase();
  return m.includes("deepseek-chat") || m.includes("deepseek-reasoner");
}
const modelSummary = computed(() => {
  const map = new Map<string, { cost: number; tokens: number }>();
  for (const d of platformDetails.value) {
    if (isExcludedModel(d.model)) continue;
    const existing = map.get(d.model) || { cost: 0, tokens: 0 };
    map.set(d.model, {
      cost: existing.cost + d.cost,
      tokens: existing.tokens + d.total_tokens,
    });
  }
  return Array.from(map.entries())
    .map(([model, data]) => ({ model, ...data }))
    .filter(m => m.tokens > 0 || m.cost > 0)
    .sort((a, b) => b.cost - a.cost);
});

onMounted(async () => {
  await syncPlatformData();
});
</script>

<template>
  <div class="min-h-screen" style="padding: 12px 24px 24px; height: 100vh; overflow-y: auto;">
    <!-- 标题栏 -->
    <div class="flex items-center justify-between px-2" style="margin-bottom: 16px; -webkit-app-region: drag; user-select: none;">
      <div class="flex items-center gap-3" style="user-select: none;">
        <button @click="router.back()" class="w-9 h-9 rounded-lg bg-white/5 border border-white/10 flex items-center justify-center text-gray-400 hover:text-white hover:bg-white/10 transition-all" style="-webkit-app-region: no-drag;">
          <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <line x1="19" y1="12" x2="5" y2="12"/><polyline points="12 19 5 12 12 5"/>
          </svg>
        </button>
        <h1 class="text-lg font-bold text-white">近 10 天金额消耗详情</h1>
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

    <!-- 加载中 -->
    <div v-if="loading" class="text-center py-16 text-gray-500 text-sm">加载中...</div>

    <template v-else>
      <!-- 错误提示 -->
      <div v-if="platformSyncError" class="card border-red-500/30 bg-red-500/10" style="margin-bottom: 16px;">
        <div class="text-sm text-red-400">{{ platformSyncError }}</div>
      </div>

      <!-- 总消费概览 -->
      <div class="grid grid-cols-2" style="gap: 12px; margin-bottom: 20px;">
        <div class="card" style="display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center;">
          <div class="text-xs text-gray-500 mb-1">10 天总消费</div>
          <div class="text-2xl font-bold text-orange-400">¥{{ totalCost.toFixed(2) }}</div>
        </div>
        <div class="card" style="display: flex; flex-direction: column; justify-content: center; align-items: center; text-align: center;">
          <div class="text-xs text-gray-500 mb-1">日均消费</div>
          <div class="text-2xl font-bold text-white">¥{{ (totalCost / 10).toFixed(2) }}</div>
        </div>
      </div>

      <!-- 10 天柱状图 -->
      <div class="card" style="margin-bottom: 20px;">
        <div class="text-sm font-medium text-gray-300 mb-3">消费趋势</div>
        <div v-if="dailyTokenStats10Days.some(d => d.cost > 0)" class="flex items-end justify-between" style="height: 160px; gap: 6px;">
          <div
            v-for="day in dailyTokenStats10Days"
            :key="day.date"
            class="flex-1 flex flex-col items-center justify-end"
            style="height: 100%;"
          >
            <div class="text-xs text-orange-400 mb-1" style="font-size: 10px;">{{ day.cost > 0 ? '¥' + day.cost.toFixed(2) : '' }}</div>
            <div
              class="w-full rounded-t transition-all duration-500"
              :class="day.cost > 0 ? 'bg-gradient-to-t from-orange-600 to-yellow-400' : 'bg-white/10'"
              :style="{ height: day.cost > 0 ? Math.max(4, (day.cost / Math.max(...dailyTokenStats10Days.map(d => d.cost), 0.01)) * 130) + 'px' : '4px' }"
              :title="'¥' + day.cost.toFixed(2)"
            ></div>
            <div class="text-xs text-gray-500 mt-2">{{ day.label }}</div>
          </div>
        </div>
        <div v-else class="text-center py-10 text-gray-500 text-sm">暂无数据</div>
      </div>

      <!-- 模型消费汇总 -->
      <div v-if="modelSummary.length > 0" style="margin-bottom: 20px;">
        <div class="text-sm font-medium text-gray-300 px-2" style="margin-bottom: 10px;">模型消费汇总</div>
        <div style="display: flex; flex-direction: column; gap: 8px;">
          <div
            v-for="m in modelSummary"
            :key="m.model"
            class="card flex items-center justify-between px-4 py-3"
          >
            <div class="flex items-center gap-3">
              <div class="w-8 h-8 rounded-lg bg-purple-500/20 flex items-center justify-center">
                <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="text-purple-400">
                  <polygon points="13 2 3 14 12 14 11 22 21 10 12 10 13 2"/>
                </svg>
              </div>
              <div>
                <div class="text-sm text-white">{{ m.model }}</div>
                <div class="text-xs text-gray-500">{{ m.tokens.toLocaleString() }} tokens</div>
              </div>
            </div>
            <div class="text-sm font-medium text-orange-400">¥{{ m.cost.toFixed(2) }}</div>
          </div>
        </div>
      </div>

      <!-- 每日明细 -->
      <div style="margin-bottom: 20px;">
        <div class="text-sm font-medium text-gray-300 px-2" style="margin-bottom: 10px;">每日明细</div>
        <div style="display: flex; flex-direction: column; gap: 8px;">
          <div
            v-for="day in dailyTokenStats10Days.slice().reverse()"
            :key="'detail-' + day.date"
            class="card flex items-center justify-between px-4 py-3"
          >
            <div class="flex items-center gap-3">
              <div class="w-8 h-8 rounded-lg bg-orange-500/20 flex items-center justify-center">
                <svg xmlns="http://www.w3.org/2000/svg" width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" class="text-orange-400">
                  <rect x="3" y="4" width="18" height="18" rx="2" ry="2"/><line x1="16" y1="2" x2="16" y2="6"/><line x1="8" y1="2" x2="8" y2="6"/><line x1="3" y1="10" x2="21" y2="10"/>
                </svg>
              </div>
              <div class="text-sm text-white">{{ day.date }}</div>
            </div>
            <div class="text-sm font-medium" :class="day.cost > 0 ? 'text-orange-400' : 'text-gray-500'">
              {{ day.cost > 0 ? '¥' + day.cost.toFixed(2) : '--' }}
            </div>
          </div>
        </div>
      </div>
    </template>
  </div>
</template>
