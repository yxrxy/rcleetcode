use anyhow::{Context, Result};
use clap::Args;
use colored::Colorize;

use crate::cache::Cache;
use crate::codegen;
use crate::config::{self, Config, State};
use crate::leetcode::Client;

#[derive(Args)]
pub struct SubmitArgs {
    /// 题号、slug 或 "last"
    #[arg(default_value = "last")]
    pub question_id: String,
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

pub async fn run(args: SubmitArgs) -> Result<()> {
    let config = Config::load_project()?;
    let client = Client::new(&config)?;
    let cache = Cache::load()?;
    let lang = args.lang.as_deref().unwrap_or(&config.code.lang);

    let slug = if args.question_id == "last" {
        let state = State::load()?;
        state
            .last_question
            .context("没有最近操作的题目")?
            .title_slug
    } else if let Ok(_) = args.question_id.parse::<u32>() {
        cache
            .get_slug_by_id(&args.question_id)
            .ok_or_else(|| anyhow::anyhow!("题目未找到"))?
    } else {
        args.question_id.clone()
    };

    let question = client.get_question_detail(&slug).await?;

    // 读取代码
    let root = config::find_project_root()?;
    let padded_id = config::pad_id(&question.question_frontend_id);
    let problem_dir = config::problem_dir(&root, lang, &padded_id, &question.title_slug);
    let solution_file = problem_dir.join(codegen::solution_filename(lang));

    if !solution_file.exists() {
        anyhow::bail!("解题文件不存在: {}", solution_file.display());
    }

    let code = std::fs::read_to_string(&solution_file)?;

    println!("正在提交 {}...", slug.cyan());
    let result = client
        .submit_code(&question, lang, &code)
        .await
        .context("提交失败")?;

    if result.status_code == 10 {
        println!("{}", "✓ Accepted".green().bold());
        println!(
            "  通过用例: {}/{}",
            result.total_correct.unwrap_or(0),
            result.total_testcases.unwrap_or(0),
        );
        if let Some(ref rt) = result.status_runtime {
            println!("  运行时间: {}", rt);
        }
        if let Some(ref mem) = result.status_memory {
            println!("  内存消耗: {}", mem);
        }
        if let Some(pct) = result.runtime_percentile {
            println!("  速度超过: {:.1}%", pct);
        }
        if let Some(pct) = result.memory_percentile {
            println!("  内存超过: {:.1}%", pct);
        }
    } else {
        println!("{} {}", "✗".red().bold(), result.status_msg.red());
        if let Some(ref err) = result.compile_error {
            println!("  编译错误:\n{}", err);
        }
        if let Some(ref output) = result.code_output {
            println!("  实际输出: {}", output);
        }
        if let Some(ref expected) = result.expected_output {
            println!("  期望输出: {}", expected);
        }
    }

    Ok(())
}
