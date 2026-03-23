use anyhow::{Context, Result};
use regex::Regex;

use super::{ProblemEntry, ProblemList, Section};
use crate::config::Config;

/// 导入题单
pub async fn import(
    source: &str,
    name: Option<String>,
    format: &str,
    config: &Config,
) -> Result<ProblemList> {
    match format {
        "url" => import_from_url(source, name, config).await,
        "yaml" => import_from_yaml(source, name),
        "json" => import_from_json(source, name),
        _ => anyhow::bail!("不支持的格式: {}", format),
    }
}

/// 从 LeetCode 讨论帖 URL 导入题单
async fn import_from_url(
    url: &str,
    name: Option<String>,
    _config: &Config,
) -> Result<ProblemList> {
    println!("正在获取页面内容...");

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()?;

    let resp = client.get(url).send().await?.text().await?;

    // 提取题目链接: /problems/{slug}/
    let problem_re = Regex::new(r"/problems/([a-z0-9\-]+)/?")?;
    // 提取标题（用于 Section 分隔）
    let heading_re = Regex::new(r"(?:<h[23][^>]*>|#{2,3}\s+)(.+?)(?:</h[23]>|\s*$)")?;

    let cache = crate::cache::Cache::load().unwrap_or_default();

    let mut sections: Vec<Section> = Vec::new();
    let mut current_section_name = "默认分组".to_string();
    let mut current_problems: Vec<ProblemEntry> = Vec::new();
    let mut seen_slugs = std::collections::HashSet::new();

    for line in resp.lines() {
        // 检查是否是标题行
        if let Some(cap) = heading_re.captures(line) {
            let heading = cap[1].trim().to_string();
            // 清理 HTML 标签
            let heading = Regex::new(r"<[^>]+>")
                .unwrap()
                .replace_all(&heading, "")
                .to_string();

            if !heading.is_empty() && !current_problems.is_empty() {
                sections.push(Section {
                    name: current_section_name.clone(),
                    problems: std::mem::take(&mut current_problems),
                });
            }
            if !heading.is_empty() {
                current_section_name = heading;
            }
        }

        // 提取题目链接
        for cap in problem_re.captures_iter(line) {
            let slug = cap[1].to_string();
            // 过滤非题目的链接
            if slug == "all" || slug == "tag" || slug == "discuss" || slug.is_empty() {
                continue;
            }
            if !seen_slugs.insert(slug.clone()) {
                continue;
            }

            // 尝试从缓存中获取题目信息
            let entry = if let Some(id) = cache.get_id_by_slug(&slug) {
                cache.get_entry_by_id(&id).unwrap_or_else(|| ProblemEntry {
                    frontend_id: id,
                    title_slug: slug.clone(),
                    title: slug.clone(),
                    difficulty: String::new(),
                    rating: 0,
                    note: String::new(),
                })
            } else {
                ProblemEntry {
                    frontend_id: String::new(),
                    title_slug: slug.clone(),
                    title: slug.clone(),
                    difficulty: String::new(),
                    rating: 0,
                    note: String::new(),
                }
            };

            current_problems.push(entry);
        }
    }

    // 最后一个 section
    if !current_problems.is_empty() {
        sections.push(Section {
            name: current_section_name,
            problems: current_problems,
        });
    }

    if sections.is_empty() {
        anyhow::bail!("未从页面中提取到任何题目");
    }

    let total: usize = sections.iter().map(|s| s.problems.len()).sum();
    let list_name = name.unwrap_or_else(|| {
        // 从 URL 提取名称
        url.split('/')
            .filter(|s| !s.is_empty())
            .last()
            .unwrap_or("imported")
            .to_string()
    });

    println!("提取到 {} 个分组，共 {} 题", sections.len(), total);

    Ok(ProblemList {
        name: list_name,
        description: format!("从 {} 导入", url),
        source: "import".into(),
        source_url: Some(url.to_string()),
        created_at: chrono::Utc::now(),
        sections,
    })
}

/// 从 YAML 文件导入
fn import_from_yaml(path: &str, name: Option<String>) -> Result<ProblemList> {
    let content = std::fs::read_to_string(path)
        .context(format!("读取文件失败: {}", path))?;
    let mut list: ProblemList = serde_yaml::from_str(&content)?;
    if let Some(n) = name {
        list.name = n;
    }
    Ok(list)
}

/// 从 JSON 文件导入
fn import_from_json(path: &str, name: Option<String>) -> Result<ProblemList> {
    let content = std::fs::read_to_string(path)
        .context(format!("读取文件失败: {}", path))?;
    let mut list: ProblemList = serde_json::from_str(&content)?;
    if let Some(n) = name {
        list.name = n;
    }
    Ok(list)
}
