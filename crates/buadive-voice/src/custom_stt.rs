//! OpenAI-compatible remote speech-to-text client.
//!
//! API keys are resolved from the environment at request time and are never serialized.
use anyhow::{Context, Result, anyhow, bail};
use buadive_core::CustomSttApiConfig;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderName, HeaderValue};
use reqwest::multipart::{Form, Part};
use serde::Deserialize;
use std::str::FromStr;

#[derive(Debug, Deserialize)]
struct TranscriptionResponse {
    text: String,
}

/// Converts mono 16 kHz float PCM into a little-endian 16-bit WAV payload.
pub fn pcm16k_to_wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() as u32).saturating_mul(2);
    let mut wav = Vec::with_capacity(44 + data_len as usize);
    wav.extend_from_slice(b"RIFF");
    wav.extend_from_slice(&(36u32.saturating_add(data_len)).to_le_bytes());
    wav.extend_from_slice(b"WAVEfmt ");
    wav.extend_from_slice(&16u32.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&1u16.to_le_bytes());
    wav.extend_from_slice(&16_000u32.to_le_bytes());
    wav.extend_from_slice(&32_000u32.to_le_bytes());
    wav.extend_from_slice(&2u16.to_le_bytes());
    wav.extend_from_slice(&16u16.to_le_bytes());
    wav.extend_from_slice(b"data");
    wav.extend_from_slice(&data_len.to_le_bytes());
    for sample in samples {
        let clamped = sample.clamp(-1.0, 1.0);
        let value = if clamped < 0.0 {
            (clamped * 32768.0).round() as i16
        } else {
            (clamped * 32767.0).round() as i16
        };
        wav.extend_from_slice(&value.to_le_bytes());
    }
    wav
}

fn build_headers(config: &CustomSttApiConfig) -> Result<HeaderMap> {
    let mut headers = HeaderMap::new();
    if let Ok(key) = std::env::var(&config.api_key_env) {
        if !key.trim().is_empty() {
            let value = HeaderValue::from_str(&format!("Bearer {}", key.trim()))
                .context("API key contains invalid HTTP header characters")?;
            headers.insert(AUTHORIZATION, value);
        }
    }
    for (name, value) in &config.headers {
        let name = HeaderName::from_str(name).context("invalid custom HTTP header name")?;
        let value = HeaderValue::from_str(value).context("invalid custom HTTP header value")?;
        headers.insert(name, value);
    }
    Ok(headers)
}

/// Sends one utterance to an OpenAI-compatible transcription endpoint.
pub async fn transcribe_pcm16k(config: &CustomSttApiConfig, samples: &[f32]) -> Result<String> {
    if samples.is_empty() {
        bail!("cannot transcribe an empty audio buffer");
    }
    let endpoint = reqwest::Url::parse(&config.endpoint).context("invalid STT API endpoint URL")?;
    if !matches!(endpoint.scheme(), "http" | "https") {
        bail!("STT API endpoint must use HTTP or HTTPS");
    }
    if config.model.trim().is_empty() {
        bail!("STT API model name is empty");
    }

    let wav = pcm16k_to_wav(samples);
    // Use reqwest's multipart encoder so model/language values cannot inject
    // MIME boundaries or additional form fields through CR/LF characters.
    let mut form = Form::new().text("model", config.model.clone());
    if let Some(language) = config
        .language
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        form = form.text("language", language.to_string());
    }
    let audio = Part::bytes(wav)
        .file_name("utterance.wav")
        .mime_str("audio/wav")
        .context("failed to set audio MIME type")?;
    let form = form.part("file", audio);

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(
            config.timeout_secs.clamp(1, 600),
        ))
        .build()
        .context("failed to create STT HTTP client")?;
    let response = client
        .post(endpoint)
        .headers(build_headers(config)?)
        .multipart(form)
        .send()
        .await
        .context("STT API request failed; check the endpoint and network connection")?;

    let status = response.status();
    let body = response
        .text()
        .await
        .context("failed to read STT API response")?;
    if !status.is_success() {
        let detail: String = body.chars().take(1200).collect();
        return Err(anyhow!("STT API returned HTTP {}: {}", status, detail));
    }
    let parsed: TranscriptionResponse =
        serde_json::from_str(&body).context("STT API response must be JSON with a text field")?;
    Ok(parsed.text.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_has_expected_pcm_format() {
        let wav = pcm16k_to_wav(&[0.0, 1.0, -1.0]);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..16], b"WAVEfmt ");
        assert_eq!(u16::from_le_bytes([wav[22], wav[23]]), 1);
        assert_eq!(u32::from_le_bytes(wav[24..28].try_into().unwrap()), 16_000);
        assert_eq!(&wav[36..40], b"data");
        assert_eq!(u32::from_le_bytes(wav[40..44].try_into().unwrap()), 6);
        assert_eq!(wav.len(), 50);
    }

    fn mock_server(
        status: &str,
        body: &str,
        delay_ms: u64,
    ) -> (String, std::thread::JoinHandle<String>) {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let status = status.to_string();
        let body = body.to_string();
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut buf = Vec::new();
            let mut chunk = [0u8; 4096];
            let mut content_len = 0usize;
            loop {
                let n = stream.read(&mut chunk).unwrap();
                if n == 0 {
                    break;
                }
                buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                    let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                    for line in head.lines() {
                        if let Some(v) = line.strip_prefix("content-length:") {
                            content_len = v.trim().parse().unwrap_or(0);
                        }
                    }
                    if buf.len() >= pos + 4 + content_len {
                        break;
                    }
                }
            }
            if delay_ms > 0 {
                std::thread::sleep(std::time::Duration::from_millis(delay_ms));
            }
            let resp = format!(
                "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = stream.write_all(resp.as_bytes());
            String::from_utf8_lossy(&buf).into_owned()
        });
        (format!("http://{addr}/v1/audio/transcriptions"), handle)
    }

    fn test_config(endpoint: String, key_env: &str) -> CustomSttApiConfig {
        CustomSttApiConfig {
            endpoint,
            model: "whisper-test".into(),
            language: Some("fa".into()),
            api_key_env: key_env.into(),
            timeout_secs: 5,
            headers: Default::default(),
        }
    }

    #[tokio::test]
    async fn mock_transcription_sends_multipart_wav_auth_and_language() {
        // SAFETY: test-only env var with a unique name, set before the request.
        unsafe { std::env::set_var("BUADIVE_TEST_STT_KEY_OK", "secret-test-key") };
        let (url, server) = mock_server("200 OK", r#"{"text":" سلام "}"#, 0);
        let cfg = test_config(url, "BUADIVE_TEST_STT_KEY_OK");
        let text = transcribe_pcm16k(&cfg, &[0.1, -0.1, 0.0]).await.unwrap();
        assert_eq!(text, "سلام");
        let request = server.join().unwrap();
        assert!(
            request.contains("authorization: Bearer secret-test-key"),
            "{request}"
        );
        assert!(request.contains("multipart/form-data"));
        assert!(request.contains("whisper-test"));
        assert!(request.contains("fa"));
        assert!(request.contains("utterance.wav"));
        assert!(request.contains("RIFF"));
    }

    #[tokio::test]
    async fn mock_http_error_is_reported() {
        let (url, server) = mock_server("401 Unauthorized", r#"{"error":"bad key"}"#, 0);
        let cfg = test_config(url, "BUADIVE_TEST_STT_KEY_MISSING");
        let err = transcribe_pcm16k(&cfg, &[0.1])
            .await
            .unwrap_err()
            .to_string();
        server.join().unwrap();
        assert!(err.contains("401"), "{err}");
    }

    #[tokio::test]
    async fn mock_invalid_json_and_missing_text_fail() {
        for body in ["not json", r#"{"result":"x"}"#] {
            let (url, server) = mock_server("200 OK", body, 0);
            let cfg = test_config(url, "BUADIVE_TEST_STT_KEY_MISSING");
            assert!(transcribe_pcm16k(&cfg, &[0.1]).await.is_err());
            server.join().unwrap();
        }
    }

    #[tokio::test]
    async fn mock_timeout_fails() {
        let (url, server) = mock_server("200 OK", r#"{"text":"late"}"#, 2000);
        let mut cfg = test_config(url, "BUADIVE_TEST_STT_KEY_MISSING");
        cfg.timeout_secs = 1;
        assert!(transcribe_pcm16k(&cfg, &[0.1]).await.is_err());
        let _ = server.join();
    }

    #[tokio::test]
    async fn invalid_endpoint_and_empty_model_fail_without_request() {
        let mut cfg = test_config(
            "ftp://example.invalid/x".into(),
            "BUADIVE_TEST_STT_KEY_MISSING",
        );
        assert!(transcribe_pcm16k(&cfg, &[0.1]).await.is_err());
        cfg.endpoint = "http://127.0.0.1:9/v1/audio/transcriptions".into();
        cfg.model = "  ".into();
        assert!(transcribe_pcm16k(&cfg, &[0.1]).await.is_err());
        assert!(transcribe_pcm16k(&cfg, &[]).await.is_err());
    }

    #[test]
    fn wav_clamps_out_of_range_samples() {
        let wav = pcm16k_to_wav(&[2.0, -2.0]);
        assert_eq!(i16::from_le_bytes([wav[44], wav[45]]), i16::MAX);
        assert_eq!(i16::from_le_bytes([wav[46], wav[47]]), i16::MIN);
    }
}

/// Checks endpoint reachability and authentication by submitting a short silent WAV.
/// Some providers return an empty transcript for silence; that is still a successful check.
pub async fn test_connection(config: &CustomSttApiConfig) -> Result<()> {
    let silence = vec![0.0_f32; 4_800];
    transcribe_pcm16k(config, &silence).await.map(|_| ())
}
