use dioxus::prelude::*;
use crate::settings::SERVICES;

#[cfg(not(target_arch = "wasm32"))]
use base64::{engine::general_purpose::STANDARD, Engine as _};

#[cfg(not(target_arch = "wasm32"))]
async fn transcribe(audio: String) -> Result<String, String> {
    let wav = STANDARD.decode(audio).map_err(|_| "녹음 데이터를 읽지 못했어요.".to_string())?;
    let file = reqwest::multipart::Part::bytes(wav)
        .file_name("speech.wav")
        .mime_str("audio/wav")
        .map_err(|e| e.to_string())?;
    if !SERVICES.peek().voice_enabled() {
        return Err("음성 인식 서비스가 설정되지 않았어요.".into());
    }
    let form = reqwest::multipart::Form::new()
        .text("response_format", "json")
        .part("file", file);
    let mut request = crate::chat::http_client()?.post(&SERVICES.peek().asr);
    if !SERVICES.peek().asr_key.is_empty() {
        request = request.bearer_auth(&SERVICES.peek().asr_key);
    }
    let response = request
        .timeout(std::time::Duration::from_secs(60))
        .multipart(form)
        .send().await.map_err(|e| format!("음성 인식 요청 실패: {e}"))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!("음성 인식 서버 오류 ({status})"));
    }
    let result: serde_json::Value = response.json().await
        .map_err(|_| "음성 인식 응답을 읽지 못했어요.".to_string())?;
    let text = result["text"].as_str().unwrap_or_default().trim();
    if text.is_empty() { return Err("말소리를 찾지 못했어요.".into()); }
    Ok(text.to_owned())
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
enum VoiceEvent {
    Transcript { text: String },
    #[cfg(not(target_arch = "wasm32"))]
    Audio { audio: String },
    #[cfg(not(target_arch = "wasm32"))]
    Cancel,
}

/// Voice capture is scoped to the enclosing keyed chat; the draft stays uncontrolled.
#[component]
pub fn VoiceInput(on_text: EventHandler<String>) -> Element {
    if !SERVICES.read().voice_enabled() { return rsx! {}; }
    rsx! {
        div { class: "voice-input",
            button { id: "voice-toggle", class: "quiz-chip", r#type: "button", "aria-pressed": "false",
                onmounted: move |_| {
                    spawn(async move {
                        let mut eval = document::eval(include_str!("../assets/voice.js"));
                        let _ = eval.send(serde_json::json!({
                            "native": cfg!(not(target_arch = "wasm32")),
                            "vadPath": asset!("/assets/vad").to_string(),
                            "asrUrl": SERVICES.peek().asr,
                            "asrKey": if cfg!(target_arch = "wasm32") { SERVICES.peek().asr_key.clone() } else { String::new() },
                        }));
                        while let Ok(event) = eval.recv::<VoiceEvent>().await {
                            match event {
                                VoiceEvent::Transcript { text } => on_text.call(text),
                                #[cfg(not(target_arch = "wasm32"))]
                                VoiceEvent::Cancel => {}
                                #[cfg(not(target_arch = "wasm32"))]
                                VoiceEvent::Audio { audio } => {
                                    use futures_util::future::{select, Either};
                                    let response = match select(
                                        Box::pin(transcribe(audio)),
                                        Box::pin(eval.recv::<VoiceEvent>()),
                                    ).await {
                                        Either::Left((Ok(text), _)) => serde_json::json!({"text": text}),
                                        Either::Left((Err(error), _)) => serde_json::json!({"error": error}),
                                        Either::Right((Ok(VoiceEvent::Cancel), _)) => serde_json::json!({}),
                                        Either::Right(_) => break,
                                    };
                                    if eval.send(response).is_err() { break; }
                                }
                            }
                        }
                    });
                },
                "음성 입력 켜기"
            }
            span { id: "voice-status", role: "status", "aria-live": "polite" }
        }
    }
}
