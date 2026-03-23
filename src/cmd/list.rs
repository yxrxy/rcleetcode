use anyhow::Result;
use clap::Args;
use colored::Colorize;

use crate::config::{self, Config, State};
use crate::problemlist::{ProblemEntry, ProblemList, Section, Store};

// ---- Args 定义 ----

#[derive(Args)]
pub struct CreateArgs {
    /// 题单名称
    pub name: String,
    /// 题号列表，逗号分隔
    #[arg(short, long)]
    pub problems: Option<String>,
}

#[derive(Args)]
pub struct DeleteArgs {
    /// 题单名称
    pub name: String,
}

#[derive(Args)]
pub struct ShowArgs {
    /// 题单名称（默认当前活跃题单）
    pub name: Option<String>,
}

#[derive(Args)]
pub struct ImportArgs {
    /// 来源（URL 或文件路径）
    pub source: String,
    /// 题单名称
    #[arg(short, long)]
    pub name: Option<String>,
    /// 格式：url / yaml / json
    #[arg(short, long, default_value = "url")]
    pub format: String,
}

#[derive(Args)]
pub struct AddArgs {
    /// 题单名称
    pub name: String,
    /// 题号列表
    pub problems: Vec<String>,
}

#[derive(Args)]
pub struct RemoveArgs {
    /// 题单名称
    pub name: String,
    /// 题号列表
    pub problems: Vec<String>,
}

#[derive(Args)]
pub struct UseArgs {
    /// 题单名称
    pub name: String,
}

// ---- 命令实现 ----

pub async fn run_create(args: CreateArgs) -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);

    let mut sections = vec![Section {
        name: "默认分组".into(),
        problems: vec![],
    }];

    if let Some(probs) = args.problems {
        let cache = crate::cache::Cache::load()?;
        let entries: Vec<ProblemEntry> = probs
            .split(',')
            .filter_map(|id| cache.get_entry_by_id(id.trim()))
            .collect();
        sections[0].problems = entries;
    }

    let list = ProblemList {
        name: args.name.clone(),
        description: String::new(),
        source: "local".into(),
        source_url: None,
        created_at: chrono::Utc::now(),
        sections,
    };

    store.save(&list)?;
    println!("{} 题单 {} 已创建", "✓".green(), args.name.cyan());
    Ok(())
}

pub async fn run_delete(args: DeleteArgs) -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);
    store.delete(&args.name)?;

    if let Ok(mut state) = State::load() {
        if state.active_list.as_deref() == Some(&args.name) {
            state.active_list = None;
        }
        state.list_positions.remove(&args.name);
        let _ = state.save();
    }

    println!("{} 题单 {} 已删除", "✓".green(), args.name.cyan());
    Ok(())
}

pub async fn run_show(args: ShowArgs) -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);

    let list_name = args
        .name
        .or_else(|| State::load().ok().and_then(|s| s.active_list))
        .ok_or_else(|| anyhow::anyhow!("请指定题单名或先 `rcl use <名称>` 激活一个题单"))?;

    let list = store.load(&list_name)?;
    let state = State::load().unwrap_or_default();
    let pos = state.list_positions.get(&list_name);

    let total: usize = list.sections.iter().map(|s| s.problems.len()).sum();
    println!("  {} [0/{} 完成]\n", list.name.bold(), total);

    for (si, section) in list.sections.iter().enumerate() {
        println!("  {}、{}", si + 1, section.name.bold());
        for (pi, prob) in section.problems.iter().enumerate() {
            let is_current =
                pos.is_some_and(|p| p.section_index == si && p.problem_index == pi);
            let marker = if is_current { "▸" } else { " " };
            let difficulty = match prob.difficulty.as_str() {
                "Easy" => "Easy".green(),
                "Medium" => "Medium".yellow(),
                "Hard" => "Hard".red(),
                _ => prob.difficulty.normal(),
            };
            println!(
                "  {} [ ] {}. {} ({})",
                marker, prob.frontend_id, prob.title, difficulty,
            );
        }
        println!();
    }
    Ok(())
}

pub async fn run_import(args: ImportArgs) -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);
    let config = Config::load_project()?;

    let list = crate::problemlist::import(&args.source, args.name, &args.format, &config).await?;
    let list_name = list.name.clone();
    store.save(&list)?;
    println!("{} 题单 {} 已导入", "✓".green(), list_name.cyan());
    Ok(())
}

pub async fn run_add(args: AddArgs) -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);
    let mut list = store.load(&args.name)?;
    let cache = crate::cache::Cache::load()?;

    for id in &args.problems {
        if let Some(entry) = cache.get_entry_by_id(id.trim()) {
            if list.sections.is_empty() {
                list.sections.push(Section {
                    name: "默认分组".into(),
                    problems: vec![],
                });
            }
            list.sections.last_mut().unwrap().problems.push(entry);
        } else {
            println!("{} 题目 {} 未在缓存中找到，跳过", "⚠".yellow(), id);
        }
    }
    store.save(&list)?;
    println!("{} 已添加到题单 {}", "✓".green(), args.name.cyan());
    Ok(())
}

pub async fn run_remove(args: RemoveArgs) -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);
    let mut list = store.load(&args.name)?;

    for section in &mut list.sections {
        section
            .problems
            .retain(|p| !args.problems.contains(&p.frontend_id));
    }
    store.save(&list)?;
    println!("{} 已从题单 {} 移除", "✓".green(), args.name.cyan());
    Ok(())
}

pub async fn run_use(args: UseArgs) -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);
    let _ = store.load(&args.name)?;

    let mut state = State::load().unwrap_or_default();
    state.active_list = Some(args.name.clone());
    state.save()?;
    println!("{} 已激活题单 {}", "✓".green(), args.name.cyan());
    Ok(())
}

pub async fn run_ls() -> Result<()> {
    let root = config::find_project_root()?;
    let store = Store::new(&root);
    let lists = store.list_all()?;
    let state = State::load().unwrap_or_default();

    if lists.is_empty() {
        println!("暂无题单，使用 {} 创建", "rcl create".cyan());
        return Ok(());
    }
    for name in &lists {
        let marker = if state.active_list.as_deref() == Some(name) {
            "▸".green().to_string()
        } else {
            " ".to_string()
        };
        let list = store.load(name)?;
        let total: usize = list.sections.iter().map(|s| s.problems.len()).sum();
        println!("{} {} ({} 题)", marker, name.bold(), total);
    }
    Ok(())
}
