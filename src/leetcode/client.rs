use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, COOKIE, REFERER};
use serde_json::{json, Value};
use std::time::Duration;

use super::credential::Credential;
use super::graphql;
use super::models::*;
use crate::config::Config;

pub struct Client {
    http: reqwest::Client,
    base_url: String,
    graphql_url: String,
    is_cn: bool,
}

impl Client {
    pub fn new(config: &Config) -> Result<Self> {
        let credential = Credential::load()?;
        let base_url = config.leetcode_base_url().to_string();
        let graphql_url = config.graphql_url();

        let mut headers = HeaderMap::new();
        headers.insert(
            COOKIE,
            HeaderValue::from_str(&format!(
                "LEETCODE_SESSION={}; csrftoken={}",
                credential.session, credential.csrftoken
            ))?,
        );
        headers.insert(
            "x-csrftoken",
            HeaderValue::from_str(&credential.csrftoken)?,
        );
        headers.insert(REFERER, HeaderValue::from_str(&base_url)?);

        let http = reqwest::Client::builder()
            .default_headers(headers)
            .timeout(Duration::from_secs(30))
            .build()?;

        let is_cn = config.leetcode.site != "us";

        Ok(Self {
            http,
            base_url,
            graphql_url,
            is_cn,
        })
    }

    /// 发送 GraphQL 查询
    async fn graphql(&self, query: &str, variables: Value) -> Result<Value> {
        let body = json!({
            "query": query,
            "variables": variables,
        });

        let resp = self
            .http
            .post(&self.graphql_url)
            .json(&body)
            .send()
            .await
            .context("GraphQL 请求失败")?;

        if !resp.status().is_success() {
            anyhow::bail!("HTTP {}: {}", resp.status(), resp.text().await?);
        }

        let data: Value = resp.json().await?;

        if let Some(errors) = data.get("errors") {
            anyhow::bail!("GraphQL 错误: {}", errors);
        }

        Ok(data["data"].clone())
    }

    /// 获取用户状态
    pub async fn get_user_status(&self) -> Result<UserStatus> {
        let data = self
            .graphql(graphql::USER_STATUS_QUERY, json!({}))
            .await?;
        let status: UserStatus = serde_json::from_value(data["userStatus"].clone())?;
        if !status.is_signed_in {
            anyhow::bail!("未登录，请检查凭证");
        }
        Ok(status)
    }

    /// 获取所有题目列表
    pub async fn get_all_questions(&self) -> Result<Vec<QuestionSummary>> {
        let mut all = Vec::new();
        let mut skip = 0;
        let limit = 100;

        loop {
            let query = if self.is_cn {
                graphql::PROBLEMSET_QUERY_CN
            } else {
                graphql::PROBLEMSET_QUERY_US
            };
            let data = self
                .graphql(
                    query,
                    json!({
                        "categorySlug": "",
                        "limit": limit,
                        "skip": skip,
                        "filters": {}
                    }),
                )
                .await?;

            let list = &data["problemsetQuestionList"];
            let total = list["total"].as_i64().unwrap_or(0);
            let questions: Vec<QuestionSummary> =
                serde_json::from_value(list["questions"].clone())?;

            let count = questions.len();
            all.extend(questions);

            skip += limit;
            if skip >= total as i32 || count == 0 {
                break;
            }
        }

        Ok(all)
    }

    /// 获取单题详情
    pub async fn get_question_detail(&self, slug: &str) -> Result<QuestionData> {
        let data = self
            .graphql(
                graphql::QUESTION_DETAIL_QUERY,
                json!({ "titleSlug": slug }),
            )
            .await?;
        let question: QuestionData = serde_json::from_value(data["question"].clone())
            .context(format!("解析题目 {} 失败", slug))?;
        Ok(question)
    }

    /// 获取每日一题的 slug
    /// 获取题解列表
    pub async fn get_solutions(&self, slug: &str, count: i32) -> Result<Vec<SolutionArticle>> {
        if self.is_cn {
            let data = self
                .graphql(
                    graphql::SOLUTION_ARTICLES_QUERY_CN,
                    json!({
                        "questionSlug": slug,
                        "first": count,
                        "skip": 0,
                        "orderBy": "DEFAULT"
                    }),
                )
                .await?;

            let edges = data["questionSolutionArticles"]["edges"]
                .as_array()
                .context("获取题解失败")?;

            let articles: Vec<SolutionArticle> = edges
                .iter()
                .filter_map(|e| {
                    let node = &e["node"];
                    Some(SolutionArticle {
                        title: node["title"].as_str()?.to_string(),
                        content: node["content"].as_str().unwrap_or("").to_string(),
                        author: node["author"]["username"].as_str().unwrap_or("").to_string(),
                        is_official: node["byLeetcode"].as_bool().unwrap_or(false),
                    })
                })
                .collect();

            Ok(articles)
        } else {
            let data = self
                .graphql(
                    graphql::SOLUTION_ARTICLES_QUERY_US,
                    json!({
                        "questionSlug": slug,
                        "first": count,
                        "skip": 0,
                        "orderBy": "most_votes"
                    }),
                )
                .await?;

            let solutions = data["questionSolutions"]["solutions"]
                .as_array()
                .context("获取题解失败")?;

            let articles: Vec<SolutionArticle> = solutions
                .iter()
                .filter_map(|s| {
                    Some(SolutionArticle {
                        title: s["title"].as_str()?.to_string(),
                        content: s["content"].as_str().unwrap_or("").to_string(),
                        author: s["post"]["author"]["username"].as_str().unwrap_or("").to_string(),
                        is_official: false,
                    })
                })
                .collect();

            Ok(articles)
        }
    }

    pub async fn get_daily_question(&self) -> Result<String> {
        let data = self
            .graphql(graphql::DAILY_QUESTION_QUERY, json!({}))
            .await?;
        let slug = data["todayRecord"][0]["question"]["titleSlug"]
            .as_str()
            .context("获取每日一题失败")?
            .to_string();
        Ok(slug)
    }

    /// 获取学习计划（studyplan）
    pub async fn get_study_plan(&self, slug: &str) -> Result<StudyPlanData> {
        let data = self
            .graphql(graphql::STUDY_PLAN_QUERY, json!({ "slug": slug }))
            .await?;

        let detail = &data["studyPlanV2Detail"];
        if detail.is_null() {
            anyhow::bail!("未找到学习计划: {}", slug);
        }

        let description = detail["description"]
            .as_str()
            .unwrap_or("")
            .to_string();

        let sub_groups = detail["planSubGroups"]
            .as_array()
            .context("解析学习计划分组失败")?;

        let mut sections = Vec::new();
        for group in sub_groups {
            let section_name = group["name"].as_str().unwrap_or("未命名").to_string();
            let questions = group["questions"]
                .as_array()
                .map(|qs| {
                    qs.iter()
                        .filter_map(|q| {
                            Some(crate::problemlist::ProblemEntry {
                                frontend_id: q["questionFrontendId"]
                                    .as_str()?
                                    .to_string(),
                                title_slug: q["titleSlug"].as_str()?.to_string(),
                                title: q["translatedTitle"]
                                    .as_str()
                                    .or(q["title"].as_str())?
                                    .to_string(),
                                difficulty: q["difficulty"]
                                    .as_str()
                                    .unwrap_or("")
                                    .to_string(),
                                rating: 0,
                                note: String::new(),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();

            sections.push(crate::problemlist::Section {
                name: section_name,
                problems: questions,
            });
        }

        Ok(StudyPlanData {
            description,
            sections,
        })
    }

    /// 运行代码测试
    pub async fn run_code(
        &self,
        question: &QuestionData,
        lang: &str,
        code: &str,
        testcases: &str,
    ) -> Result<RunResult> {
        let lang_slug = lang_to_slug(lang);
        let url = format!(
            "{}/problems/{}/interpret_solution/",
            self.base_url, question.title_slug
        );

        let body = json!({
            "lang": lang_slug,
            "question_id": question.question_id,
            "typed_code": code,
            "data_input": testcases,
        });

        let resp = self.http.post(&url).json(&body).send().await?;
        let data: Value = resp.json().await?;
        let interpret_id = data["interpret_id"]
            .as_str()
            .context("未获取到 interpret_id")?;

        // 轮询结果
        self.poll_result(&format!(
            "{}/submissions/detail/{}/check/",
            self.base_url, interpret_id
        ))
        .await
    }

    /// 提交代码
    pub async fn submit_code(
        &self,
        question: &QuestionData,
        lang: &str,
        code: &str,
    ) -> Result<SubmitResult> {
        let lang_slug = lang_to_slug(lang);
        let url = format!(
            "{}/problems/{}/submit/",
            self.base_url, question.title_slug
        );

        let body = json!({
            "lang": lang_slug,
            "question_id": question.question_id,
            "typed_code": code,
        });

        let resp = self.http.post(&url).json(&body).send().await?;
        let data: Value = resp.json().await?;
        let submission_id = data["submission_id"]
            .as_u64()
            .context("未获取到 submission_id")?;

        // 轮询结果
        let result: Value = self
            .poll_submission(&format!(
                "{}/submissions/detail/{}/check/",
                self.base_url, submission_id
            ))
            .await?;

        let submit_result: SubmitResult = serde_json::from_value(result)?;
        Ok(submit_result)
    }

    /// 轮询测试结果
    async fn poll_result(&self, url: &str) -> Result<RunResult> {
        for _ in 0..30 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let resp = self.http.get(url).send().await?;
            let data: Value = resp.json().await?;

            if data["state"] == "SUCCESS" {
                let result: RunResult = serde_json::from_value(data)?;
                return Ok(result);
            }
            if data["state"] == "FAILURE" {
                anyhow::bail!("运行失败: {}", data);
            }
        }
        anyhow::bail!("等待结果超时")
    }

    /// 轮询提交结果
    async fn poll_submission(&self, url: &str) -> Result<Value> {
        for _ in 0..30 {
            tokio::time::sleep(Duration::from_secs(1)).await;
            let resp = self.http.get(url).send().await?;
            let data: Value = resp.json().await?;

            if data["state"] == "SUCCESS" {
                return Ok(data);
            }
            if data["state"] == "FAILURE" {
                anyhow::bail!("提交失败: {}", data);
            }
        }
        anyhow::bail!("等待结果超时")
    }
}
