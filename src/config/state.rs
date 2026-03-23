use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 可变状态，记录用户当前进度
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct State {
    /// 最近操作的题目
    #[serde(default)]
    pub last_question: Option<QuestionRef>,
    /// 当前活跃题单名
    #[serde(default)]
    pub active_list: Option<String>,
    /// 每个题单的导航位置
    #[serde(default)]
    pub list_positions: HashMap<String, ListPosition>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionRef {
    pub frontend_id: String,
    pub title_slug: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ListPosition {
    pub section_index: usize,
    pub problem_index: usize,
}

impl State {
    pub fn load() -> Result<Self> {
        let path = super::state_file()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)?;
        let state: State = serde_json::from_str(&content)?;
        Ok(state)
    }

    pub fn save(&self) -> Result<()> {
        let path = super::state_file()?;
        let content = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }
}
