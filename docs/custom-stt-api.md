# Custom STT API

BUADive can use an OpenAI-compatible audio transcription endpoint instead of loading a local speech model.

## Configure

1. Open **Settings → Voice → Speech recognition**.
2. Select **Custom API**.
3. Set the complete transcription URL, for example:
   - OpenAI: `https://api.openai.com/v1/audio/transcriptions`
   - A compatible local or hosted provider: its full `/v1/audio/transcriptions` URL.
4. Set the model ID accepted by that provider.
5. Set the name of the environment variable that contains the API key. The default is `BUADIVE_STT_API_KEY`.

The API key is deliberately not saved in BUADive's configuration file.

### Windows PowerShell

For the current PowerShell session:

```powershell
$env:BUADIVE_STT_API_KEY = "YOUR_API_KEY"
```

To persist it for your Windows user (new terminals and BUADive launches will see it):

```powershell
[Environment]::SetEnvironmentVariable("BUADIVE_STT_API_KEY", "YOUR_API_KEY", "User")
```

Restart BUADive after changing a persistent environment variable.

## Request format

The client sends a multipart/form-data POST with:
- `model`: configured model ID
- `file`: mono 16 kHz, 16-bit PCM WAV audio
- `language`: optional configured language

The request uses a Bearer token when the configured environment variable is present. Additional HTTP headers can be supplied in the serialized `custom_stt_api.headers` map.

The endpoint must return a JSON object containing a string `text` field, matching the OpenAI transcription response shape.

## Runtime behavior and limitations

- Voice Activity Detection remains local.
- Audio is sent to the configured remote provider after a pause is detected; it is not streamed continuously.
- Consequently, local live partial transcription and mid-utterance steering are unavailable while Custom API is selected. Commands are handled after the utterance transcription returns.
- The configured timeout is clamped to 1–600 seconds. Stopping, reloading, or switching the microphone cancels an in-flight HTTP request and joins the worker before the next capture session starts.
- Multipart requests are encoded by the HTTP client rather than assembled manually, so configured model/language text cannot inject additional MIME form fields.
- Linux final-transcript audience filtering is preserved for the custom backend as well as local STT.
- Remote transcription requires network access and may incur provider charges. Audio is transmitted to the endpoint you configure.
- Local STT remains the default and is unchanged for existing installations.

## Capture behavior and limits

Microphone capture and local VAD continue on the capture thread while remote transcription runs on a dedicated worker. Completed utterances are sent through a bounded queue (two waiting jobs); if the provider is too slow and the queue is full, the newest utterance is dropped and the Voice status reports the condition instead of allowing audio memory to grow without bound.

This endpoint integration is **batch transcription**, not live token/audio streaming. A transcript becomes available after VAD closes the utterance and the provider responds. Providers that expose a separate streaming speech API will need a dedicated streaming adapter; an OpenAI-compatible multipart endpoint alone does not imply streaming support.

## Troubleshooting

- **401/403:** the environment variable is missing, empty, or holds a key the provider rejects. Set it, then restart BUADive so the process inherits it.
- **404:** the endpoint must be the full transcription URL (ending in `/v1/audio/transcriptions` for OpenAI-compatible providers), not just the provider base URL.
- **Timeouts:** raise `custom_stt_api.timeout_secs` in the config (clamped to 1–600) or check network/provider latency.
- **Empty or missing transcript:** the provider must return JSON with a string `text` field; other response shapes are rejected.
- Use **Test connection** in Settings → Voice to verify endpoint, model, and key before relying on dictation. Note it submits a short silent WAV, which some providers may bill or reject.

## Tests

```bash
cargo test -p buadive-voice custom_stt
```

The automated tests use a local mock HTTP server and need no real API key. A live-provider smoke test has not been performed by the automated suite; verify with your own provider credentials.
