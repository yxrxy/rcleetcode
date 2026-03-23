/// 获取单题详情
pub const QUESTION_DETAIL_QUERY: &str = r#"
query questionData($titleSlug: String!) {
    question(titleSlug: $titleSlug) {
        questionId
        questionFrontendId
        title
        titleSlug
        translatedTitle
        translatedContent
        content
        difficulty
        topicTags { name slug translatedName }
        codeSnippets { lang langSlug code }
        sampleTestCase
        exampleTestcases
        metaData
        hints
        status
        isPaidOnly
    }
}
"#;

/// 获取题目列表（力扣 CN）
pub const PROBLEMSET_QUERY_CN: &str = r#"
query problemsetQuestionList($categorySlug: String, $limit: Int, $skip: Int, $filters: QuestionListFilterInput) {
    problemsetQuestionList(categorySlug: $categorySlug limit: $limit skip: $skip filters: $filters) {
        total
        questions {
            frontendQuestionId
            title
            titleSlug
            titleCn
            difficulty
            topicTags { name slug nameTranslated }
            status
            paidOnly
        }
    }
}
"#;

/// 获取题目列表（LeetCode US）
pub const PROBLEMSET_QUERY_US: &str = r#"
query problemsetQuestionList($categorySlug: String, $limit: Int, $skip: Int, $filters: QuestionListFilterInput) {
    problemsetQuestionList: questionList(categorySlug: $categorySlug limit: $limit skip: $skip filters: $filters) {
        total: totalNum
        questions: data {
            questionFrontendId
            title
            titleSlug
            translatedTitle
            difficulty
            topicTags { name slug translatedName }
            status
            isPaidOnly
        }
    }
}
"#;

/// 每日一题
pub const DAILY_QUESTION_QUERY: &str = r#"
query questionOfToday {
    todayRecord {
        date
        question {
            titleSlug
            questionFrontendId
        }
    }
}
"#;

/// 获取用户状态
pub const USER_STATUS_QUERY: &str = r#"
query globalData {
    userStatus {
        username
        realName
        isSignedIn
    }
}
"#;

/// 获取题解列表（力扣 CN）
pub const SOLUTION_ARTICLES_QUERY_CN: &str = r#"
query questionSolutionArticles($questionSlug: String!, $first: Int, $skip: Int, $orderBy: SolutionArticleOrderBy) {
    questionSolutionArticles(questionSlug: $questionSlug first: $first skip: $skip orderBy: $orderBy) {
        totalNum
        edges {
            node {
                title
                slug
                summary
                content
                author {
                    username
                }
                byLeetcode
            }
        }
    }
}
"#;

/// 获取题解列表（LeetCode US）
pub const SOLUTION_ARTICLES_QUERY_US: &str = r#"
query communitySolutions($questionSlug: String!, $first: Int, $skip: Int, $orderBy: TopicSortingOption) {
    questionSolutions(questionSlug: $questionSlug first: $first skip: $skip orderBy: $orderBy) {
        totalNum
        solutions {
            title
            content
            post {
                author {
                    username
                }
            }
        }
    }
}
"#;

/// 获取学习计划详情（studyplan）
pub const STUDY_PLAN_QUERY: &str = r#"
query studyPlanDetail($slug: String!) {
    studyPlanV2Detail(planSlug: $slug) {
        name
        description
        planSubGroups {
            name
            questions {
                titleSlug
                title
                translatedTitle
                questionFrontendId
                difficulty
            }
        }
    }
}
"#;
