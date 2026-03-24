use anyhow::Result;
use clap::Subcommand;
use colored::Colorize;

use crate::leetcode::Credential;

#[derive(Subcommand)]
pub enum AuthCommands {
    /// 登录 LeetCode（默认自动从浏览器提取 cookie）
    Login {
        /// 手动指定 LEETCODE_SESSION cookie
        #[arg(long)]
        session: Option<String>,
        /// 手动指定 csrftoken cookie
        #[arg(long)]
        csrf: Option<String>,
        /// 手动输入 cookie（不从浏览器提取）
        #[arg(long)]
        manual: bool,
    },
    /// 清除已存储的凭证
    Logout,
    /// 显示当前登录用户
    Whoami,
}

pub async fn run(cmd: AuthCommands) -> Result<()> {
    match cmd {
        AuthCommands::Login {
            session,
            csrf,
            manual,
        } => {
            let cred = if let (Some(s), Some(c)) = (session, csrf) {
                // 直接通过 flag 提供
                Credential {
                    all_cookies: format!("LEETCODE_SESSION={}; csrftoken={}", s, c),
                    session: s,
                    csrftoken: c,
                }
            } else if manual {
                // 手动输入
                println!("请提供 LeetCode cookie：");
                println!("  1. 在浏览器中登录 LeetCode");
                println!("  2. 打开开发者工具 → Application → Cookies");
                println!("  3. 复制 LEETCODE_SESSION 和 csrftoken 的值");
                println!();

                let session: String = dialoguer::Input::new()
                    .with_prompt("LEETCODE_SESSION")
                    .interact_text()?;
                let csrf: String = dialoguer::Input::new()
                    .with_prompt("csrftoken")
                    .interact_text()?;
                Credential {
                    all_cookies: format!("LEETCODE_SESSION={}; csrftoken={}", session, csrf),
                    session,
                    csrftoken: csrf,
                }
            } else {
                // 默认：自动从浏览器提取
                let config = crate::config::Config::load_project().unwrap_or_default();
                println!("正在从浏览器提取 LeetCode cookie...");
                match Credential::from_browser(&config.leetcode.site) {
                    Ok(cred) => {
                        println!("{}", "✓ 已从浏览器提取到 cookie".green());
                        cred
                    }
                    Err(e) => {
                        println!("{}", format!("⚠ 浏览器提取失败: {}", e).yellow());
                        println!("回退到手动输入模式...\n");
                        let session: String = dialoguer::Input::new()
                            .with_prompt("LEETCODE_SESSION")
                            .interact_text()?;
                        let csrf: String = dialoguer::Input::new()
                            .with_prompt("csrftoken")
                            .interact_text()?;
                        Credential {
                            all_cookies: format!("LEETCODE_SESSION={}; csrftoken={}", session, csrf),
                            session,
                            csrftoken: csrf,
                        }
                    }
                }
            };

            cred.save()?;
            println!("{}", "✓ 凭证已保存".green().bold());

            // 验证凭证
            let config = crate::config::Config::load_project().unwrap_or_default();
            let client = crate::leetcode::Client::new(&config)?;
            match client.get_user_status().await {
                Ok(status) => {
                    println!("  当前用户: {}", status.username.cyan());
                }
                Err(e) => {
                    println!("{}", format!("  ⚠ 凭证验证失败: {}", e).yellow());
                }
            }
            Ok(())
        }
        AuthCommands::Logout => {
            let path = crate::config::auth_file()?;
            if path.exists() {
                std::fs::remove_file(&path)?;
            }
            println!("{}", "✓ 凭证已清除".green().bold());
            Ok(())
        }
        AuthCommands::Whoami => {
            let config = crate::config::Config::load_project().unwrap_or_default();
            let client = crate::leetcode::Client::new(&config)?;
            let status = client.get_user_status().await?;
            println!("用户: {}", status.username.cyan().bold());
            if let Some(real_name) = &status.real_name {
                if !real_name.is_empty() {
                    println!("姓名: {}", real_name);
                }
            }
            Ok(())
        }
    }
}
