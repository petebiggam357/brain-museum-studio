//! Multi-User Brain Profiles & Remembered Muse 2 Device Manager (`config/profiles.json`).

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct BrainProfile {
    pub id: String,
    pub name: String,
    pub focus_baseline: f64,
    pub calm_baseline: f64,
    pub focus_threshold: f64,
    pub calibrated: bool,
    pub last_device_address: Option<String>,
    pub last_device_name: Option<String>,
}

impl Default for BrainProfile {
    fn default() -> Self {
        Self {
            id: "default".to_string(),
            name: "Default Profile".to_string(),
            focus_baseline: 35.0,
            calm_baseline: 40.0,
            focus_threshold: 50.0,
            calibrated: false,
            last_device_address: None,
            last_device_name: None,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Store {
    active_id: String,
    profiles: HashMap<String, BrainProfile>,
}

pub struct ProfileManager {
    path: PathBuf,
    store: Store,
}

impl ProfileManager {
    pub fn new(path: PathBuf) -> Self {
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut default_map = HashMap::new();
        default_map.insert("default".to_string(), BrainProfile::default());
        let mut store = Store {
            active_id: "default".to_string(),
            profiles: default_map,
        };
        if let Ok(text) = fs::read_to_string(&path) {
            if let Ok(loaded) = serde_json::from_str::<Store>(&text) {
                if !loaded.profiles.is_empty() {
                    store = loaded;
                }
            }
        }
        Self { path, store }
    }

    fn save(&self) {
        if let Ok(json) = serde_json::to_string_pretty(&self.store) {
            let _ = fs::write(&self.path, json);
        }
    }

    pub fn active(&self) -> BrainProfile {
        self.store
            .profiles
            .get(&self.store.active_id)
            .cloned()
            .unwrap_or_default()
    }

    pub fn create(&mut self, name: &str) -> BrainProfile {
        let slug: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_alphanumeric() { c } else { '_' })
            .collect();
        let id = if slug.is_empty() {
            format!("profile_{}", self.store.profiles.len() + 1)
        } else {
            slug
        };
        let prof = BrainProfile {
            id: id.clone(),
            name: name.trim().to_string(),
            ..BrainProfile::default()
        };
        self.store.profiles.insert(id.clone(), prof.clone());
        self.store.active_id = id;
        self.save();
        prof
    }

    pub fn select(&mut self, id: &str) -> Option<BrainProfile> {
        if self.store.profiles.contains_key(id) {
            self.store.active_id = id.to_string();
            self.save();
            return Some(self.active());
        }
        None
    }

    pub fn update_active_device(&mut self, addr: String, name: String) {
        if let Some(p) = self.store.profiles.get_mut(&self.store.active_id) {
            p.last_device_address = Some(addr);
            p.last_device_name = Some(name);
            self.save();
        }
    }

    pub fn update_active_calibration(&mut self, focus_base: f64, calm_base: f64, thresh: f64) {
        if let Some(p) = self.store.profiles.get_mut(&self.store.active_id) {
            p.focus_baseline = focus_base;
            p.calm_baseline = calm_base;
            p.focus_threshold = thresh;
            p.calibrated = true;
            self.save();
        }
    }

    pub fn payload(&self) -> serde_json::Value {
        let list: Vec<&BrainProfile> = self.store.profiles.values().collect();
        serde_json::json!({
            "active_id": self.store.active_id,
            "active": self.active(),
            "profiles": list,
        })
    }
}
