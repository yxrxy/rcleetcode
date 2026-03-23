use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// 题单
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProblemList {
    pub name: String,
    #[serde(default)]
    pub description: String,
    #[serde(default = "default_source")]
    pub source: String,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default = "Utc::now")]
    pub created_at: DateTime<Utc>,
    pub sections: Vec<Section>,
}

/// 题单中的分组
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Section {
    pub name: String,
    pub problems: Vec<ProblemEntry>,
}

/// 题单中的单个题目
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProblemEntry {
    pub frontend_id: String,
    pub title_slug: String,
    pub title: String,
    #[serde(default)]
    pub difficulty: String,
    #[serde(default)]
    pub rating: i32,
    #[serde(default)]
    pub note: String,
}

fn default_source() -> String {
    "local".into()
}
