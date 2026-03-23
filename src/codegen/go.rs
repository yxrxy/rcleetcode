/// 为 Go 解题代码添加 package 声明
pub fn wrap_solution(snippet: &str) -> String {
    if snippet.contains("package") {
        return snippet.to_string();
    }

    format!("package main\n\n{}\n", snippet)
}
