use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub author: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub leetcode: LeetCodeConfig,
    #[serde(default)]
    pub code: CodeConfig,
    #[serde(default)]
    pub editor: EditorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LeetCodeConfig {
    #[serde(default = "default_site")]
    pub site: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeConfig {
    #[serde(default = "default_code_lang")]
    pub lang: String,
    #[serde(default = "default_out_dir")]
    pub out_dir: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditorConfig {
    #[serde(default)]
    pub command: String,
}

fn default_language() -> String {
    "zh".into()
}
fn default_site() -> String {
    "cn".into()
}
fn default_code_lang() -> String {
    "cpp".into()
}
fn default_out_dir() -> String {
    "{{lang}}".into()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            author: String::new(),
            language: default_language(),
            leetcode: LeetCodeConfig::default(),
            code: CodeConfig::default(),
            editor: EditorConfig::default(),
        }
    }
}

impl Default for LeetCodeConfig {
    fn default() -> Self {
        Self {
            site: default_site(),
        }
    }
}

impl Default for CodeConfig {
    fn default() -> Self {
        Self {
            lang: default_code_lang(),
            out_dir: default_out_dir(),
        }
    }
}

impl Default for EditorConfig {
    fn default() -> Self {
        Self {
            command: String::new(),
        }
    }
}

impl Config {
    /// 从文件加载配置
    pub fn load(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = serde_yaml::from_str(&content)?;
        Ok(config)
    }

    /// 保存配置到文件
    pub fn save(&self, path: &Path) -> Result<()> {
        let content = serde_yaml::to_string(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }

    /// 加载项目配置（向上查找 rcleetcode.yaml）
    pub fn load_project() -> Result<Self> {
        let root = super::find_project_root()?;
        Self::load(&root.join("rcleetcode.yaml"))
    }

    /// LeetCode 站点 base URL
    pub fn leetcode_base_url(&self) -> &str {
        match self.leetcode.site.as_str() {
            "us" => "https://leetcode.com",
            _ => "https://leetcode.cn",
        }
    }

    /// GraphQL 端点
    pub fn graphql_url(&self) -> String {
        format!("{}/graphql", self.leetcode_base_url())
    }
}
