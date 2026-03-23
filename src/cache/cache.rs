use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::leetcode::QuestionSummary;
use crate::problemlist::ProblemEntry;

/// 本地题目缓存，ID → 简要信息
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Cache {
    /// frontend_id -> QuestionSummary
    pub questions: HashMap<String, CachedQuestion>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedQuestion {
    pub frontend_id: String,
    pub title: String,
    pub title_slug: String,
    pub translated_title: Option<String>,
    pub difficulty: String,
    pub is_paid_only: bool,
}

impl Cache {
    pub fn load() -> Result<Self> {
        let path = crate::config::cache_dir()?.join("problems.json");
        if !path.exists() {
            return Ok(Self::default());
        }
        let content = std::fs::read_to_string(&path)?;
        let cache: Cache = serde_json::from_str(&content)?;
        Ok(cache)
    }

    pub fn save(&self) -> Result<()> {
        let path = crate::config::cache_dir()?.join("problems.json");
        let content = serde_json::to_string(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    pub fn from_questions(questions: &[QuestionSummary]) -> Self {
        let mut map = HashMap::new();
        for q in questions {
            map.insert(
                q.question_frontend_id.clone(),
                CachedQuestion {
                    frontend_id: q.question_frontend_id.clone(),
                    title: q.title.clone(),
                    title_slug: q.title_slug.clone(),
                    translated_title: q.translated_title.clone(),
                    difficulty: q.difficulty.clone(),
                    is_paid_only: q.is_paid_only,
                },
            );
        }
        Self { questions: map }
    }

    /// 通过题号获取 slug
    pub fn get_slug_by_id(&self, id: &str) -> Option<String> {
        self.questions.get(id).map(|q| q.title_slug.clone())
    }

    /// 通过 slug 获取题号
    pub fn get_id_by_slug(&self, slug: &str) -> Option<String> {
        self.questions
            .values()
            .find(|q| q.title_slug == slug)
            .map(|q| q.frontend_id.clone())
    }

    /// 获取题目的 ProblemEntry（用于题单）
    pub fn get_entry_by_id(&self, id: &str) -> Option<ProblemEntry> {
        self.questions.get(id).map(|q| ProblemEntry {
            frontend_id: q.frontend_id.clone(),
            title_slug: q.title_slug.clone(),
            title: q
                .translated_title
                .clone()
                .unwrap_or_else(|| q.title.clone()),
            difficulty: q.difficulty.clone(),
            rating: 0,
            note: String::new(),
        })
    }
}
