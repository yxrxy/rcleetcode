use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::{self, Config};
use crate::leetcode::Client;
use crate::problemlist::{ProblemList, Store};

#[derive(Args)]
pub struct PullArgs {
    /// 题单标识：内置别名（hot100, interview150 等）或力扣 studyplan slug
    pub slug: String,
    /// 自定义题单名称
    #[arg(short, long)]
    pub name: Option<String>,
}

/// 内置别名 → 力扣 studyplan slug 映射
fn resolve_alias(input: &str) -> &str {
    match input.to_lowercase().as_str() {
        "hot100" | "hot-100" | "top100" => "top-100-liked",
        "interview150" | "interview-150" | "top150" => "top-interview-150",
        "75" | "leetcode75" | "leetcode-75" => "leetcode-75",
        "sql50" | "sql-50" => "top-sql-50",
        "algo" | "算法" | "intro" => "introduction-to-algorithms",
        "dp" | "动态规划" => "dynamic-programming",
        "binary-search" | "二分" => "binary-search",
        "graph" | "图论" => "graph",
        _ => input, // 直接当作 studyplan slug
    }
}

pub async fn run(args: PullArgs) -> Result<()> {
    let config = Config::load_project()?;
    let client = Client::new(&config)?;
    let slug = resolve_alias(&args.slug);

    println!("正在拉取题单 {}...", slug.cyan());

    let plan = client.get_study_plan(slug).await?;

    let list_name = args.name.unwrap_or_else(|| slug.to_string());

    let list = ProblemList {
        name: list_name.clone(),
        description: plan.description,
        source: "leetcode".into(),
        source_url: Some(format!(
            "{}/studyplan/{}",
            config.leetcode_base_url(),
            slug
        )),
        created_at: chrono::Utc::now(),
        sections: plan.sections,
    };

    let root = config::find_project_root()?;
    let store = Store::new(&root);
    store.save(&list)?;

    let total: usize = list.sections.iter().map(|s| s.problems.len()).sum();
    println!("{} 题单 {} 已拉取（{} 题）", "✓".green(), list_name.cyan(), total);
    println!("  运行 {} 激活", format!("rcl use {}", list_name).cyan());
    Ok(())
}
