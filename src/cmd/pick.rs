use anyhow::{Context, Result};
use clap::Args;
use colored::Colorize;

use crate::codegen;
use crate::config::{self, Config, State, QuestionRef};
use crate::leetcode::Client;
use crate::cache::Cache;

#[derive(Args)]
pub struct PickArgs {
    /// 题号、slug、"today" 或 "last"
    pub question_id: String,
    /// 指定编程语言（覆盖配置）
    #[arg(short, long)]
    pub lang: Option<String>,
}

pub async fn run(args: PickArgs) -> Result<()> {
    let config = Config::load_project()?;
    let client = Client::new(&config)?;
    let cache = Cache::load()?;
    let lang = args.lang.as_deref().unwrap_or(&config.code.lang);

    // 解析题目标识
    let slug = resolve_question(&args.question_id, &client, &cache).await?;

    // 获取题目详情
    println!("正在获取题目 {}...", slug.cyan());
    let question = client.get_question_detail(&slug).await?;

    if question.is_paid_only {
        anyhow::bail!("该题目为付费题，无法获取");
    }

    // 生成代码
    let root = config::find_project_root()?;
    let padded_id = config::pad_id(&question.question_frontend_id);
    let problem_dir = config::problem_dir(&root, lang, &padded_id, &question.title_slug);

    if problem_dir.exists() {
        println!("{}", format!("目录已存在: {}", problem_dir.display()).yellow());
    } else {
        std::fs::create_dir_all(&problem_dir)?;
    }

    // 生成解题文件
    codegen::generate(&question, lang, &problem_dir, &config)?;

    // 更新状态
    let mut state = State::load().unwrap_or_default();
    state.last_question = Some(QuestionRef {
        frontend_id: question.question_frontend_id.clone(),
        title_slug: question.title_slug.clone(),
    });
    state.save()?;

    let difficulty_colored = match question.difficulty.as_str() {
        "Easy" => "简单".green(),
        "Medium" => "中等".yellow(),
        "Hard" => "困难".red(),
        _ => question.difficulty.normal(),
    };

    println!();
    println!(
        "{} {}. {} [{}]",
        "✓".green().bold(),
        question.question_frontend_id,
        question.translated_title.as_deref().unwrap_or(&question.title),
        difficulty_colored,
    );
    println!("  目录: {}", problem_dir.display().to_string().cyan());

    // 如果配置了编辑器则打开
    if !config.editor.command.is_empty() {
        let solution_file = codegen::solution_filename(lang);
        let file_path = problem_dir.join(&solution_file);
        std::process::Command::new(&config.editor.command)
            .arg(&file_path)
            .spawn()
            .context("打开编辑器失败")?;
    }

    Ok(())
}

/// 将用户输入的题目标识解析为 title_slug
async fn resolve_question(qid: &str, client: &Client, cache: &Cache) -> Result<String> {
    match qid {
        "today" => {
            let slug = client.get_daily_question().await?;
            Ok(slug)
        }
        "last" => {
            let state = State::load()?;
            let q = state.last_question.context("没有最近操作的题目")?;
            Ok(q.title_slug)
        }
        _ => {
            // 尝试数字 ID
            if let Ok(_num) = qid.parse::<u32>() {
                if let Some(slug) = cache.get_slug_by_id(qid) {
                    return Ok(slug);
                }
                // 缓存中没有，尝试从 API 查找
                anyhow::bail!(
                    "题目 {} 未在缓存中找到，请先运行 `rcleetcode cache update`",
                    qid
                );
            }
            // 当作 slug 处理
            Ok(qid.to_string())
        }
    }
}
