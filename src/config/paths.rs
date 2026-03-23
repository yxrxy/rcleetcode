use anyhow::{Context, Result};
use std::path::{Path, PathBuf};

/// 向上查找 rcleetcode.yaml，定位项目根目录
pub fn find_project_root() -> Result<PathBuf> {
    let mut dir = std::env::current_dir()?;
    loop {
        if dir.join("rcleetcode.yaml").exists() {
            return Ok(dir);
        }
        if !dir.pop() {
            anyhow::bail!("未找到 rcleetcode.yaml，请先运行 `rcleetcode init`");
        }
    }
}

/// 全局配置目录 ~/.config/rcleetcode/
pub fn global_config_dir() -> Result<PathBuf> {
    let dir = dirs::config_dir()
        .context("无法获取配置目录")?
        .join("rcleetcode");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// 全局缓存目录 ~/.cache/rcleetcode/
pub fn cache_dir() -> Result<PathBuf> {
    let dir = dirs::cache_dir()
        .context("无法获取缓存目录")?
        .join("rcleetcode");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// 认证文件路径
pub fn auth_file() -> Result<PathBuf> {
    Ok(global_config_dir()?.join("auth.yaml"))
}

/// 全局状态文件
pub fn state_file() -> Result<PathBuf> {
    Ok(cache_dir()?.join("state.json"))
}

/// 题单目录
pub fn lists_dir(root: &Path) -> PathBuf {
    root.join("lists")
}

/// 题目输出目录
pub fn problem_dir(root: &Path, lang: &str, padded_id: &str, slug: &str) -> PathBuf {
    root.join(lang).join(format!("{}.{}", padded_id, slug))
}

/// 将题目 ID 补零到 4 位
pub fn pad_id(id: &str) -> String {
    format!("{:0>4}", id)
}
