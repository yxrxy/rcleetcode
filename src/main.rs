mod cache;
mod cmd;
mod codegen;
mod config;
mod leetcode;
mod problemlist;

#[tokio::main]
async fn main() {
    if let Err(e) = cmd::run().await {
        eprintln!("错误: {:#}", e);
        std::process::exit(1);
    }
}
