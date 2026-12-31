pub mod app_command;
pub mod app_notes;
pub mod config;
pub mod languages;
pub mod memory;
pub mod network;
pub mod paths;
pub mod steer;
pub mod trace;

pub use app_command::AppCommand;
pub use app_notes::{AppNoteEntry, AppNotesStore, sanitize_note_line};
pub use config::{
    AppConfig, ByokConfig, CustomSttApiConfig, Dive4ExperimentsConfig, HotkeyConfig, NotchMode,
    ProviderKind, ReasoningEffort, SpeechModel, SttBackend, UiLanguage, VoiceConfig,
    VoiceFeedbackMode, default_excluded_apps, find_moonshine_medium, is_excluded_app,
    moonshine_medium_installed,
};
pub use languages::{arabic, bengali, chinese, french, indonesian, romanian, russian, turkish};
pub use memory::{MemoryHit, MemoryStore, RecentVisit};
pub use network::{
    FailureDiagnosis, NetworkMonitor, NetworkSnapshot, NetworkStatus, detect_quota_or_rate_limit,
    diagnose_provider_error, diagnose_slow_turn,
};
pub use steer::{ControlPriority, SteerEvent, SteerSignal, SteerSource, SteeringHub};
pub use trace::{
    AttemptOutcome, AttemptSpan, CorrelationIds, ImageSourceKind, ImageTelemetry, LatencyStats,
    RunMetrics, RunTrace, TRACE_SCHEMA_VERSION, TraceEvent, TraceEventKind, TraceStore,
    VerificationState, fnv1a_64,
};

pub use uuid::Uuid;

/// The English phrase the local matchers know for a Russian, Arabic, Bengali, Turkish, Chinese,
/// Indonesian, Romanian or French one.
pub fn to_english(raw: &str) -> Option<String> {
    russian::interpret(raw)
        .or_else(|| arabic::interpret(raw))
        .or_else(|| bengali::interpret(raw))
        .or_else(|| turkish::interpret(raw))
        .or_else(|| chinese::interpret(raw))
        .or_else(|| indonesian::command(raw).map(Into::into))
        .or_else(|| romanian::interpret(raw))
        .or_else(|| french::interpret(raw))
}

#[cfg(target_os = "linux")]
pub mod linux;
