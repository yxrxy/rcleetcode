mod init;
mod auth;
mod pick;
mod info;
mod open;
mod test_cmd;
mod submit;
mod list;
mod nav;
mod cache;
mod pull;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "rcl", about = "命令行 LeetCode 刷题工具", version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// 初始化工作区
    Init(init::InitArgs),
    /// 认证管理
    Auth {
        #[command(subcommand)]
        command: auth::AuthCommands,
    },
    /// 拉取题目，生成代码模板
    Pick(pick::PickArgs),
    /// 显示题目详情
    Info(info::InfoArgs),
    /// 在浏览器中打开题目
    Open(open::OpenArgs),
    /// 用编辑器打开解题文件
    Edit(open::EditArgs),
    /// 测试解题代码
    Test(test_cmd::TestArgs),
    /// 提交解题代码
    Submit(submit::SubmitArgs),

    // ---- 题单操作（顶级命令）----
    /// 创建新题单
    Create(list::CreateArgs),
    /// 删除题单
    Delete(list::DeleteArgs),
    /// 查看题单内容
    Show(list::ShowArgs),
    /// 导入题单（从 URL 或文件）
    Import(list::ImportArgs),
    /// 拉取力扣官方题单（hot100, top-interview-150 等）
    Pull(pull::PullArgs),
    /// 向题单添加题目
    Add(list::AddArgs),
    /// 从题单移除题目
    Remove(list::RemoveArgs),
    /// 设置当前活跃题单
    Use(list::UseArgs),
    /// 列出所有题单
    Ls,

    /// 切换到题单中下一题
    Next(nav::NextArgs),
    /// 切换到题单中上一题
    Prev(nav::PrevArgs),
    /// 跳转到题单中指定题目
    Goto(nav::GotoArgs),

    /// 显示当前题目信息和题单进度
    Now,

    /// 查看当前题目的代码 / 题目描述 / 测试用例
    Cat(open::CatArgs),

    /// 用 vim 打开当前题目的解题文件开始写代码
    Do(open::DoArgs),

    /// 在浏览器中打开题解页
    Solution(open::SolutionArgs),

    /// 缓存管理
    Cache {
        #[command(subcommand)]
        command: cache::CacheCommands,
    },
}

pub async fn run() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init(args) => init::run(args).await,
        Commands::Auth { command } => auth::run(command).await,
        Commands::Pick(args) => pick::run(args).await,
        Commands::Info(args) => info::run(args).await,
        Commands::Open(args) => open::run_open(args).await,
        Commands::Edit(args) => open::run_edit(args).await,
        Commands::Test(args) => test_cmd::run(args).await,
        Commands::Submit(args) => submit::run(args).await,
        Commands::Create(args) => list::run_create(args).await,
        Commands::Delete(args) => list::run_delete(args).await,
        Commands::Show(args) => list::run_show(args).await,
        Commands::Import(args) => list::run_import(args).await,
        Commands::Pull(args) => pull::run(args).await,
        Commands::Add(args) => list::run_add(args).await,
        Commands::Remove(args) => list::run_remove(args).await,
        Commands::Use(args) => list::run_use(args).await,
        Commands::Ls => list::run_ls().await,
        Commands::Next(args) => nav::run_next(args).await,
        Commands::Prev(args) => nav::run_prev(args).await,
        Commands::Goto(args) => nav::run_goto(args).await,
        Commands::Now => nav::run_now().await,
        Commands::Cat(args) => open::run_cat(args).await,
        Commands::Do(args) => open::run_do(args).await,
        Commands::Solution(args) => open::run_solution(args).await,
        Commands::Cache { command } => cache::run(command).await,
    }
}
