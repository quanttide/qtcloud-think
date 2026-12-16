//! qtcloud-think-cli：量潮思考云命令行工具。
//!
//! 用法:
//!   qtcloud-think think load [路径]              # 负载:从会话语料看消耗落在哪
//!   qtcloud-think think reflect [路径]           # 记一条反思:情境、自动思维、认知扭曲、证据、行为实验
//!   qtcloud-think think model                    # 看当前生效的认知模型

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "qtcloud-think", version, about = "量潮思考云 CLI")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 认知侧:负载、反思、模型
    Think(qtcloud_think_cli::ThinkArgs),
}

fn main() {
    match Cli::parse().command {
        Commands::Think(args) => match qtcloud_think_cli::run(&args) {
            Ok(exit_code) => std::process::exit(exit_code),
            Err(message) => {
                eprintln!("{message}");
                std::process::exit(2);
            }
        },
    }
}
