use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

use super::ProblemList;

/// 题单持久化存储
pub struct Store {
    dir: PathBuf,
}

impl Store {
    pub fn new(project_root: &Path) -> Self {
        Self {
            dir: crate::config::lists_dir(project_root),
        }
    }

    /// 加载题单
    pub fn load(&self, name: &str) -> Result<ProblemList> {
        let path = self.dir.join(format!("{}.yaml", name));
        let content = std::fs::read_to_string(&path)
            .context(format!("题单 {} 不存在", name))?;
        let list: ProblemList = serde_yaml::from_str(&content)?;
        Ok(list)
    }

    /// 保存题单
    pub fn save(&self, list: &ProblemList) -> Result<()> {
        std::fs::create_dir_all(&self.dir)?;
        let path = self.dir.join(format!("{}.yaml", list.name));
        let content = serde_yaml::to_string(list)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    /// 删除题单
    pub fn delete(&self, name: &str) -> Result<()> {
        let path = self.dir.join(format!("{}.yaml", name));
        if path.exists() {
            std::fs::remove_file(&path)?;
        }
        Ok(())
    }

    /// 列出所有题单
    pub fn list_all(&self) -> Result<Vec<String>> {
        if !self.dir.exists() {
            return Ok(vec![]);
        }
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&self.dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "yaml") {
                if let Some(stem) = path.file_stem() {
                    names.push(stem.to_string_lossy().to_string());
                }
            }
        }
        names.sort();
        Ok(names)
    }
}
