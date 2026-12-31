//! Lightweight, zero-dependency UI internationalization for BUA Dive.
//!
//! Design goals:
//! - `UiLanguage::English` always returns the original English copy verbatim so the default
//!   experience has zero behavioral or visual regressions.
//! - Every other language is data: a sorted catalog in `locales/<code>.rs` keyed by the English
//!   source string (see [`crate::locales`]). Adding a language does not touch this file.

use crate::locales::{self, Typography};
use buadive_core::{AppConfig, NotchMode, ReasoningEffort, SpeechModel, UiLanguage};

/// Translates a static English UI string into the selected [`UiLanguage`].
///
/// For [`UiLanguage::English`], returns `en` verbatim with zero allocation. Other languages
/// return the catalog entry, or `en` when the catalog has no entry for it.
pub fn tr(lang: UiLanguage, en: &'static str) -> &'static str {
    locales::of(lang).translation(en).unwrap_or(en)
}

/// Fills the `{name}` placeholders of a translated template (see [`tr`]).
fn t(lang: UiLanguage, template: &'static str, args: &[(&str, &str)]) -> String {
    locales::interpolate(tr(lang, template), args)
}

/// Translation for text that is not a `'static` literal, e.g. a status line produced at runtime.
fn lookup(lang: UiLanguage, text: &str) -> Option<&'static str> {
    locales::of(lang).translation(text)
}

/// The typography profile the selected language wants (tight Latin tracking vs script spacing).
pub fn typography(lang: UiLanguage) -> Typography {
    locales::of(lang).typography
}

/// Localized label for a [`ReasoningEffort`] level.
pub fn effort_label(lang: UiLanguage, effort: ReasoningEffort) -> &'static str {
    tr(lang, effort.label())
}

/// Localized label for a [`NotchMode`].
#[allow(dead_code)]
pub fn notch_mode_label(lang: UiLanguage, mode: NotchMode) -> &'static str {
    tr(lang, mode.label())
}

/// Localized segment labels for the Notch style picker (`[Compact, Detailed]`).
pub fn notch_mode_labels(lang: UiLanguage) -> [&'static str; 2] {
    [tr(lang, "Compact"), tr(lang, "Detailed")]
}

/// Localized segment labels for idle speech model unload (`[Never, 1m, 5m, 15m, 30m]`).
pub fn idle_unload_labels(lang: UiLanguage) -> [&'static str; 5] {
    [
        tr(lang, "Never"),
        tr(lang, "1m"),
        tr(lang, "5m"),
        tr(lang, "15m"),
        tr(lang, "30m"),
    ]
}

/// Localized display name for a [`SpeechModel`].
pub fn speech_display_name(lang: UiLanguage, model: SpeechModel) -> &'static str {
    tr(lang, model.display_name())
}

/// Localized language coverage summary for a [`SpeechModel`].
pub fn speech_language_summary(lang: UiLanguage, model: SpeechModel) -> &'static str {
    tr(lang, model.language_summary())
}

/// Localized tooltip/description for a [`SpeechModel`].
pub fn speech_help(lang: UiLanguage, model: SpeechModel) -> &'static str {
    let en = match model {
        SpeechModel::Cohere2Q6 => "Full model, smaller download than Q8",
        SpeechModel::Cohere2Q8 => "Full model, requires more memory",
        SpeechModel::Cohere2Nano => "Recommended main model · 14 languages, runs locally",
        SpeechModel::GigaAm => "Russian + English, runs locally",
        SpeechModel::Qwen3Asr => "Chinese, Indonesian + English, runs locally",
        SpeechModel::WhisperUrdu => "Urdu (Pakistan), runs locally",
        SpeechModel::IndicFlexBengali => {
            "Built with Indic-Transcribe-Flex from Bodhan AI / AI4Bharat. Bengali, native script."
        }
        SpeechModel::WhisperTurkish => "Turkish (Türkçe), runs locally",
        SpeechModel::WhisperBengali => "Bengali (Bangladesh), runs locally",
        SpeechModel::ParakeetUltra => "Romanian + 24 European languages, runs locally",
        SpeechModel::Moonshine => "Legacy English model (retired — Cohere 2 Nano recommended)",
    };
    tr(lang, en)
}

/// Localized model + reasoning effort label (e.g. `"Gemini Helium · Low"` / `"Gemini Helium · 低"`).
pub fn model_effort_label(lang: UiLanguage, cfg: &AppConfig) -> String {
    let model_name = cfg.model_display_name();
    if cfg.model.contains("orchestrator") || cfg.provider.is_byok() {
        model_name
    } else {
        format!(
            "{} · {}",
            model_name,
            effort_label(lang, cfg.reasoning_effort)
        )
    }
}

/// Localized provider + model + effort pill label.
pub fn model_pill_label(lang: UiLanguage, cfg: &AppConfig) -> String {
    let owner = cfg
        .account(&cfg.provider)
        .map_or(cfg.provider.short_name(), |a| a.name.as_str());
    format!("{} · {}", owner, model_effort_label(lang, cfg))
}

/// Localized run completion state.
pub fn run_status(lang: UiLanguage, success: Option<bool>) -> &'static str {
    let en = match success {
        Some(true) => "Completed",
        Some(false) => "Stopped",
        None => "Running",
    };
    tr(lang, en)
}

/// Localized name of the system tray / macOS menu bar.
pub fn tray_name(lang: UiLanguage) -> &'static str {
    tr(
        lang,
        if cfg!(target_os = "macos") {
            "menu bar"
        } else {
            "tray"
        },
    )
}

/// Localized provider CLI package-manager note.
pub fn install_note(lang: UiLanguage) -> &'static str {
    tr(lang, crate::dependencies::INSTALL_NOTE)
}

pub fn commands_count(lang: UiLanguage, count: usize) -> String {
    let count = count.to_string();
    t(lang, "{count} commands", &[("count", count.as_str())])
}

pub fn restored_run_note(lang: UiLanguage, count: usize) -> String {
    let base = tr(
        lang,
        "Detailed step traces from previous sessions are not stored on disk.",
    );
    if count > 1 {
        let count = count.to_string();
        t(
            lang,
            "{count} commands in this session · {base}",
            &[("count", count.as_str()), ("base", base)],
        )
    } else {
        base.to_string()
    }
}

pub fn duration_secs_1(lang: UiLanguage, ms: u64) -> String {
    let secs = format!("{:.1}", ms as f64 / 1000.0);
    t(lang, "{secs} s", &[("secs", secs.as_str())])
}

pub fn duration_secs_2_prefixed(lang: UiLanguage, ms: u64) -> String {
    let secs = format!("{:.2}", ms as f64 / 1000.0);
    t(lang, "  ·  {secs} s", &[("secs", secs.as_str())])
}

pub fn copied_to_clipboard(lang: UiLanguage, label: &str) -> String {
    t(lang, "Copied {label} to clipboard", &[("label", label)])
}

pub fn clipboard_error(lang: UiLanguage, err: impl std::fmt::Display) -> String {
    let err = err.to_string();
    t(lang, "Clipboard error: {err}", &[("err", err.as_str())])
}

pub fn couldnt_open_feedback(lang: UiLanguage, err: impl std::fmt::Display) -> String {
    let err = err.to_string();
    t(
        lang,
        "Couldn't open feedback form: {err}",
        &[("err", err.as_str())],
    )
}

pub fn could_not_remember_setup(lang: UiLanguage, err: impl std::fmt::Display) -> String {
    let err = err.to_string();
    t(
        lang,
        "Could not remember setup: {err}",
        &[("err", err.as_str())],
    )
}

pub fn sign_out_shared_account(lang: UiLanguage, provider: &str) -> String {
    t(
        lang,
        "Sign out of the shared {provider} account? This affects other apps using it.",
        &[("provider", provider)],
    )
}

pub fn sign_out_this_account(lang: UiLanguage, provider: &str) -> String {
    t(
        lang,
        "Sign out of this {provider} account?",
        &[("provider", provider)],
    )
}

pub fn check_updates_failed(lang: UiLanguage, err: impl std::fmt::Display) -> String {
    let err = err.to_string();
    t(lang, "Check failed · {err}", &[("err", err.as_str())])
}

/// Translates known English update status strings dynamically so switching UI language
/// immediately updates the Updates card even after an earlier check completed.
pub fn localize_update_status(lang: UiLanguage, raw: &str) -> String {
    if lang == UiLanguage::English {
        return raw.to_string();
    }
    if let Some(rest) = raw.strip_prefix("Check failed · ") {
        return t(lang, "Check failed · {err}", &[("err", rest)]);
    }
    if let Some(ver) = raw
        .strip_prefix("Version ")
        .and_then(|s| s.strip_suffix(" ready (verified signature)"))
    {
        return t(
            lang,
            "Version {ver} ready (verified signature)",
            &[("ver", ver)],
        );
    }
    if let Some(ver) = raw
        .strip_prefix("Version ")
        .and_then(|s| s.strip_suffix(" ready"))
    {
        return t(lang, "Version {ver} ready", &[("ver", ver)]);
    }
    lookup(lang, raw)
        .map(str::to_owned)
        .unwrap_or_else(|| raw.to_string())
}

pub fn version_badge(lang: UiLanguage, version: &str) -> String {
    t(lang, "Version {version}", &[("version", version)])
}

pub fn loading_speech_model(lang: UiLanguage, label: &str) -> String {
    t(lang, "Loading {label}…", &[("label", label)])
}

pub fn speech_model_status(lang: UiLanguage, label: &str, installed_now: bool) -> String {
    let template = if installed_now {
        "{label} installed and active"
    } else {
        "{label} active"
    };
    t(lang, template, &[("label", label)])
}

pub fn shortcut_updated(lang: UiLanguage, chord: &str) -> String {
    t(lang, "Shortcut updated · {chord}", &[("chord", chord)])
}

pub fn microphone_selected(lang: UiLanguage, device: Option<&str>) -> String {
    let name = device.unwrap_or_else(|| tr(lang, "System default"));
    t(lang, "Microphone · {name}", &[("name", name)])
}

pub fn found_microphones(lang: UiLanguage, count: usize) -> String {
    let count = count.to_string();
    t(
        lang,
        "Found {count} microphone(s)",
        &[("count", count.as_str())],
    )
}

pub fn could_not_clear_memory(lang: UiLanguage, err: impl std::fmt::Display) -> String {
    let err = err.to_string();
    t(
        lang,
        "Could not clear memory: {err}",
        &[("err", err.as_str())],
    )
}

pub fn save_error(lang: UiLanguage, err: impl std::fmt::Display) -> String {
    let err = err.to_string();
    t(lang, "Save error: {err}", &[("err", err.as_str())])
}

pub fn startup_setting_failed(lang: UiLanguage, err: impl std::fmt::Display) -> String {
    let err = err.to_string();
    t(
        lang,
        "Startup setting failed: {err}",
        &[("err", err.as_str())],
    )
}

pub fn network_online(lang: UiLanguage, rtt_ms: u64) -> String {
    let rtt = rtt_ms.to_string();
    t(lang, "Online · {rtt_ms} ms", &[("rtt_ms", rtt.as_str())])
}

pub fn network_degraded(lang: UiLanguage, rtt_ms: u64, loss_pct: u8) -> String {
    let rtt = rtt_ms.to_string();
    let loss = loss_pct.to_string();
    t(
        lang,
        "Slow network · {rtt_ms} ms ({loss_pct}% loss)",
        &[("rtt_ms", rtt.as_str()), ("loss_pct", loss.as_str())],
    )
}

pub fn network_healthy_toast(lang: UiLanguage, summary: &str) -> String {
    t(
        lang,
        "Internet healthy ({summary})",
        &[("summary", summary)],
    )
}

pub fn welcome_hotkey_note(lang: UiLanguage, shortcut: &str, hide_notch: bool) -> String {
    let template = if hide_notch {
        "{shortcut} toggles the microphone. Esc ends the task."
    } else {
        "{shortcut} toggles the microphone. Stop on the notch ends the task."
    };
    t(lang, template, &[("shortcut", shortcut)])
}

pub fn welcome_note_with_install(lang: UiLanguage) -> String {
    let note = install_note(lang);
    t(
        lang,
        "{note} Sign in with your own account.",
        &[("note", note)],
    )
}

pub fn installing_progress(lang: UiLanguage, name: &str, percent: u8) -> String {
    let percent = percent.to_string();
    t(
        lang,
        "Installing {name} · {percent}%",
        &[("name", name), ("percent", percent.as_str())],
    )
}

pub fn installing_progress_wide(lang: UiLanguage, name: &str, percent: u8) -> String {
    let percent = percent.to_string();
    t(
        lang,
        "Installing {name}  ·  {percent}%",
        &[("name", name), ("percent", percent.as_str())],
    )
}

pub fn voice_model_not_installed(lang: UiLanguage, model: &str) -> String {
    t(
        lang,
        "{model} voice model not installed",
        &[("model", model)],
    )
}

pub fn local_speech_desc(lang: UiLanguage, model: SpeechModel, mb: u64) -> String {
    let summary = speech_language_summary(lang, model);
    let mb = mb.to_string();
    t(
        lang,
        "{summary} speech recognition on this computer ({mb} MB).",
        &[("summary", summary), ("mb", mb.as_str())],
    )
}

pub fn install_model_btn(lang: UiLanguage, model: &str) -> String {
    t(lang, "Install {model}", &[("model", model)])
}

pub fn vision_v25_banner_desc(lang: UiLanguage, dl_mb: u64) -> String {
    let dl_mb = dl_mb.to_string();
    t(
        lang,
        "Major upgrade over v1: A100 unfrozen vision (90.7% ScreenSpot), Live Eyes & sharper 768-tok reading ({dl_mb} MB).",
        &[("dl_mb", dl_mb.as_str())],
    )
}

pub fn vision_v25_upgrade_desc(lang: UiLanguage, dl_mb: u64) -> String {
    let dl_mb = dl_mb.to_string();
    t(
        lang,
        "Upgrade from v1 to v2.5 for A100 unfrozen vision (90.7% ScreenSpot), Live Eyes & sharper 768-tok reading ({dl_mb} MB).",
        &[("dl_mb", dl_mb.as_str())],
    )
}

pub fn vision_v25_install_desc(lang: UiLanguage, dl_mb: u64) -> String {
    let dl_mb = dl_mb.to_string();
    t(
        lang,
        "Unified offline desktop reflex, 90.7% ScreenSpot vision, Live Eyes, and voice filter. Download size is {dl_mb} MB.",
        &[("dl_mb", dl_mb.as_str())],
    )
}

pub fn reflex_install_desc(lang: UiLanguage, dl_mb: u64) -> String {
    let dl_mb = dl_mb.to_string();
    t(
        lang,
        "Guarded offline CPU reflex for instant routine desktop commands. Download size is {dl_mb} MB.",
        &[("dl_mb", dl_mb.as_str())],
    )
}

pub fn onejev_install_desc(lang: UiLanguage, dl_mb: u64) -> String {
    let dl_mb = dl_mb.to_string();
    t(
        lang,
        "Filter side conversations and verify screenshots locally. Download size is {dl_mb} MB.",
        &[("dl_mb", dl_mb.as_str())],
    )
}

pub fn update_to_v25_btn(lang: UiLanguage, dl_mb: u64) -> String {
    let dl_mb = dl_mb.to_string();
    t(
        lang,
        "Update to v2.5 · {dl_mb} MB",
        &[("dl_mb", dl_mb.as_str())],
    )
}

pub fn ultra_fast_retry_btn(lang: UiLanguage, mb: u64) -> String {
    let mb = mb.to_string();
    t(lang, "Retry · {mb} MB", &[("mb", mb.as_str())])
}

pub fn ultra_fast_install_btn(lang: UiLanguage, mb: u64) -> String {
    let mb = mb.to_string();
    t(lang, "Install v2.5 · {mb} MB", &[("mb", mb.as_str())])
}

pub fn ultra_fast_download_btn(lang: UiLanguage, mb: u64) -> String {
    let mb = mb.to_string();
    t(lang, "Download v2.5 · {mb} MB", &[("mb", mb.as_str())])
}

pub fn starting_provider_cli(lang: UiLanguage, short_name: &str) -> String {
    t(
        lang,
        "Starting {short_name} CLI",
        &[("short_name", short_name)],
    )
}

pub fn backend_ready_on_computer(lang: UiLanguage, backend: &str) -> String {
    t(
        lang,
        "{backend} is ready on this computer.",
        &[("backend", backend)],
    )
}

pub fn install_cohere_btn(lang: UiLanguage, mb: u64) -> String {
    let mb = mb.to_string();
    t(
        lang,
        "Install Cohere 2 Nano  ·  {mb} MB",
        &[("mb", mb.as_str())],
    )
}

pub fn retry_model_download(lang: UiLanguage, model: &str) -> String {
    t(lang, "Retry {model} download", &[("model", model)])
}

pub fn download_mb_btn(lang: UiLanguage, mb: u64) -> String {
    let mb = mb.to_string();
    t(lang, "Download  ·  {mb} MB", &[("mb", mb.as_str())])
}

pub fn voice_model_pack_desc(lang: UiLanguage, model: &str, quant: &str) -> String {
    t(
        lang,
        "{model} ({quant}) with voice detection and speech libraries",
        &[("model", model), ("quant", quant)],
    )
}

pub fn home_wake_tip(lang: UiLanguage, shortcut: &str) -> String {
    t(
        lang,
        "Say “Hey Dive” or press {shortcut} to speak",
        &[("shortcut", shortcut)],
    )
}

pub fn home_small_tip(lang: UiLanguage, shortcut: &str) -> String {
    t(lang, "{shortcut} to speak", &[("shortcut", shortcut)])
}

pub fn home_default_tip(lang: UiLanguage, shortcut_spaced: &str) -> String {
    t(
        lang,
        "Type a task or press {shortcut} to speak",
        &[("shortcut", shortcut_spaced)],
    )
}

pub fn thinking_line(lang: UiLanguage, thinking: &str) -> String {
    t(lang, "Thinking  ·  {thinking}", &[("thinking", thinking)])
}

pub fn model_with_next(lang: UiLanguage, current: &str, next: &str) -> String {
    t(
        lang,
        "{current} (next: {next})",
        &[("current", current), ("next", next)],
    )
}

pub fn cancel_paused_task_label(lang: UiLanguage, goal: &str) -> String {
    t(lang, "Cancel paused task: {goal}", &[("goal", goal)])
}

pub fn tool_label(lang: UiLanguage, tool: &str) -> String {
    t(lang, "Tool {tool}", &[("tool", tool)])
}

pub fn step_tag(lang: UiLanguage, step: usize, tag: &str) -> String {
    let step = step.to_string();
    t(
        lang,
        "Step {step} · {tag}",
        &[("step", step.as_str()), ("tag", tag)],
    )
}

pub fn step_copy_label(lang: UiLanguage, step: usize, tag: &str) -> String {
    let step = step.to_string();
    t(
        lang,
        "Step {step} {tag}",
        &[("step", step.as_str()), ("tag", tag)],
    )
}

pub fn copy_provider_update_cmd(lang: UiLanguage, short_name: &str) -> String {
    t(
        lang,
        "Copy {short_name} update command",
        &[("short_name", short_name)],
    )
}

pub fn run_in_terminal_note(lang: UiLanguage, toast: &str, command: &str) -> String {
    t(
        lang,
        "{toast}. Run it in a terminal: {command}",
        &[("toast", toast), ("command", command)],
    )
}

pub fn provider_models_detail(lang: UiLanguage, protocol: &str, count: usize) -> String {
    let count_text = count.to_string();
    let suffix = if count == 1 { "" } else { "s" };
    t(
        lang,
        "{protocol}  ·  {count} model{s}",
        &[
            ("protocol", protocol),
            ("count", count_text.as_str()),
            ("s", suffix),
        ],
    )
}

pub fn legacy_model_option(lang: UiLanguage, model: SpeechModel) -> String {
    let display = speech_display_name(lang, model);
    t(lang, "{display} · Retired", &[("display", display)])
}

pub fn hide_notch_subtitle(lang: UiLanguage) -> String {
    let tray = tray_name(lang);
    t(
        lang,
        "Keep the notch off screen. Shortcuts, the {tray} icon and Esc to stop still work.",
        &[("tray", tray)],
    )
}

pub fn close_to_tray_title(lang: UiLanguage) -> String {
    let tray = tray_name(lang);
    t(lang, "Close to {tray}", &[("tray", tray)])
}

pub fn close_to_tray_subtitle(lang: UiLanguage) -> String {
    let tray = tray_name(lang);
    t(
        lang,
        "Closing the window hides it to the {tray} while keeping the Dynamic Notch and shortcuts active.",
        &[("tray", tray)],
    )
}

#[cfg(all(windows, target_arch = "x86_64"))]
pub fn installing_percent(lang: UiLanguage, percent: u8) -> String {
    let percent = percent.to_string();
    t(
        lang,
        "Installing {percent}%",
        &[("percent", percent.as_str())],
    )
}

#[cfg(all(windows, target_arch = "x86_64"))]
pub fn could_not_install_voice(lang: UiLanguage, message: &str) -> String {
    t(
        lang,
        "Could not install the voice. {message}",
        &[("message", message)],
    )
}

#[cfg(target_os = "macos")]
pub fn system_settings_failed(lang: UiLanguage, err: &str) -> String {
    t(lang, "System Settings did not open: {err}", &[("err", err)])
}

#[cfg(target_os = "macos")]
pub fn permission_reset_ok(lang: UiLanguage, title: &str) -> String {
    t(
        lang,
        "{title} was reset. Quit and reopen BUA Dive, then allow access.",
        &[("title", title)],
    )
}

#[cfg(target_os = "macos")]
pub fn permission_reset_err(lang: UiLanguage, title: &str, err: &str) -> String {
    t(
        lang,
        "{title} could not be reset: {err}",
        &[("title", title), ("err", err)],
    )
}

pub fn test_result_meta(
    lang: UiLanguage,
    mode: buadive_agent::TestMode,
    steps: usize,
    duration_ms: u64,
) -> String {
    let mode = tr(
        lang,
        match mode {
            buadive_agent::TestMode::Sandbox => "Sandbox",
            buadive_agent::TestMode::Live => "Live",
        },
    );
    let steps = steps.to_string();
    let duration = duration_ms.to_string();
    t(
        lang,
        "{mode} · {steps} steps · {duration} ms",
        &[
            ("mode", mode),
            ("steps", steps.as_str()),
            ("duration", duration.as_str()),
        ],
    )
}

pub fn confirm_heard(lang: UiLanguage, heard: &str) -> String {
    t(lang, "Heard: \"{heard}\"", &[("heard", heard)])
}

pub fn confirm_body(lang: UiLanguage, action: &str, target: &str, detail: &str) -> String {
    let target_text = if target.trim().is_empty() {
        tr(lang, "Active window")
    } else {
        target.trim()
    };
    let mut body = t(
        lang,
        "Action: {action}\nTarget: {target}",
        &[("action", action.trim()), ("target", target_text)],
    );
    if !detail.trim().is_empty() {
        body.push_str(&t(
            lang,
            "\nDetails: {detail}",
            &[("detail", detail.trim())],
        ));
    }
    body
}

/// Translates known CLI cold-start status lines in the Dynamic Notch when a non-English UI
/// language is active.
pub fn localize_cli_startup(lang: UiLanguage, raw: &str) -> String {
    if lang == UiLanguage::English {
        return raw.to_string();
    }
    if let Some(rest) = raw.strip_prefix("Starting ") {
        return t(lang, "Starting {rest}", &[("rest", rest)]);
    }
    lookup(lang, raw)
        .map(str::to_owned)
        .unwrap_or_else(|| raw.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::locales::{bn, zh_cn};

    fn has_han(s: &str) -> bool {
        s.chars()
            .any(|c| matches!(c as u32, 0x4E00..=0x9FFF | 0x3400..=0x4DBF))
    }

    fn has_bengali(s: &str) -> bool {
        s.chars().any(|c| matches!(c as u32, 0x0980..=0x09FF))
    }

    #[test]
    fn english_returns_input_verbatim() {
        for key in [
            "New session",
            "Timeline",
            "Settings",
            "Recent activity",
            "Ultra-fast",
            "Voice",
            "Feedback / Complaints",
            "Language",
            "Model",
            "Controls",
            "Providers",
            "Updates",
            "Permissions",
            "Confirm action",
            "Bypass all",
            "Allow",
            "Deny",
            "An untracked arbitrary string",
        ] {
            assert_eq!(tr(UiLanguage::English, key), key);
        }
    }

    #[test]
    fn english_returns_every_catalog_key_verbatim() {
        for (key, _) in zh_cn::ENTRIES.iter().chain(bn::ENTRIES.iter()) {
            assert_eq!(tr(UiLanguage::English, key), *key);
        }
    }

    #[test]
    fn chinese_simplified_translates_core_ui_strings_with_han_characters() {
        let keys = [
            "New session",
            "Timeline",
            "Settings",
            "Recent activity",
            "Ultra-fast",
            "Voice",
            "Feedback / Complaints",
            "Get started",
            "Set up voice input",
            "Skip setup",
            "Open BUA Dive",
            "Language",
            "Model",
            "Controls",
            "Providers",
            "Updates",
            "Permissions",
            "Window and startup",
            "Notch style",
            "Task execution",
            "Permissions and network",
            "Voice and memory",
            "Confirm action",
            "Bypass all",
            "Allow",
            "Deny",
            "Hide",
            "Stop",
            "Planning the next step",
            "What can I do for you?",
            "Describe a task…",
        ];
        for key in keys {
            let translated = tr(UiLanguage::ChineseSimplified, key);
            assert!(!translated.is_empty(), "empty translation for {key:?}");
            assert_ne!(translated, key, "missing Chinese translation for {key:?}");
            assert!(
                has_han(translated),
                "expected Han characters in translation for {key:?}: {translated:?}"
            );
        }
    }

    #[test]
    fn bengali_translates_core_ui_strings_with_bangla_characters() {
        let keys = [
            "New session",
            "Timeline",
            "Settings",
            "Recent activity",
            "Ultra-fast",
            "Voice",
            "Feedback / Complaints",
            "Get started",
            "Set up voice input",
            "Skip setup",
            "Open BUA Dive",
            "Language",
            "Model",
            "Controls",
            "Providers",
            "Updates",
            "Permissions",
            "Window and startup",
            "Notch style",
            "Task execution",
            "Permissions and network",
            "Voice and memory",
            "Confirm action",
            "Bypass all",
            "Allow",
            "Deny",
            "Hide",
            "Stop",
            "Planning the next step",
            "What can I do for you?",
            "Describe a task…",
        ];
        for key in keys {
            let translated = tr(UiLanguage::Bengali, key);
            assert!(!translated.is_empty(), "empty translation for {key:?}");
            assert_ne!(translated, key, "missing Bengali translation for {key:?}");
            assert!(
                has_bengali(translated),
                "expected Bengali script in translation for {key:?}: {translated:?}"
            );
        }
    }

    #[test]
    fn every_bengali_entry_is_translated() {
        let untranslated: Vec<&str> = bn::ENTRIES
            .iter()
            .filter(|(_, translation)| !has_bengali(translation))
            .map(|(key, _)| *key)
            .collect();
        assert!(
            untranslated.is_empty(),
            "Bengali catalog entries without Bengali script: {untranslated:?}"
        );
    }

    #[test]
    fn formatting_helpers_work_in_every_language() {
        assert_eq!(commands_count(UiLanguage::English, 3), "3 commands");
        assert_eq!(commands_count(UiLanguage::ChineseSimplified, 3), "3 条指令");
        assert_eq!(commands_count(UiLanguage::Bengali, 3), "3 টি কমান্ড");

        assert_eq!(
            restored_run_note(UiLanguage::English, 1),
            "Detailed step traces from previous sessions are not stored on disk."
        );
        assert_eq!(
            restored_run_note(UiLanguage::English, 2),
            "2 commands in this session · Detailed step traces from previous sessions are not stored on disk."
        );
        assert!(has_han(&restored_run_note(
            UiLanguage::ChineseSimplified,
            1
        )));
        assert!(restored_run_note(UiLanguage::ChineseSimplified, 2).contains("2 条指令"));
        assert!(restored_run_note(UiLanguage::Bengali, 2).contains("2 টি কমান্ড"));

        assert_eq!(duration_secs_1(UiLanguage::English, 1500), "1.5 s");
        assert_eq!(
            duration_secs_1(UiLanguage::ChineseSimplified, 1500),
            "1.5 秒"
        );
        assert_eq!(duration_secs_1(UiLanguage::Bengali, 1500), "1.5 সেকেন্ড");

        assert_eq!(
            copied_to_clipboard(UiLanguage::English, "Markdown"),
            "Copied Markdown to clipboard"
        );
        assert!(has_han(&copied_to_clipboard(
            UiLanguage::ChineseSimplified,
            "Markdown 记录"
        )));
        assert!(has_bengali(&copied_to_clipboard(
            UiLanguage::Bengali,
            "Markdown"
        )));

        assert_eq!(
            localize_update_status(UiLanguage::English, "Up to date"),
            "Up to date"
        );
        assert_eq!(
            localize_update_status(UiLanguage::ChineseSimplified, "Up to date"),
            "已是最新版本"
        );
        assert_eq!(
            localize_update_status(
                UiLanguage::ChineseSimplified,
                "Version 6.0.1 ready (verified signature)"
            ),
            "版本 6.0.1 已就绪（已验签）"
        );
        assert_eq!(
            localize_update_status(UiLanguage::Bengali, "Version 6.0.1 ready"),
            "সংস্করণ 6.0.1 প্রস্তুত"
        );

        assert_eq!(
            localize_cli_startup(UiLanguage::ChineseSimplified, "Starting Claude CLI…"),
            "正在启动 Claude CLI…"
        );
        assert_eq!(
            localize_cli_startup(UiLanguage::Bengali, "Starting Claude CLI…"),
            "চালু হচ্ছে Claude CLI…"
        );

        assert_eq!(
            confirm_body(UiLanguage::English, "Click Delete", "", "Permanent"),
            "Action: Click Delete\nTarget: Active window\nDetails: Permanent"
        );
        let zh_body = confirm_body(
            UiLanguage::ChineseSimplified,
            "Click Delete",
            "",
            "Permanent",
        );
        assert!(zh_body.contains("操作：Click Delete"));
        assert!(zh_body.contains("目标：当前活动窗口"));
        assert!(zh_body.contains("详情：Permanent"));
        let bn_body = confirm_body(UiLanguage::Bengali, "Click Delete", "", "Permanent");
        assert!(bn_body.contains("কাজ: Click Delete"));
        assert!(bn_body.contains("লক্ষ্য: সক্রিয় উইন্ডো"));
        assert!(bn_body.contains("\nবিবরণ: Permanent"));

        assert_eq!(
            effort_label(UiLanguage::English, ReasoningEffort::None),
            "Off"
        );
        assert_eq!(
            effort_label(UiLanguage::ChineseSimplified, ReasoningEffort::None),
            "关闭"
        );
        assert_eq!(
            effort_label(UiLanguage::Bengali, ReasoningEffort::None),
            "বন্ধ"
        );
        assert_eq!(
            notch_mode_labels(UiLanguage::English),
            ["Compact", "Detailed"]
        );
        assert_eq!(
            notch_mode_labels(UiLanguage::ChineseSimplified),
            ["精简", "详细"]
        );
        assert_eq!(
            notch_mode_labels(UiLanguage::Bengali),
            ["সংক্ষিপ্ত", "বিস্তারিত"]
        );
        assert_eq!(
            welcome_hotkey_note(UiLanguage::English, "Alt+Shift+Space", false),
            "Alt+Shift+Space toggles the microphone. Stop on the notch ends the task."
        );
        assert!(has_han(&welcome_hotkey_note(
            UiLanguage::ChineseSimplified,
            "Alt+Shift+Space",
            false
        )));
        assert!(has_bengali(&welcome_hotkey_note(
            UiLanguage::Bengali,
            "Alt+Shift+Space",
            false
        )));
    }

    #[test]
    fn provider_models_detail_drops_the_english_plural_suffix_in_chinese() {
        assert_eq!(
            provider_models_detail(UiLanguage::English, "OpenAI", 1),
            "OpenAI  ·  1 model"
        );
        assert_eq!(
            provider_models_detail(UiLanguage::English, "OpenAI", 5),
            "OpenAI  ·  5 models"
        );
        assert_eq!(
            provider_models_detail(UiLanguage::ChineseSimplified, "OpenAI", 5),
            "OpenAI  ·  5 个模型"
        );
    }
}
