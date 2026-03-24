use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Credential {
    pub session: String,
    pub csrftoken: String,
    /// 所有 cookie 拼接成的完整字符串，用于绕过 Cloudflare
    #[serde(default)]
    pub all_cookies: String,
}

impl Credential {
    /// 加载凭证：优先环境变量 → 配置文件 → 浏览器
    pub fn load() -> Result<Self> {
        if let (Ok(session), Ok(csrf)) = (
            std::env::var("LEETCODE_SESSION"),
            std::env::var("LEETCODE_CSRFTOKEN"),
        ) {
            return Ok(Self {
                all_cookies: format!("LEETCODE_SESSION={}; csrftoken={}", session, csrf),
                session,
                csrftoken: csrf,
            });
        }

        let path = crate::config::auth_file()?;
        if path.exists() {
            let content = std::fs::read_to_string(&path)?;
            let cred: Credential = serde_yaml::from_str(&content)?;
            return Ok(cred);
        }

        anyhow::bail!("未找到凭证，请先运行 `rcl auth login`")
    }

    pub fn save(&self) -> Result<()> {
        let path = crate::config::auth_file()?;
        let content = serde_yaml::to_string(self)?;
        std::fs::write(&path, content)?;
        Ok(())
    }

    /// 从浏览器自动提取所有 LeetCode cookie
    pub fn from_browser(site: &str) -> Result<Self> {
        let domain = match site {
            "us" => "leetcode.com",
            _ => "leetcode.cn",
        };

        let domains = vec![domain.to_string()];
        let cookies = rookie::load(Some(domains))
            .map_err(|e| anyhow::anyhow!("从浏览器提取 cookie 失败: {}", e))?;

        let mut session = None;
        let mut csrftoken = None;

        // 把所有 cookie 拼起来
        let all_cookies: String = cookies
            .iter()
            .map(|c| format!("{}={}", c.name, c.value))
            .collect::<Vec<_>>()
            .join("; ");

        for cookie in &cookies {
            match cookie.name.as_str() {
                "LEETCODE_SESSION" => session = Some(cookie.value.clone()),
                "csrftoken" => csrftoken = Some(cookie.value.clone()),
                _ => {}
            }
        }

        let session = session.context(
            "未找到 LEETCODE_SESSION cookie，请确认已在浏览器中登录 LeetCode",
        )?;
        let csrftoken = csrftoken.context(
            "未找到 csrftoken cookie，请确认已在浏览器中登录 LeetCode",
        )?;

        Ok(Self {
            session,
            csrftoken,
            all_cookies,
        })
    }

    /// 获取完整的 cookie 字符串
    pub fn cookie_string(&self) -> String {
        if !self.all_cookies.is_empty() {
            self.all_cookies.clone()
        } else {
            format!("LEETCODE_SESSION={}; csrftoken={}", self.session, self.csrftoken)
        }
    }
}
