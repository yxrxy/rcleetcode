mod cpp;
mod go;

use anyhow::Result;
use regex::Regex;
use std::path::Path;

use crate::leetcode::QuestionData;

/// 为题目生成解题文件
pub fn generate(question: &QuestionData, lang: &str, dir: &Path, _config: &crate::config::Config) -> Result<()> {
    // 生成解题代码文件
    let code = generate_solution(question, lang);
    let filename = solution_filename(lang);
    std::fs::write(dir.join(&filename), code)?;

    // 生成测试用例文件
    let testcases = question
        .example_testcases
        .as_deref()
        .or(question.sample_test_case.as_deref())
        .unwrap_or("");
    std::fs::write(dir.join("testcases.txt"), testcases)?;

    // 生成题目描述文件
    let content = question
        .translated_content
        .as_deref()
        .or(question.content.as_deref())
        .unwrap_or("");
    let md = html_to_clean_md(content);
    let title = question
        .translated_title
        .as_deref()
        .unwrap_or(&question.title);
    let question_md = format!(
        "# {}. {}\n\n难度: {}\n\n{}\n",
        question.question_frontend_id, title, question.difficulty, md
    );
    std::fs::write(dir.join("question.md"), question_md)?;

    Ok(())
}

/// 生成解题代码
fn generate_solution(question: &QuestionData, lang: &str) -> String {
    // 优先使用 LeetCode 提供的代码模板
    let slug = crate::leetcode::lang_to_slug(lang);
    if let Some(snippet) = question
        .code_snippets
        .iter()
        .find(|s| s.lang_slug == slug)
    {
        return match lang {
            "cpp" | "c++" => cpp::wrap_solution(&snippet.code),
            "go" | "golang" => go::wrap_solution(&snippet.code),
            _ => snippet.code.clone(),
        };
    }

    format!("// TODO: 未找到 {} 的代码模板\n", lang)
}

/// 解题文件名
pub fn solution_filename(lang: &str) -> String {
    match lang {
        "cpp" | "c++" => "solution.cpp".into(),
        "go" | "golang" => "solution.go".into(),
        "python" | "python3" => "solution.py".into(),
        "java" => "Solution.java".into(),
        "rust" => "solution.rs".into(),
        "javascript" | "js" => "solution.js".into(),
        "typescript" | "ts" => "solution.ts".into(),
        _ => format!("solution.{}", lang),
    }
}

/// HTML 转干净的 Markdown
pub fn html_to_clean_md(html: &str) -> String {
    let md = htmd::convert(html).unwrap_or_else(|_| html.to_string());
    clean_md(&md)
}

/// 清理题解 Markdown（力扣题解是 markdown 混少量 HTML，不做 HTML→MD 转换）
pub fn clean_solution_md(md: &str) -> String {
    let mut s = md.to_string();

    // 移除 HTML 标签（保留内容）
    let tag_re = Regex::new(r"</?(?:p|br|div|span|strong|em|ul|ol|li|h[1-6]|blockquote|pre|code|img|a)[^>]*>").unwrap();
    s = tag_re.replace_all(&s, "").to_string();

    // 移除视频引用
    let video_re = Regex::new(r"!\[[^\]]*\.mp4\]\([^)]+\)").unwrap();
    s = video_re.replace_all(&s, "").to_string();
    let img_re = Regex::new(r"!\[[^\]]*\]\([0-9a-f\-]{36}\)").unwrap();
    s = img_re.replace_all(&s, "").to_string();

    // 代码块标记: ```C++ [sol1-C++] → ```cpp
    let code_tag_re = Regex::new(r"```(\w+)\s*\[sol\d+-[^\]]*\]").unwrap();
    s = code_tag_re.replace_all(&s, "```$1").to_string();

    // LaTeX: $O(n)$ → O(n)
    let inline_math_re = Regex::new(r"\$([^$]+)\$").unwrap();
    s = inline_math_re.replace_all(&s, "$1").to_string();

    // 转义清理
    s = s.replace("\\[", "[").replace("\\]", "]");
    s = s.replace("\\*", "*").replace("\\_", "_");

    // 清理多余空行
    let multi_newline_re = Regex::new(r"\n{3,}").unwrap();
    s = multi_newline_re.replace_all(&s, "\n\n").to_string();

    s.trim().to_string()
}

/// 清理 Markdown 中的渲染问题（用于 question.md 等从 HTML 转换来的内容）
pub fn clean_md(md: &str) -> String {
    let mut s = md.to_string();

    // htmd 过度转义: \[ \] \* \_ 等
    s = s.replace("\\[", "[").replace("\\]", "]");
    s = s.replace("\\*", "*").replace("\\_", "_");

    // 移除视频/无法渲染的图片（UUID 格式的本地资源）
    let video_re = Regex::new(r"!\[[^\]]*\.mp4\]\([^)]+\)").unwrap();
    s = video_re.replace_all(&s, "").to_string();
    let img_re = Regex::new(r"!\[[^\]]*\]\([0-9a-f\-]{36}\)").unwrap();
    s = img_re.replace_all(&s, "").to_string();

    // 清理 LeetCode 题解中的代码块标记: ```C++ [sol1-C++] → ```cpp
    let code_tag_re = Regex::new(r"```(\w+)\s*\[sol\d+-[^\]]*\]").unwrap();
    s = code_tag_re.replace_all(&s, "```$1").to_string();

    // LaTeX: $x$ → x（termimad 不支持 LaTeX）
    let inline_math_re = Regex::new(r"\$([^$]+)\$").unwrap();
    s = inline_math_re.replace_all(&s, "$1").to_string();

    // 清理多余空行（超过 2 个连续空行合并为 2 个）
    let multi_newline_re = Regex::new(r"\n{3,}").unwrap();
    s = multi_newline_re.replace_all(&s, "\n\n").to_string();

    s.trim().to_string()
}
