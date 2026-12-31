mod agenda;
pub mod arena;
mod bot;
mod consent;
pub mod controller;
#[cfg(test)]
mod dive4_tests;
pub mod draft_stream;
pub mod executor;
pub mod fixture;
pub mod gate;
pub mod harness;
#[cfg(target_os = "linux")]
mod jev_navigation;
pub mod lens_flow;
#[cfg(target_os = "linux")]
mod linux_blocks;
#[cfg(target_os = "linux")]
mod linux_board;
#[cfg(target_os = "linux")]
mod linux_gameplay;
mod local;
pub mod model_profile;
pub mod numbers;
pub mod observer;
pub mod plan_guard;
mod point;
pub mod prepare;
pub mod prompt;
pub mod reflex_guard;
mod route_watch;
pub mod sandbox;
mod search;
pub mod settle;
mod shapes;
pub mod task_record;
pub mod thought_spec;
pub mod tictactoe;
pub mod verify;

pub use agenda::PausedTaskStatus;
pub use arena::{ArenaReport, ArenaScenarioOutcome, run_dive_arena};
pub use executor::{ExecutedAction, ToolExecutor};
pub use harness::{AgentHarness, AgentRunOutcome, LiveStatus, SessionTurn};
pub use prompt::system_prompt;
pub use sandbox::{
    SandboxHandle, TestCaseResult, TestMode, run_sandbox_deterministic_tests,
    run_sandbox_window_process, run_test_case,
};
pub use task_record::TaskRecord;

mod session_recall;
