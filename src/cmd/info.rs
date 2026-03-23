use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::cache::Cache;
use crate::config::Config;
use crate::leetcode::Client;

#[derive(Args)]
pub struct InfoArgs {
    /// 题号或 slug
    pub question_id: String,
}

pub async fn run(args: InfoArgs) -> Result<()> {
    let config = Config::load_project()?;
    let client = Client::new(&config)?;
    let cache = Cache::load()?;

    let slug = if let Ok(_num) = args.question_id.parse::<u32>() {
        cache
            .get_slug_by_id(&args.question_id)
            .ok_or_else(|| anyhow::anyhow!("题目未找到，请先运行 cache update"))?
    } else {
        args.question_id.clone()
    };

    let q = client.get_question_detail(&slug).await?;

    let difficulty_colored = match q.difficulty.as_str() {
        "Easy" => "简单".green(),
        "Medium" => "中等".yellow(),
        "Hard" => "困难".red(),
        _ => q.difficulty.normal(),
    };

    println!(
        "{}. {} [{}]",
        q.question_frontend_id.bold(),
        q.translated_title.as_deref().unwrap_or(&q.title),
        difficulty_colored,
    );

    if !q.topic_tags.is_empty() {
        let tags: Vec<&str> = q
            .topic_tags
            .iter()
            .map(|t| {
                t.translated_name
                    .as_deref()
                    .unwrap_or(&t.name)
            })
            .collect();
        println!("标签: {}", tags.join(", ").dimmed());
    }

    println!();

    // 渲染题目描述
    let content = q
        .translated_content
        .as_deref()
        .or(q.content.as_deref())
        .unwrap_or("无题目描述");

    let md = htmd::convert(content).unwrap_or_else(|_| content.to_string());
    let skin = termimad::MadSkin::default();
    skin.print_text(&md);

    Ok(())
}
