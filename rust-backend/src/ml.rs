//! 24-Feature Personal Mental State Gaussian Classifier with Leave-One-Out CV.

use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Sample {
    label: String,
    features: Vec<f64>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct ClassStats {
    mean: Vec<f64>,
    var: Vec<f64>,
    prior: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct PersistedModel {
    samples: Vec<Sample>,
    stats: HashMap<String, ClassStats>,
    trained: bool,
    accuracy: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MlPrediction {
    pub label: String,
    pub confidence: f64,
    pub probabilities: HashMap<String, f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct MlStatus {
    pub trained: bool,
    pub sample_count: usize,
    pub counts: HashMap<String, usize>,
    pub accuracy: Option<f64>,
}

pub struct PersonalStateClassifier {
    path: PathBuf,
    samples: Vec<Sample>,
    stats: HashMap<String, ClassStats>,
    pub trained: bool,
    pub accuracy: Option<f64>,
}

impl PersonalStateClassifier {
    pub fn new(models_dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&models_dir);
        let path = models_dir.join("personal_ml.json");
        let mut me = Self {
            path,
            samples: Vec::new(),
            stats: HashMap::new(),
            trained: false,
            accuracy: None,
        };
        me.load();
        me
    }

    fn load(&mut self) {
        if let Ok(text) = fs::read_to_string(&self.path) {
            if let Ok(p) = serde_json::from_str::<PersistedModel>(&text) {
                self.samples = p.samples;
                self.stats = p.stats;
                self.trained = p.trained;
                self.accuracy = p.accuracy;
            }
        }
    }

    fn save(&self) {
        let p = PersistedModel {
            samples: self.samples.clone(),
            stats: self.stats.clone(),
            trained: self.trained,
            accuracy: self.accuracy,
        };
        if let Ok(json) = serde_json::to_string_pretty(&p) {
            let _ = fs::write(&self.path, json);
        }
    }

    pub fn add_sample(&mut self, label: &str, features: Vec<f64>) {
        let clean = label.trim().to_string();
        if clean.is_empty() || features.is_empty() {
            return;
        }
        self.samples.push(Sample {
            label: clean,
            features,
        });
        self.save();
    }

    pub fn clear(&mut self) {
        self.samples.clear();
        self.stats.clear();
        self.trained = false;
        self.accuracy = None;
        self.save();
    }

    pub fn status(&self) -> MlStatus {
        let mut counts = HashMap::new();
        for s in &self.samples {
            *counts.entry(s.label.clone()).or_insert(0) += 1;
        }
        MlStatus {
            trained: self.trained,
            sample_count: self.samples.len(),
            counts,
            accuracy: self.accuracy,
        }
    }

    fn fit_stats(samples: &[Sample]) -> HashMap<String, ClassStats> {
        let mut grouped: HashMap<&str, Vec<&[f64]>> = HashMap::new();
        for s in samples {
            grouped.entry(&s.label).or_default().push(&s.features);
        }
        let total = samples.len().max(1) as f64;
        let mut out = HashMap::new();
        for (label, rows) in grouped {
            let dim = rows[0].len();
            let n = rows.len() as f64;
            let mut mean = vec![0.0; dim];
            for r in &rows {
                for (i, &v) in r.iter().enumerate() {
                    mean[i] += v;
                }
            }
            for m in &mut mean {
                *m /= n;
            }
            let mut var = vec![0.0; dim];
            for r in &rows {
                for (i, &v) in r.iter().enumerate() {
                    let d = v - mean[i];
                    var[i] += d * d;
                }
            }
            for v in &mut var {
                *v = (*v / n).max(1.0); // smoothing floor
            }
            out.insert(
                label.to_string(),
                ClassStats {
                    mean,
                    var,
                    prior: (n / total).max(1e-6),
                },
            );
        }
        out
    }

    fn predict_with(stats: &HashMap<String, ClassStats>, features: &[f64]) -> Option<MlPrediction> {
        if stats.len() < 2 {
            return None;
        }
        let mut log_scores: Vec<(String, f64)> = Vec::with_capacity(stats.len());
        for (cls, st) in stats {
            if st.mean.len() != features.len() {
                continue;
            }
            let mut lp = st.prior.ln();
            for i in 0..features.len() {
                let d = features[i] - st.mean[i];
                lp -= 0.5 * (st.var[i].ln() + (d * d) / st.var[i]);
            }
            log_scores.push((cls.clone(), lp));
        }
        if log_scores.is_empty() {
            return None;
        }
        let max_lp = log_scores
            .iter()
            .map(|(_, s)| *s)
            .fold(f64::NEG_INFINITY, f64::max);
        let exps: Vec<(String, f64)> = log_scores
            .into_iter()
            .map(|(c, s)| (c, (s - max_lp).exp()))
            .collect();
        let sum_e: f64 = exps.iter().map(|(_, e)| *e).sum::<f64>() + 1e-12;
        let mut probs = HashMap::new();
        let mut best_label = String::new();
        let mut best_p = -1.0;
        for (c, e) in exps {
            let p = e / sum_e;
            if p > best_p {
                best_p = p;
                best_label = c.clone();
            }
            probs.insert(c, (p * 1000.0).round() / 1000.0);
        }
        Some(MlPrediction {
            label: best_label,
            confidence: (best_p * 1000.0).round() / 1000.0,
            probabilities: probs,
        })
    }

    pub fn train(&mut self) -> Result<MlStatus, String> {
        let mut classes = HashMap::new();
        for s in &self.samples {
            *classes.entry(s.label.clone()).or_insert(0usize) += 1;
        }
        if classes.len() < 2 || self.samples.len() < 4 {
            return Err("Collect at least 2 states (4+ total samples) before training".into());
        }
        self.stats = Self::fit_stats(&self.samples);
        self.trained = true;

        // Leave-One-Out cross-validation
        let mut correct = 0usize;
        for i in 0..self.samples.len() {
            let subset: Vec<Sample> = self
                .samples
                .iter()
                .enumerate()
                .filter_map(|(j, s)| (j != i).then_some(s.clone()))
                .collect();
            let st = Self::fit_stats(&subset);
            if let Some(pred) = Self::predict_with(&st, &self.samples[i].features) {
                if pred.label == self.samples[i].label {
                    correct += 1;
                }
            }
        }
        self.accuracy = Some(((correct as f64 / self.samples.len() as f64) * 1000.0).round() / 1000.0);
        self.save();
        Ok(self.status())
    }

    pub fn predict(&self, features: &[f64]) -> Option<MlPrediction> {
        if !self.trained {
            return None;
        }
        Self::predict_with(&self.stats, features)
    }
}
