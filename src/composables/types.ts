// 共享类型定义

export interface PlatformDetail {
  date: string;
  model: string;
  prompt_tokens: number;
  completion_tokens: number;
  total_tokens: number;
  cost: number;
}

export interface ModelUsage {
  account_id: string;
  model: string;
  prompt_tokens: number;
  completion_tokens: number;
  total_tokens: number;
  cost: number;
  recorded_at: string;
}

export interface Snapshot {
  account_id: string;
  balance: number | null;
  currency: string;
  queried_at: string;
}

export interface AccountInfo {
  id: string;
  platform: string;
  name: string;
  api_key: string;
  base_url: string | null;
}

export interface AppConfig {
  poll_interval_secs: number;
  alert_threshold: number;
  minimize_to_tray: boolean;
  platform_token?: string;
}

export interface BalanceResult {
  account_id: string;
  platform: string;
  balance: number | null;
  currency: string;
  error: string | null;
}

export interface PlatformUsage {
  monthly_cost: number;
  currency: string;
  details: PlatformDetail[];
}