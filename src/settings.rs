use crate::Screen;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
pub(crate) struct Services {
    pub base: String,
    pub model: String,
    pub asr: String,
    #[serde(skip)]
    pub ai_key: String,
    #[serde(skip)]
    pub asr_key: String,
}

pub(crate) static SERVICES: GlobalSignal<Services> = Signal::global(Services::build);

fn endpoint(s: &str) -> bool {
    let Ok(url) = reqwest::Url::parse(s) else { return false };
    s.starts_with("https://") && url.host_str().is_some() && url.username().is_empty()
        && url.password().is_none() && url.query().is_none() && url.fragment().is_none()
}

impl Services {
    fn build() -> Self {
        Self {
            base: option_env!("QUIZLOOM_AI_BASE_URL").unwrap_or_default().trim().into(),
            model: option_env!("QUIZLOOM_AI_MODEL").unwrap_or_default().trim().into(),
            asr: option_env!("QUIZLOOM_ASR_URL").unwrap_or_default().trim().into(),
            ai_key: option_env!("QUIZLOOM_AI_KEY").unwrap_or_default().trim().into(),
            asr_key: option_env!("QUIZLOOM_ASR_KEY").unwrap_or_default().trim().into(),
        }
    }

    pub fn ai_enabled(&self) -> bool { endpoint(&self.base) && !self.model.is_empty() }
    pub fn voice_enabled(&self) -> bool { self.ai_enabled() && endpoint(&self.asr) }

    fn validate(&self) -> Result<(), &'static str> {
        if (!self.base.is_empty() || !self.model.is_empty()) && !self.ai_enabled() {
            return Err("AI 주소와 모델명을 함께 입력하거나 둘 다 비워 주세요.");
        }
        if !self.asr.is_empty() && !endpoint(&self.asr) {
            return Err("음성 인식 주소를 확인하세요. HTTPS 전체 경로가 필요합니다.");
        }
        Ok(())
    }

    fn retain_keys(&mut self, previous: &Self) {
        if self.base == previous.base && self.ai_key.is_empty() {
            self.ai_key.clone_from(&previous.ai_key);
        }
        if self.asr == previous.asr && self.asr_key.is_empty() {
            self.asr_key.clone_from(&previous.asr_key);
        }
    }
}

pub(crate) async fn load() {
    let mut ev = document::eval("let value = null; try { value = localStorage.getItem('quizloom-services'); } catch {} dioxus.send(value);");
    if let Ok(Some(raw)) = ev.recv::<Option<String>>().await {
        if let Ok(mut prefs) = serde_json::from_str::<Services>(&raw) {
            if prefs.validate().is_ok() {
                prefs.retain_keys(&Services::build());
                *SERVICES.write() = prefs;
            }
        }
    }
}

pub(crate) fn reset() {
    *SERVICES.write() = Services::build();
    crate::chat::reset_discovery();
    let _ = document::eval("localStorage.removeItem('quizloom-services'); localStorage.removeItem('quizloom-voice-enabled');");
}

#[component]
pub(crate) fn Settings(mut screen: Signal<Screen>) -> Element {
    let prefs = SERVICES.read();
    let mut error = use_signal(|| "");
    let hint = |key: &str| if key.is_empty() { "선택 사항" } else { "설정됨 · 빈칸이면 유지" };
    rsx! {
        section { class: "screen settings",
            button { class: "btn", onclick: move |_| screen.set(Screen::Home), "‹ 홈" }
            h1 { "AI · 음성 설정" }
            p { "주소와 모델명은 기기에 저장됩니다. 입력한 키는 앱을 닫거나 새로고침하면 사라집니다. 주소를 바꾸면 기존 키가 해제됩니다." }
            form { autocomplete: "off", onsubmit: move |event| {
                event.prevent_default();
                let values = event.values();
                let field = |key: &str| values.iter().find_map(|(name, v)| match v {
                    dioxus::html::FormValue::Text(s) if name == key => Some(s.trim().to_owned()),
                    _ => None,
                }).unwrap_or_default();
                let mut next = Services { base: field("base"), model: field("model"), asr: field("asr"),
                    ai_key: field("ai_key"), asr_key: field("asr_key") };
                if let Err(msg) = next.validate() { error.set(msg); return; }
                next.retain_keys(&SERVICES.peek());
                let ev = document::eval("const value = await dioxus.recv(); localStorage.setItem('quizloom-services', value);");
                let _ = ev.send(serde_json::to_string(&next).unwrap());
                *SERVICES.write() = next;
                crate::chat::reset_discovery();
                screen.set(Screen::Home);
            },
                div { class: "card",
                    h2 { "AI · Responses API" }
                    label { "API 기본 주소" input { name: "base", value: "{prefs.base}", placeholder: "https://example.org/v1" } }
                    label { "모델명" input { name: "model", value: "{prefs.model}", placeholder: "모델 ID" } }
                    label { "AI 키" input { name: "ai_key", r#type: "password", autocomplete: "new-password", placeholder: hint(&prefs.ai_key) } }
                }
                div { class: "card",
                    h2 { "음성 인식 · ASR" }
                    label { "전사 요청 주소" input { name: "asr", value: "{prefs.asr}", placeholder: "https://example.org/v1/audio/transcriptions" } }
                    label { "ASR 키" input { name: "asr_key", r#type: "password", autocomplete: "new-password", placeholder: hint(&prefs.asr_key) } }
                }
                p { "인증 정보나 쿼리가 없는 HTTPS 주소만 사용하세요. 대화와 음성은 지정한 서버로 전송됩니다." }
                if !error().is_empty() { p { role: "alert", "{error}" } }
                button { class: "btn primary wide", r#type: "submit", "저장" }
                button { class: "btn wide", r#type: "button", onclick: move |_| { reset(); screen.set(Screen::Home); }, "입력한 키 삭제 · 빌드 기본값 복원" }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn keys_are_not_persisted_or_forwarded_to_changed_servers() {
        let old = Services { base: "https://one.test/v1".into(), model: "m".into(), asr: "https://speech.test/transcribe".into(), ai_key: "private-ai".into(), asr_key: "private-asr".into() };
        let json = serde_json::to_string(&old).unwrap();
        assert!(!json.contains("private"));
        let mut s: Services = serde_json::from_str(&json).unwrap();
        s.base = "https://two.test/v1".into();
        s.retain_keys(&old);
        assert!(s.ai_key.is_empty());
        assert_eq!(s.asr_key, old.asr_key);
        assert!(s.voice_enabled());
        for address in ["http://one.test", "https://token@one.test", "https://one.test/?key=x", "https://one.test/#x"] {
            s.asr = address.into();
            assert!(s.validate().is_err());
        }
    }
}
