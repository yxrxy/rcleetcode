use anyhow::{Context, Result};
use clap::Args;
use colored::Colorize;

use crate::codegen;
use crate::config::{self, Config, State, QuestionRef, ListPosition};
use crate::leetcode::Client;
use crate::problemlist::Store;

#[derive(Args)]
pub struct NextArgs {
    /// 跳过已完成的题目
    #[arg(long)]
    pub skip_done: bool,
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

#[derive(Args)]
pub struct PrevArgs {
    /// 跳过已完成的题目
    #[arg(long)]
    pub skip_done: bool,
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

#[derive(Args)]
pub struct GotoArgs {
    /// 题号
    pub question_id: String,
    /// 指定编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
}

pub async fn run_now() -> Result<()> {
    let state = State::load()?;

    // 当前题目
    let q = state
        .last_question
        .as_ref()
        .context("没有当前题目，请先 rcl next 或 rcl pick")?;

    let cache = crate::cache::Cache::load()?;
    let cached = cache.get_entry_by_id(&q.frontend_id);
    let title = cached
        .as_ref()
        .map(|e| e.title.as_str())
        .unwrap_or(&q.title_slug);
    let difficulty = cached
        .as_ref()
        .map(|e| e.difficulty.as_str())
        .unwrap_or("");

    let diff_colored = match difficulty {
        "EASY" | "Easy" => "Easy".green(),
        "MEDIUM" | "Medium" => "Medium".yellow(),
        "HARD" | "Hard" => "Hard".red(),
        _ => difficulty.normal(),
    };

    println!(
        "当前题目: {}. {} [{}]",
        q.frontend_id.bold(),
        title,
        diff_colored,
    );

    // 题单进度
    if let Some(ref list_name) = state.active_list {
        if let Ok(root) = config::find_project_root() {
            let store = Store::new(&root);
            if let Ok(list) = store.load(list_name) {
                let total: usize = list.sections.iter().map(|s| s.problems.len()).sum();

                if let Some(pos) = state.list_positions.get(list_name) {
                    let current: usize = list.sections[..pos.section_index]
                        .iter()
                        .map(|s| s.problems.len())
                        .sum::<usize>()
                        + pos.problem_index
                        + 1;
                    let section_name = list.sections.get(pos.section_index)
                        .map(|s| s.name.as_str())
                        .unwrap_or("");

                    println!(
                        "题单进度: {} [{}/{}] > {}",
                        list_name.cyan(),
                        current,
                        total,
                        section_name.dimmed(),
                    );
                } else {
                    println!("题单: {} ({} 题)", list_name.cyan(), total);
                }
            }
        }
    }

    // 题目描述
    let config = Config::load_project().unwrap_or_default();
    let lang = &config.code.lang;
    if let Ok(root) = config::find_project_root() {
        let padded_id = config::pad_id(&q.frontend_id);
        let problem_dir = config::problem_dir(&root, lang, &padded_id, &q.title_slug);

        let question_file = problem_dir.join("question.md");
        if question_file.exists() {
            println!();
            let content = std::fs::read_to_string(&question_file).unwrap_or_default();
            let cleaned = crate::codegen::clean_md(&content);
            let skin = termimad::MadSkin::default();
            skin.print_text(&cleaned);
        }
    }

    Ok(())
}

pub async fn run_next(args: NextArgs) -> Result<()> {
    navigate(true, args.skip_done, args.lang).await
}

pub async fn run_prev(args: PrevArgs) -> Result<()> {
    navigate(false, args.skip_done, args.lang).await
}

pub async fn run_goto(args: GotoArgs) -> Result<()> {
    let config = Config::load_project()?;
    let mut state = State::load()?;
    let lang = args.lang.as_deref().unwrap_or(&config.code.lang);

    let list_name = state
        .active_list
        .clone()
        .context("没有活跃题单，请先运行 `rcl use <名称>`")?;

    let root = config::find_project_root()?;
    let store = Store::new(&root);
    let list = store.load(&list_name)?;

    // 在题单中查找该题号
    let target_id = &args.question_id;
    let mut found = false;
    for (si, section) in list.sections.iter().enumerate() {
        for (pi, prob) in section.problems.iter().enumerate() {
            if prob.frontend_id == *target_id || prob.title_slug == *target_id {
                // 更新位置
                let pos = state
                    .list_positions
                    .entry(list_name.clone())
                    .or_insert(ListPosition {
                        section_index: 0,
                        problem_index: 0,
                    });
                pos.section_index = si;
                pos.problem_index = pi;

                // 计算进度
                let total: usize = list.sections.iter().map(|s| s.problems.len()).sum();
                let current: usize = list.sections[..si]
                    .iter()
                    .map(|s| s.problems.len())
                    .sum::<usize>()
                    + pi
                    + 1;

                println!(
                    "[{}/{}] {} > {}. {}",
                    current,
                    total,
                    section.name.dimmed(),
                    prob.frontend_id.bold(),
                    prob.title,
                );

                // 拉取并生成代码
                let client = Client::new(&config)?;
                let question = client.get_question_detail(&prob.title_slug).await?;
                let padded_id = config::pad_id(&question.question_frontend_id);
                let problem_dir =
                    config::problem_dir(&root, lang, &padded_id, &question.title_slug);

                if !problem_dir.exists() {
                    std::fs::create_dir_all(&problem_dir)?;
                    codegen::generate(&question, lang, &problem_dir, &config)?;
                    println!(
                        "{} 已生成: {}",
                        "✓".green(),
                        problem_dir.display().to_string().cyan()
                    );
                } else {
                    println!(
                        "  目录已存在: {}",
                        problem_dir.display().to_string().dimmed()
                    );
                }

                state.last_question = Some(QuestionRef {
                    frontend_id: question.question_frontend_id.clone(),
                    title_slug: question.title_slug.clone(),
                });
                state.save()?;

                // 打开编辑器
                if !config.editor.command.is_empty() {
                    let solution_file = problem_dir.join(codegen::solution_filename(lang));
                    std::process::Command::new(&config.editor.command)
                        .arg(&solution_file)
                        .spawn()
                        .ok();
                }

                found = true;
                break;
            }
        }
        if found {
            break;
        }
    }

    if !found {
        anyhow::bail!(
            "题目 {} 不在当前题单 {} 中",
            target_id,
            list_name
        );
    }

    Ok(())
}

async fn navigate(forward: bool, _skip_done: bool, lang_override: Option<String>) -> Result<()> {
    let config = Config::load_project()?;
    let mut state = State::load()?;
    let lang = lang_override.as_deref().unwrap_or(&config.code.lang);

    let list_name = state
        .active_list
        .clone()
        .context("没有活跃题单，请先运行 `rcl use <名称>`")?;

    let root = config::find_project_root()?;
    let store = Store::new(&root);
    let list = store.load(&list_name)?;

    // 获取当前位置，first_time 表示是否首次进入该题单
    let first_time = !state.list_positions.contains_key(&list_name);
    let pos = state
        .list_positions
        .entry(list_name.clone())
        .or_insert(ListPosition {
            section_index: 0,
            problem_index: 0,
        });

    // 首次 next：展示第一题，不移动
    // 后续 next：向前移动一步
    if forward {
        if !first_time {
            pos.problem_index += 1;
        }
        // 检查是否超出当前 Section
        while pos.section_index < list.sections.len()
            && pos.problem_index >= list.sections[pos.section_index].problems.len()
        {
            pos.section_index += 1;
            pos.problem_index = 0;
        }
        if pos.section_index >= list.sections.len() {
            println!("{}", "已到达题单末尾！".green().bold());
            pos.section_index = list.sections.len().saturating_sub(1);
            pos.problem_index = list
                .sections
                .last()
                .map(|s| s.problems.len().saturating_sub(1))
                .unwrap_or(0);
            state.save()?;
            return Ok(());
        }
    } else {
        if pos.problem_index > 0 {
            pos.problem_index -= 1;
        } else if pos.section_index > 0 {
            pos.section_index -= 1;
            pos.problem_index = list.sections[pos.section_index]
                .problems
                .len()
                .saturating_sub(1);
        } else {
            println!("{}", "已到达题单开头！".yellow().bold());
            state.save()?;
            return Ok(());
        }
    }

    let section = &list.sections[pos.section_index];
    let problem = &section.problems[pos.problem_index];

    // 计算进度
    let total: usize = list.sections.iter().map(|s| s.problems.len()).sum();
    let current: usize = list.sections[..pos.section_index]
        .iter()
        .map(|s| s.problems.len())
        .sum::<usize>()
        + pos.problem_index
        + 1;

    println!(
        "[{}/{}] {} > {}. {}",
        current,
        total,
        section.name.dimmed(),
        problem.frontend_id.bold(),
        problem.title,
    );

    // 拉取题目并生成代码
    let client = Client::new(&config)?;
    let question = client.get_question_detail(&problem.title_slug).await?;

    let padded_id = config::pad_id(&question.question_frontend_id);
    let problem_dir = config::problem_dir(&root, lang, &padded_id, &question.title_slug);

    if !problem_dir.exists() {
        std::fs::create_dir_all(&problem_dir)?;
        codegen::generate(&question, lang, &problem_dir, &config)?;
        println!(
            "{} 已生成: {}",
            "✓".green(),
            problem_dir.display().to_string().cyan()
        );
    } else {
        println!(
            "  目录已存在: {}",
            problem_dir.display().to_string().dimmed()
        );
    }

    // 更新状态
    state.last_question = Some(QuestionRef {
        frontend_id: question.question_frontend_id.clone(),
        title_slug: question.title_slug.clone(),
    });
    state.save()?;

    // 打开编辑器
    if !config.editor.command.is_empty() {
        let solution_file = problem_dir.join(codegen::solution_filename(lang));
        std::process::Command::new(&config.editor.command)
            .arg(&solution_file)
            .spawn()
            .ok();
    }

    Ok(())
}
