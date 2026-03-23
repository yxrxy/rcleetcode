use anyhow::Result;
use clap::Args;
use colored::Colorize;
use dialoguer::Select;
use std::path::PathBuf;

use crate::config::{self, Config, CodeConfig, EditorConfig, LeetCodeConfig};

#[derive(Args)]
pub struct InitArgs {
    /// 站点：cn 或 us
    #[arg(short = 't', long)]
    pub site: Option<String>,
    /// 默认编程语言
    #[arg(short, long)]
    pub lang: Option<String>,
    /// 强制重新初始化
    #[arg(long)]
    pub force: bool,
}

const LANG_OPTIONS: &[&str] = &["cpp", "go", "python3", "java", "rust", "javascript", "typescript"];
const SITE_OPTIONS: &[&str] = &["cn", "us"];

pub async fn run(args: InitArgs) -> Result<()> {
    let root = PathBuf::from(".");
    let config_path = root.join("rcleetcode.yaml");

    if config_path.exists() && !args.force {
        anyhow::bail!(
            "当前目录已存在 rcleetcode.yaml，使用 --force 强制重新初始化"
        );
    }

    // 选择站点
    let site = if let Some(s) = args.site {
        s
    } else {
        let idx = Select::new()
            .with_prompt("选择 LeetCode 站点")
            .items(SITE_OPTIONS)
            .default(0)
            .interact()?;
        SITE_OPTIONS[idx].to_string()
    };

    // 选择语言
    let lang = if let Some(l) = args.lang {
        l
    } else {
        let idx = Select::new()
            .with_prompt("选择默认编程语言")
            .items(LANG_OPTIONS)
            .default(0)
            .interact()?;
        LANG_OPTIONS[idx].to_string()
    };

    let config = Config {
        author: String::new(),
        language: "zh".into(),
        leetcode: LeetCodeConfig { site },
        code: CodeConfig {
            lang,
            out_dir: "{{lang}}".into(),
        },
        editor: EditorConfig {
            command: String::new(),
        },
    };

    config.save(&config_path)?;

    // 创建 lists 目录
    let lists_dir = config::lists_dir(&root);
    std::fs::create_dir_all(&lists_dir)?;

    println!("{}", "✓ 工作区初始化完成！".green().bold());
    println!("  配置文件: rcleetcode.yaml");
    println!("  题单目录: lists/");
    println!();
    println!("下一步:");
    println!("  1. 运行 {} 设置认证", "rcl auth login".cyan());
    println!("  2. 运行 {} 刷新题目缓存", "rcl cache update".cyan());
    println!("  3. 运行 {} 拉取官方题单", "rcl pull hot100".cyan());
    println!("  4. 运行 {} 开始刷题", "rcl pick <题号>".cyan());

    Ok(())
}
