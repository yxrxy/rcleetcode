use anyhow::{Context, Result};
use clap::Args;
use colored::Colorize;

use crate::cache::Cache;
use crate::codegen;
use crate::config::{self, Config, State};
use crate::leetcode::Client;

#[derive(Args)]
pub struct TestArgs {
    /// 题号、slug 或 "last"
    #[arg(default_value = "last")]
    pub question_id: String,
    /// 自定义测试用例（覆盖 testcases.txt）
    #[arg(short, long)]
    pub cases: Option<String>,
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

pub async fn run(args: TestArgs) -> Result<()> {
    let config = Config::load_project()?;
    let client = Client::new(&config)?;
    let cache = Cache::load()?;
    let lang = args.lang.as_deref().unwrap_or(&config.code.lang);

    let slug = resolve_slug(&args.question_id, &cache)?;
    let question = client.get_question_detail(&slug).await?;

    // 读取解题代码
    let root = config::find_project_root()?;
    let padded_id = config::pad_id(&question.question_frontend_id);
    let problem_dir = config::problem_dir(&root, lang, &padded_id, &question.title_slug);
    let solution_file = problem_dir.join(codegen::solution_filename(lang));

    if !solution_file.exists() {
        anyhow::bail!("解题文件不存在: {}，请先运行 pick", solution_file.display());
    }

    let code = std::fs::read_to_string(&solution_file)?;

    // 读取测试用例
    let testcases = if let Some(cases) = args.cases {
        cases
    } else {
        let tc_file = problem_dir.join("testcases.txt");
        if tc_file.exists() {
            std::fs::read_to_string(&tc_file)?
        } else {
            question.example_testcases.clone().unwrap_or_default()
        }
    };

    println!("正在测试 {}...", slug.cyan());
    let result = client
        .run_code(&question, lang, &code, &testcases)
        .await
        .context("测试运行失败")?;

    // 显示结果
    if result.status_code == 10 {
        println!("{}", "✓ 测试通过".green().bold());
        println!(
            "  通过用例: {}/{}",
            result.total_correct.unwrap_or(0),
            result.total_testcases.unwrap_or(0)
        );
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
        if let Some(ref last_tc) = result.last_testcase {
            println!("  失败用例: {}", last_tc);
        }
    }

    Ok(())
}

fn resolve_slug(qid: &str, cache: &Cache) -> Result<String> {
    if qid == "last" {
        let state = State::load()?;
        let q = state.last_question.context("没有最近操作的题目")?;
        return Ok(q.title_slug);
    }
    if let Ok(_) = qid.parse::<u32>() {
        if let Some(slug) = cache.get_slug_by_id(qid) {
            return Ok(slug);
        }
        anyhow::bail!("题目 {} 未找到，请先 cache update", qid);
    }
    Ok(qid.to_string())
}
