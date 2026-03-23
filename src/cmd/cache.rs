use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;

use crate::config::Config;
use crate::leetcode::Client;

#[derive(Subcommand)]
pub enum CacheCommands {
    /// 刷新本地题目缓存
    Update,
    /// 清除缓存
    Clear,
}

pub async fn run(cmd: CacheCommands) -> Result<()> {
    match cmd {
        CacheCommands::Update => {
            let config = Config::load_project()?;
            let client = Client::new(&config)?;

            println!("正在拉取题目列表...");
            let questions = client.get_all_questions().await?;

            let cache = crate::cache::Cache::from_questions(&questions);
            cache.save()?;

            println!(
                "{} 缓存已更新，共 {} 题",
                "✓".green(),
                questions.len().to_string().cyan()
            );
            Ok(())
        }
        CacheCommands::Clear => {
            let path = crate::config::cache_dir()?;
            if path.exists() {
                std::fs::remove_dir_all(&path)?;
            }
            println!("{}", "✓ 缓存已清除".green());
            Ok(())
        }
    }
}
