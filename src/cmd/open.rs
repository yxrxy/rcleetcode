use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::cache::Cache;
use crate::config::{Config, State};

#[derive(Args)]
pub struct OpenArgs {
    /// 题号或 slug
    pub question_id: String,
}

#[derive(Args)]
pub struct EditArgs {
    /// 题号或 slug
    pub question_id: String,
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

#[derive(Args)]
pub struct DoArgs {
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

#[derive(Args)]
pub struct CatArgs {
    /// 查看类型：code（默认）/ question / testcases
    #[arg(default_value = "code")]
    pub file: String,
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

#[derive(Args)]
pub struct SolutionArgs {
    /// 题号或 slug（默认当前题目）
    pub question_id: Option<String>,
    /// 直接显示第一篇题解，不弹出选择
    #[arg(short = '1', long)]
    pub first: bool,
}

pub async fn run_open(args: OpenArgs) -> Result<()> {
    let config = Config::load_project()?;
    let cache = Cache::load()?;

    let slug = if let Ok(_) = args.question_id.parse::<u32>() {
        cache
            .get_slug_by_id(&args.question_id)
            .ok_or_else(|| anyhow::anyhow!("题目未找到"))?
    } else {
        args.question_id.clone()
    };

    let url = format!("{}/problems/{}/", config.leetcode_base_url(), slug);
    open_browser(&url)?;
    println!("已在浏览器中打开: {}", url);
    Ok(())
}

pub async fn run_edit(args: EditArgs) -> Result<()> {
    let config = Config::load_project()?;
    let cache = Cache::load()?;
    let lang = args.lang.as_deref().unwrap_or(&config.code.lang);

    let slug = if let Ok(_) = args.question_id.parse::<u32>() {
        cache
            .get_slug_by_id(&args.question_id)
            .ok_or_else(|| anyhow::anyhow!("题目未找到"))?
    } else {
        args.question_id.clone()
    };

    // 查找题号用于目录名
    let id = cache.get_id_by_slug(&slug).unwrap_or_default();
    let padded_id = crate::config::pad_id(&id);
    let root = crate::config::find_project_root()?;
    let problem_dir = crate::config::problem_dir(&root, lang, &padded_id, &slug);

    if !problem_dir.exists() {
        anyhow::bail!("目录不存在: {}，请先运行 pick", problem_dir.display());
    }

    let solution_file = problem_dir.join(crate::codegen::solution_filename(lang));
    let editor = if config.editor.command.is_empty() {
        std::env::var("EDITOR").unwrap_or_else(|_| "vim".into())
    } else {
        config.editor.command.clone()
    };

    std::process::Command::new(&editor)
        .arg(&solution_file)
        .status()?;

    Ok(())
}

/// 在终端查看题解
pub async fn run_solution(args: SolutionArgs) -> Result<()> {
    let config = Config::load_project()?;
    let cache = Cache::load()?;
    let client = crate::leetcode::Client::new(&config)?;

    let qid = match args.question_id {
        Some(id) => id,
        None => {
            let state = State::load()?;
            state
                .last_question
                .map(|q| q.title_slug)
                .ok_or_else(|| anyhow::anyhow!("没有当前题目，请指定题号"))?
        }
    };

    let slug = if let Ok(_) = qid.parse::<u32>() {
        cache
            .get_slug_by_id(&qid)
            .ok_or_else(|| anyhow::anyhow!("题目未找到"))?
    } else {
        qid
    };

    println!("正在获取题解...");
    let articles = client.get_solutions(&slug, 10).await?;

    if articles.is_empty() {
        anyhow::bail!("暂无题解");
    }

    let selection = if args.first {
        0
    } else {
        // 列出题解供选择
        let items: Vec<String> = articles
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let tag = if a.is_official { " [官方]" } else { "" };
                format!("{}. {}{} - @{}", i + 1, a.title, tag, a.author)
            })
            .collect();

        dialoguer::Select::new()
            .with_prompt("选择题解")
            .items(&items)
            .default(0)
            .interact()?
    };

    let article = &articles[selection];

    // 渲染 markdown 到终端
    println!("\n{}\n", format!("━━━ {} ━━━", article.title).bold());

    // 题解内容是 markdown（可能混少量 HTML 标签），轻量清理即可
    let content = crate::codegen::clean_solution_md(&article.content);

    let skin = termimad::MadSkin::default();
    skin.print_text(&content);

    println!("\n{}", "━━━ END ━━━".dimmed());
    Ok(())
}

/// 查看当前题目的文件内容
pub async fn run_cat(args: CatArgs) -> Result<()> {
    let config = Config::load_project()?;
    let lang = args.lang.as_deref().unwrap_or(&config.code.lang);

    let state = State::load()?;
    let q = state
        .last_question
        .ok_or_else(|| anyhow::anyhow!("没有当前题目，请先 rcl next 或 rcl pick"))?;

    let root = crate::config::find_project_root()?;
    let padded_id = crate::config::pad_id(&q.frontend_id);
    let problem_dir = crate::config::problem_dir(&root, lang, &padded_id, &q.title_slug);

    if !problem_dir.exists() {
        anyhow::bail!("目录不存在: {}，请先 rcl next 或 rcl pick", problem_dir.display());
    }

    let filename = match args.file.as_str() {
        "code" | "c" => crate::codegen::solution_filename(lang),
        "question" | "q" | "desc" => "question.md".into(),
        "testcases" | "tc" | "test" => "testcases.txt".into(),
        other => {
            // 直接当文件名试试
            other.to_string()
        }
    };

    let file_path = problem_dir.join(&filename);
    if !file_path.exists() {
        anyhow::bail!("文件不存在: {}", file_path.display());
    }

    let content = std::fs::read_to_string(&file_path)?;

    if filename.ends_with(".md") {
        let cleaned = crate::codegen::clean_md(&content);
        let skin = termimad::MadSkin::default();
        skin.print_text(&cleaned);
    } else {
        println!("{}", content);
    }

    Ok(())
}

/// 直接用 vim 打开当前题目的 solution 文件
pub async fn run_do(args: DoArgs) -> Result<()> {
    let config = Config::load_project()?;
    let lang = args.lang.as_deref().unwrap_or(&config.code.lang);

    let state = State::load()?;
    let q = state
        .last_question
        .ok_or_else(|| anyhow::anyhow!("没有当前题目，请先 rcl next 或 rcl pick"))?;

    let root = crate::config::find_project_root()?;
    let padded_id = crate::config::pad_id(&q.frontend_id);
    let problem_dir = crate::config::problem_dir(&root, lang, &padded_id, &q.title_slug);

    if !problem_dir.exists() {
        anyhow::bail!("目录不存在: {}，请先 rcl next 或 rcl pick", problem_dir.display());
    }

    let solution_file = problem_dir.join(crate::codegen::solution_filename(lang));
    let editor = if config.editor.command.is_empty() {
        std::env::var("EDITOR").unwrap_or_else(|_| "vim".into())
    } else {
        config.editor.command.clone()
    };

    std::process::Command::new(&editor)
        .arg(&solution_file)
        .status()?;

    Ok(())
}

fn open_browser(url: &str) -> Result<()> {
    #[cfg(target_os = "linux")]
    std::process::Command::new("xdg-open").arg(url).spawn()?;
    #[cfg(target_os = "macos")]
    std::process::Command::new("open").arg(url).spawn()?;
    #[cfg(target_os = "windows")]
    std::process::Command::new("cmd").args(["/c", "start", url]).spawn()?;
    Ok(())
}
