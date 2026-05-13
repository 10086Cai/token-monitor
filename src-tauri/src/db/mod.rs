pub mod models;

use models::{Account, BalanceSnapshot, AppConfig, ModelUsage};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;

/// JSON file store for all app data
pub struct JsonStore {
    dir: PathBuf,
}

pub struct StoreState(pub Mutex<JsonStore>);

impl JsonStore {
    pub fn new(dir: PathBuf) -> Self {
        fs::create_dir_all(&dir).expect("failed to create data dir");
        let store = Self { dir };
        // Ensure files exist
        store.ensure_file("accounts.json", &Vec::<Account>::new());
        store.ensure_file("snapshots.json", &Vec::<BalanceSnapshot>::new());
        store.ensure_file("config.json", &AppConfig::default());
        store.ensure_file("model_usage.json", &Vec::<ModelUsage>::new());
        store
    }

    fn ensure_file<T: Serialize>(&self, name: &str, default: &T) {
        let path = self.dir.join(name);
        if !path.exists() {
            let json = serde_json::to_string_pretty(default).unwrap_or_default();
            fs::write(&path, json).ok();
        }
    }

    fn file_path(&self, name: &str) -> PathBuf {
        self.dir.join(name)
    }

    fn read_json<T: for<'de> Deserialize<'de> + Default>(&self, name: &str) -> T {
        let path = self.file_path(name);
        match fs::read_to_string(&path) {
            Ok(data) => {
                if data.trim().is_empty() {
                    eprintln!("[JsonStore] {} is empty, using default", name);
                    return T::default();
                }
                serde_json::from_str(&data).unwrap_or_else(|e| {
                    eprintln!("[JsonStore] failed to parse {}: {}, using default", name, e);
                    T::default()
                })
            }
            Err(e) => {
                eprintln!("[JsonStore] failed to read {}: {}, using default", name, e);
                T::default()
            }
        }
    }

    fn write_json<T: Serialize>(&self, name: &str, data: &T) {
        let path = self.file_path(name);
        let temp_path = self.dir.join(format!("{}.tmp", name));
        let json = serde_json::to_string_pretty(data).expect("failed to serialize");
        // Write to temp file first, then rename for atomicity
        fs::write(&temp_path, &json).expect("failed to write temp json");
        fs::rename(&temp_path, &path).expect("failed to rename json");
    }

    // ---- Accounts ----

    pub fn list_accounts(&self) -> Vec<Account> {
        self.read_json("accounts.json")
    }

    pub fn save_account(&self, account: Account) {
        let mut accounts = self.list_accounts();
        accounts.push(account);
        self.write_json("accounts.json", &accounts);
    }

    pub fn remove_account(&self, id: &str) {
        let mut accounts = self.list_accounts();
        accounts.retain(|a| a.id != id);
        self.write_json("accounts.json", &accounts);
    }

    pub fn get_account(&self, id: &str) -> Option<Account> {
        self.list_accounts().into_iter().find(|a| a.id == id)
    }

    pub fn update_account(&self, id: &str, name: &str, api_key: &str, base_url: Option<String>) {
        let mut accounts = self.list_accounts();
        for a in &mut accounts {
            if a.id == id {
                a.name = name.to_string();
                a.api_key = api_key.to_string();
                a.base_url = base_url;
                break;
            }
        }
        self.write_json("accounts.json", &accounts);
    }

    // ---- Snapshots ----

    pub fn list_snapshots(&self) -> Vec<BalanceSnapshot> {
        self.read_json("snapshots.json")
    }

    pub fn add_snapshot(&self, snapshot: BalanceSnapshot) {
        let mut snapshots = self.list_snapshots();
        snapshots.push(snapshot);
        // Keep last 1000 snapshots max
        if snapshots.len() > 1000 {
            let drain = snapshots.len() - 1000;
            snapshots.drain(..drain);
        }
        self.write_json("snapshots.json", &snapshots);
    }

    pub fn snapshots_for_account(&self, account_id: &str) -> Vec<BalanceSnapshot> {
        self.list_snapshots()
            .into_iter()
            .filter(|s| s.account_id == account_id)
            .collect()
    }

    // ---- Config ----

    pub fn get_config(&self) -> AppConfig {
        self.read_json("config.json")
    }

    pub fn set_config(&self, config: AppConfig) {
        self.write_json("config.json", &config);
    }

    // ---- Model Usage ----

    pub fn list_usage(&self) -> Vec<ModelUsage> {
        self.read_json("model_usage.json")
    }

    pub fn add_usage(&self, usage: ModelUsage) {
        let mut all = self.list_usage();
        all.push(usage);
        // Keep max 5000
        if all.len() > 5000 {
            let drain = all.len() - 5000;
            all.drain(..drain);
        }
        self.write_json("model_usage.json", &all);
    }

    pub fn usage_for_account(&self, account_id: &str) -> Vec<ModelUsage> {
        self.list_usage()
            .into_iter()
            .filter(|u| u.account_id == account_id)
            .collect()
    }
}
