/// 为 C++ 解题代码添加必要的头文件和命名空间
pub fn wrap_solution(snippet: &str) -> String {
    // 检查代码模板是否已包含头文件
    if snippet.contains("#include") {
        return snippet.to_string();
    }

    format!(
        r#"#include <bits/stdc++.h>
using namespace std;

{}
"#,
        snippet
    )
}
