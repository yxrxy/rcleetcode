use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionData {
    #[serde(rename = "questionId")]
    pub question_id: String,
    #[serde(rename = "questionFrontendId")]
    pub question_frontend_id: String,
    #[serde(rename = "titleSlug")]
    pub title_slug: String,
    pub title: String,
    #[serde(rename = "translatedTitle")]
    pub translated_title: Option<String>,
    pub difficulty: String,
    pub content: Option<String>,
    #[serde(rename = "translatedContent")]
    pub translated_content: Option<String>,
    #[serde(rename = "isPaidOnly")]
    pub is_paid_only: bool,
    #[serde(rename = "topicTags", default)]
    pub topic_tags: Vec<TopicTag>,
    #[serde(rename = "codeSnippets", default)]
    pub code_snippets: Vec<CodeSnippet>,
    #[serde(rename = "sampleTestCase", default)]
    pub sample_test_case: Option<String>,
    #[serde(rename = "exampleTestcases", default)]
    pub example_testcases: Option<String>,
    #[serde(rename = "metaData", default)]
    pub meta_data: Option<String>,
    #[serde(default)]
    pub hints: Vec<String>,
    #[serde(default)]
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TopicTag {
    pub name: String,
    pub slug: String,
    #[serde(alias = "translatedName", alias = "nameTranslated")]
    pub translated_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeSnippet {
    pub lang: String,
    #[serde(rename = "langSlug")]
    pub lang_slug: String,
    pub code: String,
}

/// 题目列表中的简要信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuestionSummary {
    #[serde(alias = "questionFrontendId", alias = "frontendQuestionId")]
    pub question_frontend_id: String,
    pub title: String,
    #[serde(alias = "titleSlug")]
    pub title_slug: String,
    #[serde(alias = "translatedTitle", alias = "titleCn")]
    pub translated_title: Option<String>,
    pub difficulty: String,
    #[serde(alias = "topicTags", default)]
    pub topic_tags: Vec<TopicTag>,
    pub status: Option<String>,
    #[serde(alias = "isPaidOnly", alias = "paidOnly")]
    pub is_paid_only: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserStatus {
    pub username: String,
    #[serde(rename = "realName")]
    pub real_name: Option<String>,
    #[serde(rename = "isSignedIn")]
    pub is_signed_in: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RunResult {
    pub status_code: i32,
    #[serde(default)]
    pub status_msg: String,
    pub total_correct: Option<i32>,
    pub total_testcases: Option<i32>,
    pub status_runtime: Option<String>,
    pub status_memory: Option<String>,
    pub code_output: Option<String>,
    pub expected_output: Option<String>,
    pub last_testcase: Option<String>,
    pub compile_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SubmitResult {
    pub status_code: i32,
    #[serde(default)]
    pub status_msg: String,
    pub total_correct: Option<i32>,
    pub total_testcases: Option<i32>,
    pub status_runtime: Option<String>,
    pub status_memory: Option<String>,
    pub runtime_percentile: Option<f64>,
    pub memory_percentile: Option<f64>,
    pub code_output: Option<String>,
    pub expected_output: Option<String>,
    pub last_testcase: Option<String>,
    pub compile_error: Option<String>,
}

/// 题解文章
pub struct SolutionArticle {
    pub title: String,
    pub content: String,
    pub author: String,
    pub is_official: bool,
}

/// 拉取到的学习计划数据（转换后）
pub struct StudyPlanData {
    pub description: String,
    pub sections: Vec<crate::problemlist::Section>,
}

/// 将 lang 名称映射到 LeetCode API 使用的 lang_slug
pub fn lang_to_slug(lang: &str) -> &str {
    match lang {
        "cpp" | "c++" => "cpp",
        "go" | "golang" => "golang",
        "python" | "python3" => "python3",
        "java" => "java",
        "rust" => "rust",
        "javascript" | "js" => "javascript",
        "typescript" | "ts" => "typescript",
        "c" => "c",
        "csharp" | "c#" => "csharp",
        _ => lang,
    }
}
