use dioxus::signals::ReadableExt;
use futures_util::StreamExt;
use rig_core::{
    completion::{AssistantMessage, CompletionRequest, CompletionResponse, Message, ToolDefinition},
    error::ProviderError,
    message::{StopReason, ToolChoice, ToolResultContent},
    providers::openai::{responses_api::wire::Responses, wire::OPENAI, OpenAIConfig},
    streaming::{Item, PartKind, StreamEvent},
    tool::feedback::{arguments_refusal, unknown_tool_feedback},
    Model,
};
use rig_reqwest::ReqwestClient;
use serde_json::{json, Value};

use super::{study_tools, REPLY_TOKENS};

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn http_client() -> Result<reqwest::Client, String> {
    use std::{
        sync::{Arc, LazyLock},
        time::Duration,
    };

    static CLIENT: LazyLock<Result<reqwest::Client, String>> = LazyLock::new(|| {
        // Reuse Android's ring backend and the public roots used by the app's other client.
        let roots = rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        #[allow(deprecated, reason = "Android uses the NDK-compatible ring backend, without AWS-LC")]
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .map_err(|err| format!("연결 실패: {err}"))?
            .with_root_certificates(roots)
            .with_no_client_auth();
        reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .timeout(Duration::from_secs(150))
            .build()
            .map_err(|err| format!("연결 실패: {err}"))
    });
    CLIENT.clone()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn http_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder().build().map_err(|err| format!("연결 실패: {err}"))
}

fn responses_model() -> Result<Model<Responses>, String> {
    let transport = ReqwestClient::from(http_client()?);

    let dialect = OPENAI;
    if !super::configured() {
        return Err("AI 서비스가 설정되지 않았어요.".into());
    }
    let prefs = crate::settings::SERVICES.peek();
    Ok(OpenAIConfig::with_key(&dialect, prefs.ai_key.clone())
        .with_base_url(format!("{}/", prefs.base.trim_end_matches('/')))
        .connect(transport)
        .responses(prefs.model.clone()))
}

fn completion_request(messages: Vec<Value>, max_tokens: u32) -> CompletionRequest {
    let mut instructions = String::new();
    let mut history = Vec::with_capacity(messages.len());
    for mut message in messages {
        let text = match message.get_mut("content").map(Value::take) {
            Some(Value::String(text)) => text,
            _ => String::new(),
        };
        match message["role"].as_str() {
            Some("system" | "developer") => {
                if !instructions.is_empty() {
                    instructions.push_str("\n\n");
                }
                instructions.push_str(&text);
            }
            Some("assistant") => history.push(Message::assistant(text)),
            _ => history.push(Message::user(text)),
        }
    }
    let request = CompletionRequest::from(history)
        .temperature(0.6)
        .max_tokens(u64::from(max_tokens))
        .additional_params(json!({ "store": false, "reasoning": { "effort": "none" } }));
    if instructions.is_empty() {
        request
    } else {
        request.preamble(instructions)
    }
}

fn provider_error(error: ProviderError) -> String {
    if let Some(status) = error.provider_response_status().filter(|status| !status.is_success()) {
        return format!("서버 오류 HTTP {status}");
    }
    match error {
        ProviderError::ProviderResponse(_) => {
            let payload = error.provider_response_json().ok().flatten().unwrap_or_default();
            let message = payload.pointer("/response/error/message")
                .or_else(|| payload.pointer("/error/message"))
                .or_else(|| payload.get("message"))
                .and_then(Value::as_str)
                .unwrap_or("응답 생성 실패");
            format!("서버 오류: {message}")
        }
        ProviderError::Truncated => "응답이 완료되기 전에 연결이 종료됨".into(),
        ProviderError::Http(_) => format!("연결 실패: {error}"),
        ProviderError::Json(_) => format!("응답 파싱 실패: {error}"),
        _ => format!("응답 처리 실패: {error}"),
    }
}

fn response_text(response: CompletionResponse) -> Result<String, String> {
    if let Some(error) = response.error.as_deref() {
        return Err(format!("서버 오류: {error}"));
    }
    let text = response.text();
    if text.trim().is_empty() {
        return Err("빈 응답".into());
    }
    Ok(text)
}

pub(super) async fn rig_call(messages: Vec<Value>, max_tokens: u32) -> Result<String, String> {
    let response = responses_model()?
        .call(completion_request(messages, max_tokens))
        .await
        .map_err(provider_error)?;
    response_text(response)
}

pub(super) async fn rig_stream(
    messages: Vec<Value>,
    mut on_delta: impl FnMut(Option<&str>) -> bool,
) -> Result<String, String> {
    const MAX_TOOL_ROUNDS: usize = 4;
    const MAX_TOOL_CALLS: usize = 12;

    let tools = study_tools::definitions()
        .into_iter()
        .map(serde_json::from_value)
        .collect::<Result<Vec<ToolDefinition>, _>>()
        .map_err(|error| format!("학습 도구 정의 오류: {error}"))?;
    let model = responses_model()?;
    let mut request = completion_request(messages, REPLY_TOKENS).tools(tools);
    let mut rounds = 0;
    let mut calls_left = MAX_TOOL_CALLS;

    loop {
        let can_call = rounds < MAX_TOOL_ROUNDS && calls_left > 0;
        if !can_call {
            // Keep the definitions so Rig still encodes past calls and results as native items.
            request.tool_choice = Some(ToolChoice::None);
        }
        let mut stream = model.stream(request.clone()).map_err(provider_error)?;
        let mut tool_round = false;
        while let Some(item) = stream.next().await {
            let keep_streaming = match item.map_err(provider_error)? {
                Item::Event(StreamEvent::Start { kind: PartKind::ToolCall, .. }) if !tool_round => {
                    tool_round = true;
                    on_delta(None)
                }
                Item::Event(StreamEvent::Text { text, .. }) if !tool_round => on_delta(Some(&text)),
                _ => continue,
            };
            if !keep_streaming {
                return Err("대화가 삭제됨".into());
            }
        }
        let response = stream.finish().await.map_err(provider_error)?;
        let stop = response.stop();
        match &stop {
            StopReason::Length => return Err("서버 오류: 응답 생성 실패".into()),
            StopReason::Error(error) | StopReason::Aborted(error) => {
                return Err(format!("서버 오류: {error}"));
            }
            _ => {}
        }

        let calls = response.tool_calls().count();
        let mut raw_calls = response.raw["output"].as_array().into_iter().flatten().filter(|item| {
            matches!(item["type"].as_str(), Some("function_call" | "custom_tool_call"))
        });
        // Rig drops nameless calls and generates local IDs for missing or repeated call IDs.
        // Do not execute a call we cannot match to a provider result slot.
        if raw_calls.clone().count() > calls
            || raw_calls.any(|item| item["status"] == "incomplete")
            || response.unfinished_calls().next().is_some()
            || response.tool_calls().any(|call| call.id.is_local())
        {
            return Err("서버 오류: 학습 도구 호출 형식이 올바르지 않음".into());
        }
        if calls == 0 {
            if tool_round || stop == StopReason::ToolUse {
                return Err("서버 오류: 학습 도구 호출 형식이 올바르지 않음".into());
            }
            return response_text(response);
        }
        if !can_call || calls > calls_left {
            return Err("학습 도구 호출 한도를 초과함".into());
        }

        let results = response.tool_calls().map(|call| {
            let name = call.function.name.as_str();
            let refusal = match request.tools.iter().find(|tool| tool.name.as_str() == name) {
                Some(tool) => arguments_refusal(&tool.parameters, call),
                None => Some(unknown_tool_feedback(name, request.tools.iter().map(|tool| tool.name.as_str()))),
            };
            let value = match refusal {
                Some(error) => json!({ "error": error }),
                None => study_tools::run(name, &call.function.arguments_value()),
            };
            let is_error = value.get("error").is_some();
            let mut result = call.result(vec![ToolResultContent::Json { value }]);
            result.is_error = is_error;
            result
        }).collect();
        let turn = AssistantMessage::new(response.choice)
            .with_origin(response.origin)
            .with_stop(stop);
        request.chat_history.push(Message::Assistant(turn).into());
        request.chat_history.push(Message::tool_results(results).into());
        rounds += 1;
        calls_left -= calls;
    }
}
