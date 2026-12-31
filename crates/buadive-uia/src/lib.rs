#[cfg(target_os = "macos")]
pub mod ax;
#[cfg(windows)]
pub mod chromium;
pub mod engine;
pub mod helper;
pub mod types;
pub mod watcher;

pub use engine::{
    UiaActionResult, UiaEngine, is_browser_process, is_self_process, is_self_window,
    score_browser_tab_match,
};
#[cfg(target_os = "macos")]
pub use engine::{
    WindowHit, foreground_window, is_system_hud_at, is_system_hud_owner,
    is_verified_system_hud_owner, window_at, window_element, window_hit_at, window_info,
    window_pid,
};
#[cfg(target_os = "linux")]
pub use engine::{desktop_action, foreground_window, manage_window, window_at, window_info};
pub use helper::{
    HelperRequest, HelperResponse, KillOnCloseJob, SupervisedUiaHelper, UIA_HELPER_TIMEOUT,
    run_uia_helper_stdio,
};
pub use types::{
    BrowserTab, Rect, TargetVerification, UiAction, UiLayer, UiNode, UiSnapshot, WindowInfo,
    verify_live_target,
};
pub use watcher::{UiaChangeSignal, UiaEventWatcher};
