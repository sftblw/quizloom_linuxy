use dioxus::prelude::*;
mod chat;
mod diagram;
mod voice;
mod settings;
use chat::ChatOverlay;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

const BANK_JSON: &str = include_str!("../assets/sample_questions.json");
pub(crate) const NOTES_MD: &str = include_str!("../assets/sample_notes.md");
pub(crate) const EXAM_TITLE: &str = "정보처리기사";
const MAIN_CSS: Asset = asset!("/assets/main.css");

const ROUNDS: &[(&str, &str)] = &[
    ("sample-01", "연습 1회차"),
    ("sample-02", "연습 2회차"),
];

pub(crate) const EXAM_ROUNDS: &[&str] = &{
    let mut ids = [""; ROUNDS.len()];
    let mut i = 0;
    while i < ids.len() {
        ids[i] = ROUNDS[i].0;
        i += 1;
    }
    ids
};

const SUBJECTS: &[(u8, &str)] = &[
    (1, "소프트웨어 설계"),
    (2, "소프트웨어 개발"),
    (3, "데이터베이스 구축"),
    (4, "프로그래밍 언어 활용"),
    (5, "정보시스템 구축 관리"),
];

// ---------------------------------------------------------------- data model

#[derive(Deserialize, Clone)]
struct Question {
    id: String,
    round: String,
    subject: u8,
    #[allow(dead_code)]
    topic: Option<String>,
    prompt: String,
    pre: Option<String>,
    choices: Vec<String>,
    answer: u8,
    explanation: String,
    fig: bool,
}

static BANK: LazyLock<Vec<Question>> = LazyLock::new(|| {
    serde_json::from_str(BANK_JSON).expect("valid sample_questions.json")
});

fn bank() -> &'static Vec<Question> {
    &BANK
}

fn find_question(qid: &str) -> Option<&'static Question> {
    static BY_ID: LazyLock<HashMap<&'static str, &'static Question>> = LazyLock::new(|| {
        bank().iter().map(|q| (q.id.as_str(), q)).collect()
    });
    BY_ID.get(qid).copied()
}

fn question_number(qid: &str) -> usize {
    let Some(q) = find_question(qid) else { return 0 };
    bank()
        .iter()
        .filter(|x| x.round == q.round)
        .position(|x| x.id == q.id)
        .map(|p| p + 1)
        .unwrap_or(0)
}

pub(crate) fn round_label(key: &str) -> &'static str {
    ROUNDS
        .iter()
        .find_map(|(id, label)| (*id == key).then_some(*label))
        .expect("known practice round")
}

pub(crate) fn subject_label(key: u8) -> &'static str {
    SUBJECTS
        .iter()
        .find_map(|(id, label)| (*id == key).then_some(*label))
        .expect("known practice subject")
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct QStat {
    attempts: u32,
    wrong: u32,
    last_ok: bool,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct Session {
    title: String,
    queue: Vec<String>,
    idx: usize,
    picks: Vec<i8>,
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Default)]
pub struct AppState {
    session: Option<Session>,
    stats: BTreeMap<String, QStat>,
    total_answered: u32,
    total_correct: u32,
    streak: u32,
    best_streak: u32,
    #[serde(default)]
    chat: Vec<chat::Convo>,
}

#[derive(Clone, PartialEq)]
enum Screen {
    Home,
    Settings,
    Quiz,
    Result,
    Notes,
    Stats,
}

// ---------------------------------------------------------------- persistence

async fn load_state() -> Option<AppState> {
    let mut ev = document::eval(
        "const v = localStorage.getItem('quizloom'); dioxus.send(v);",
    );
    match ev.recv::<Option<String>>().await {
        Ok(Some(raw)) => serde_json::from_str(&raw).ok(),
        _ => None,
    }
}

pub fn persist(s: &AppState) {
    if let Ok(json) = serde_json::to_string(s) {
        let ev = document::eval(
            "const data = await dioxus.recv();\n\
             try { localStorage.setItem('quizloom', data); } catch (e) {}",
        );
        let _ = ev.send(json);
    }
}

// ---------------------------------------------------------------- helpers

fn start_session(state: &mut AppState, title: String, ids: Vec<String>) {
    let picks = vec![-1i8; ids.len()];
    state.session = Some(Session {
        title,
        queue: ids,
        idx: 0,
        picks,
    });
}

fn questions_in_round(round: &str) -> impl Iterator<Item = &'static Question> + '_ {
    bank().iter().filter(move |q| q.round == round)
}

fn weighted_sample(pool: Vec<(String, f32)>, k: usize, seed: u64) -> Vec<String> {
    let mut rng = seed | 1;
    let mut pool = pool;
    let mut out = Vec::new();
    while out.len() < k && !pool.is_empty() {
        let total: f32 = pool.iter().map(|p| p.1.max(0.01)).sum();
        rng = rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let r = ((rng >> 11) as f64 / (1u64 << 53) as f64) as f32 * total;
        let mut acc = 0.0f32;
        let mut pick = pool.len() - 1;
        for (i, p) in pool.iter().enumerate() {
            acc += p.1.max(0.01);
            if r <= acc {
                pick = i;
                break;
            }
        }
        out.push(pool.remove(pick).0);
    }
    out
}

fn session_answers(sess: &Session) -> impl Iterator<Item = (&'static Question, Option<bool>)> + '_ {
    sess.queue.iter().zip(&sess.picks).filter_map(|(id, &pick)| {
        let q = find_question(id)?;
        Some((q, (pick >= 0).then_some(pick as u8 == q.answer)))
    })
}

#[derive(Default)]
struct SubjectScore {
    total: usize,
    answered: usize,
    correct: usize,
}

fn subject_scores(sess: &Session) -> BTreeMap<u8, SubjectScore> {
    let mut scores = BTreeMap::<_, SubjectScore>::new();
    for (q, answer) in session_answers(sess) {
        let score = scores.entry(q.subject).or_default();
        score.total += 1;
        if let Some(ok) = answer {
            score.answered += 1;
            score.correct += ok as usize;
        }
    }
    scores
}

// ---------------------------------------------------------------- inline markdown

pub fn inline_nodes(text: &str) -> Vec<Element> {
    let mut nodes = Vec::new();
    let mut buf = String::new();
    let mut i = 0usize;
    while i < text.len() {
        let rest = &text[i..];
        if rest.starts_with('`') {
            if let Some(end) = rest[1..].find('`') {
                if !buf.is_empty() {
                    let t = buf.clone();
                    buf.clear();
                    nodes.push(rsx! { "{t}" });
                }
                let code = rest[1..1 + end].to_string();
                nodes.push(rsx! { code { "{code}" } });
                i += end + 2;
                continue;
            }
        }
        if rest.starts_with("**") {
            if let Some(end) = rest[2..].find("**") {
                if !buf.is_empty() {
                    let t = buf.clone();
                    buf.clear();
                    nodes.push(rsx! { "{t}" });
                }
                let strong = rest[2..2 + end].to_string();
                nodes.push(rsx! { strong { "{strong}" } });
                i += end + 4;
                continue;
            }
        }
        let c = rest.chars().next().unwrap();
        buf.push(c);
        i += c.len_utf8();
    }
    if !buf.is_empty() {
        nodes.push(rsx! { "{buf}" });
    }
    nodes
}

fn md_blocks(text: &str) -> Vec<Element> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out: Vec<Element> = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let l = lines[i];
        if l.trim().is_empty() {
            i += 1;
            continue;
        }
        if l.trim_start().starts_with("```") {
            let mut code = String::new();
            i += 1;
            while i < lines.len() && !lines[i].trim_start().starts_with("```") {
                code.push_str(lines[i]);
                code.push('\n');
                i += 1;
            }
            i += 1;
            out.push(rsx! { pre { code { "{code}" } } });
            continue;
        }
        if l.starts_with('#') {
            let lvl = l.chars().take_while(|c| *c == '#').count();
            let t = l[lvl..].trim().to_string();
            out.push(match lvl {
                1 => rsx! { h1 { {inline_nodes(&t).into_iter()} } },
                2 => rsx! { h2 { {inline_nodes(&t).into_iter()} } },
                3 => rsx! { h3 { {inline_nodes(&t).into_iter()} } },
                _ => rsx! { h4 { {inline_nodes(&t).into_iter()} } },
            });
            i += 1;
            continue;
        }
        if l.starts_with('|') {
            let mut rows: Vec<Vec<String>> = Vec::new();
            while i < lines.len() && lines[i].starts_with('|') {
                let row = lines[i].trim().trim_matches('|');
                let is_sep = row
                    .chars()
                    .all(|c| c == '-' || c == ':' || c == ' ' || c == '|');
                if !is_sep {
                    let cells: Vec<String> = row
                        .split('|')
                        .map(|c| c.trim().to_string())
                        .collect();
                    rows.push(cells);
                }
                i += 1;
            }
            if let Some(head) = rows.first() {
                let head_cells: Vec<Element> = head
                    .iter()
                    .map(|c| rsx! { th { {inline_nodes(c).into_iter()} } })
                    .collect();
                let body_rows: Vec<Element> = rows
                    .iter()
                    .skip(1)
                    .map(|r| {
                        rsx! {
                            tr {
                                for c in r.iter() {
                                    td { {inline_nodes(c).into_iter()} }
                                }
                            }
                        }
                    })
                    .collect();
                out.push(rsx! {
                    div { class: "md-table",
                        table {
                            thead { tr { {head_cells.into_iter()} } }
                            tbody { {body_rows.into_iter()} }
                        }
                    }
                });
            }
            continue;
        }
        if l.starts_with("- ") || l.starts_with("* ") {
            let mut items: Vec<Element> = Vec::new();
            while i < lines.len()
                && (lines[i].starts_with("- ") || lines[i].starts_with("* "))
            {
                let t = lines[i][2..].to_string();
                items.push(rsx! { li { {inline_nodes(&t).into_iter()} } });
                i += 1;
            }
            out.push(rsx! { ul { {items.into_iter()} } });
            continue;
        }
        let mut para = String::new();
        while i < lines.len()
            && !lines[i].trim().is_empty()
            && !lines[i].starts_with('#')
            && !lines[i].starts_with('|')
            && !lines[i].starts_with("- ")
            && !lines[i].starts_with("* ")
            && !lines[i].trim_start().starts_with("```")
        {
            para.push_str(lines[i].trim());
            para.push(' ');
            i += 1;
        }
        let p = para.trim().to_string();
        out.push(rsx! { p { {inline_nodes(&p).into_iter()} } });
    }
    out
}

// ---------------------------------------------------------------- app

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut state = use_signal(AppState::default);
    let mut screen = use_signal(|| Screen::Home);
    let chat_active = use_signal(|| None);
    let mut ready = use_signal(|| false);
    let chat_configured = chat::configured();

    use_future(move || async move {
        settings::load().await;
        if let Some(mut s) = load_state().await {
            s.chat.retain(|c| !c.msgs.is_empty());
            state.set(s);
        }
        let resume = state
            .peek()
            .session
            .as_ref()
            .map(|s| s.idx < s.queue.len())
            .unwrap_or(false);
        if resume {
            screen.set(Screen::Quiz);
        }
        ready.set(true);
    });

    let question_id = if chat_configured && screen() == Screen::Quiz {
        state.read().session.as_ref().and_then(|s| s.queue.get(s.idx)).cloned()
    } else {
        None
    };

    rsx! {
        document::Link { rel: "stylesheet", href: MAIN_CSS }
        document::Link { rel: "icon", href: asset!("/assets/favicon.svg") }
        document::Meta { name: "viewport", content: "width=device-width, initial-scale=1, viewport-fit=cover" }
        if !ready() {
            div { class: "boot", "불러오는 중…" }
        } else {
            match screen() {
                Screen::Home => rsx! { Home { state, screen, chat_active } },
                Screen::Settings => rsx! { settings::Settings { screen } },
                Screen::Quiz => rsx! { Quiz { state, screen } },
                Screen::Result => rsx! { ResultView { state, screen } },
                Screen::Notes => rsx! { NotesView { screen } },
                Screen::Stats => rsx! { StatsView { state, screen } },
            }
            if chat_configured && screen() != Screen::Settings {
                ChatOverlay { state, active: chat_active, question_id }
            }
        }
    }
}

// ---------------------------------------------------------------- home

#[component]
fn Home(mut state: Signal<AppState>, mut screen: Signal<Screen>, chat_active: Signal<Option<chat::ChatTarget>>) -> Element {
    let mut confirm_reset = use_signal(|| false);
    let s = state.read();
    let wrong_n = s
        .stats
        .values()
        .filter(|x| x.wrong > 0 && !x.last_ok)
        .count();
    let resume = s
        .session
        .as_ref()
        .filter(|x| x.idx < x.queue.len())
        .map(|x| (x.title.clone(), x.idx + 1, x.queue.len()));
    let total = bank().len();
    let quick_size = EXAM_ROUNDS
        .iter()
        .map(|round| questions_in_round(round).count())
        .max()
        .unwrap_or(0);

    let mut start = move |title: String, ids: Vec<String>| {
        let mut st = state.write();
        start_session(&mut st, title, ids);
        persist(&st);
        drop(st);
        screen.set(Screen::Quiz);
    };

    rsx! {
        div { class: "screen home",
            header { class: "hero",
                div { class: "hero-kicker", "{EXAM_TITLE} · 학습용 예제" }
                h1 { "quizloom_linuxy" }
                div { class: "hero-sub", "{EXAM_ROUNDS.len()}회차 · 총 {total}문항" }
            }

            if let Some((title, idx, len)) = resume {
                div { class: "card resume",
                    div { class: "resume-head", "이어서 계속하기" }
                    div { class: "resume-title", "{title}" }
                    div { class: "resume-sub", "{idx} / {len} 문항 · 마지막 위치에서 재개" }
                    button {
                        class: "btn primary wide",
                        onclick: move |_| screen.set(Screen::Quiz),
                        "이어 풀기"
                    }
                }
            }

            button { class: "btn", disabled: state.read().chat.iter().any(|c| c.pending),
                onclick: move |_| screen.set(Screen::Settings), "AI · 음성 설정"
            }
            if chat::configured() {
                button { class: "btn wide",
                    onclick: move |_| chat::open_chat(state, chat_active, true, None),
                    "AI 문제 만들기"
                }
            }
            if confirm_reset() {
                div { class: "card reset-confirm", role: "group", "aria-label": "데이터 초기화 확인",
                    p { "학습 기록, 대화와 서비스 설정을 모두 삭제합니다. 되돌릴 수 없습니다." }
                    button { class: "btn", onclick: move |_| confirm_reset.set(false), "취소" }
                    button { class: "btn primary",
                        onclick: move |_| {
                            let empty = AppState::default();
                            persist(&empty);
                            settings::reset();
                            state.set(empty);
                            confirm_reset.set(false);
                        },
                        "모두 삭제"
                    }
                }
            } else {
                button { class: "btn", onclick: move |_| confirm_reset.set(true), "데이터 초기화" }
            }

            div { class: "grid2",
                button {
                    class: "tile",
                    disabled: quick_size == 0,
                    onclick: move |_| {
                        let mut entropy = [0; 8];
                        getrandom::fill(&mut entropy).expect("platform random source");
                        let seed = u64::from_ne_bytes(entropy);
                        let pool = {
                            let st = state.read();
                            bank()
                                .iter()
                                .map(|q| {
                                    let w = match st.stats.get(&q.id) {
                                        Some(s) if s.wrong > 0 && !s.last_ok => 6.0,
                                        Some(s) if s.attempts > 0 => 1.0,
                                        _ => 2.0,
                                    };
                                    (q.id.clone(), w)
                                })
                                .collect()
                        };
                        let ids = weighted_sample(pool, quick_size, seed);
                        start(format!("빠른 연습 {}문항", ids.len()), ids);
                    },
                    div { class: "tile-emoji", "⚡" }
                    div { class: "tile-title", "빠른 연습 {quick_size}문항" }
                    div { class: "tile-sub", "취약·미학습 우선 랜덤" }
                }
                button {
                    class: "tile",
                    disabled: wrong_n == 0,
                    onclick: move |_| {
                        let ids: Vec<String> = {
                            let st = state.read();
                            let mut wrong: Vec<_> = st.stats.iter()
                                .filter(|(_, x)| x.wrong > 0 && !x.last_ok)
                                .collect();
                            wrong.sort_by_key(|(_, x)| std::cmp::Reverse(x.wrong));
                            wrong.into_iter().map(|(id, _)| id.clone()).collect()
                        };
                        start(format!("오답 복습 {}문항", ids.len()), ids);
                    },
                    div { class: "tile-emoji", "🔁" }
                    div { class: "tile-title", "오답 복습" }
                    div { class: "tile-sub", "{wrong_n}문항 대기" }
                }
                button {
                    class: "tile",
                    onclick: move |_| screen.set(Screen::Notes),
                    div { class: "tile-emoji", "📘" }
                    div { class: "tile-title", "핵심 요약" }
                    div { class: "tile-sub", "과목별 압축 정리" }
                }
                button {
                    class: "tile",
                    onclick: move |_| screen.set(Screen::Stats),
                    div { class: "tile-emoji", "📊" }
                    div { class: "tile-title", "학습 통계" }
                    div { class: "tile-sub", "정답률 · 연속 정답" }
                }
            }

            section { class: "section",
                div { class: "section-head", "회차별 연습" }
                div { class: "list",
                    for &(key, label) in ROUNDS {
                        button {
                            key: "{key}",
                            class: "row",
                            onclick: move |_| {
                                let ids = questions_in_round(key).map(|q| q.id.clone()).collect();
                                start(label.into(), ids);
                            },
                            div { class: "row-main",
                                div { class: "row-title", "{label}" }
                                div { class: "row-sub", "{questions_in_round(key).count()}문항" }
                            }
                            div { class: "row-arrow", "›" }
                        }
                    }
                }
            }

            footer { class: "foot", "진행 상황은 이 기기에 자동 저장" }
        }
    }
}

// ---------------------------------------------------------------- quiz

#[component]
fn Quiz(mut state: Signal<AppState>, mut screen: Signal<Screen>) -> Element {
    let s = state.read();
    let Some(sess) = s.session.as_ref() else {
        return rsx! { div { class: "screen", "진행 중인 세션이 없습니다." } };
    };
    if sess.idx >= sess.queue.len() {
        return rsx! { div { class: "screen", "완료된 세션" } };
    }
    let Some(q) = find_question(&sess.queue[sess.idx]) else {
        return rsx! { div { class: "screen", "문제를 찾을 수 없습니다." } };
    };
    let picked = sess.picks[sess.idx];
    let len = sess.queue.len();
    let pos = sess.idx + 1;
    let correct = session_answers(sess).filter(|(_, answer)| *answer == Some(true)).count();

    let mut choose = move |c: usize| {
        let mut st = state();
        let (idx, qid) = match st.session.as_ref() {
            Some(x) if x.idx < x.queue.len() => (x.idx, x.queue[x.idx].clone()),
            _ => return,
        };
        if st.session.as_ref().map(|x| x.picks[idx]).unwrap_or(-1) >= 0 {
            return;
        }
        if let Some(x) = st.session.as_mut() {
            x.picks[idx] = c as i8;
        }
        let ok = find_question(&qid).map(|q| c as u8 == q.answer).unwrap_or(false);
        {
            let e = st.stats.entry(qid).or_default();
            e.attempts += 1;
            if ok {
                e.last_ok = true;
                st.total_correct += 1;
                st.streak += 1;
                st.best_streak = st.best_streak.max(st.streak);
            } else {
                e.wrong += 1;
                e.last_ok = false;
                st.streak = 0;
            }
            st.total_answered += 1;
        }
        state.set(st.clone());
        persist(&st);
    };

    let next = move |_| {
        let mut st = state();
        let mut finished = false;
        if let Some(x) = st.session.as_mut() {
            x.idx += 1;
            finished = x.idx >= x.queue.len();
        }
        state.set(st.clone());
        persist(&st);
        if finished {
            screen.set(Screen::Result);
        }
    };

    let prev = move |_| {
        let mut st = state();
        if let Some(x) = st.session.as_mut() {
            if x.idx > 0 {
                x.idx -= 1;
            }
        }
        state.set(st.clone());
        persist(&st);
    };

    let quit = move |_| {
        screen.set(Screen::Home);
    };

    rsx! {
        div { class: "screen quiz",
            div { class: "topbar",
                button { class: "icon-btn", onclick: quit, "✕" }
                div { class: "topbar-title", "{sess.title}" }
                div { class: "topbar-pos", "{pos} / {len}" }
            }
            div { class: "progress",
                div { class: "progress-bar", style: "width: {pos as f32 / len as f32 * 100.0}%" }
            }

            div { class: "qmeta",
                span { class: "badge", "{subject_label(q.subject)}" }
                span { class: "badge ghost", "{round_label(&q.round)}" }
                span { class: "badge ghost", "정답 {correct}" }
            }

            div { class: "qbody",
                p { class: "prompt", {inline_nodes(&q.prompt).into_iter()} }
                if let Some(pre) = &q.pre {
                    pre { class: "qpre", "{pre}" }
                }
            }

            div { class: "choices",
                for (i, c) in q.choices.iter().enumerate() {
                    {
                        let revealed = picked >= 0;
                        let is_pick = picked == i as i8;
                        let is_answer = q.answer == i as u8;
                        let cls = if revealed && is_answer {
                            "choice correct"
                        } else if revealed && is_pick {
                            "choice wrong"
                        } else if is_pick {
                            "choice picked"
                        } else {
                            "choice"
                        };
                        rsx! {
                            button {
                                class: "{cls}",
                                disabled: revealed,
                                onclick: move |_| choose(i),
                                span { class: "mark", "{i + 1}" }
                                span { class: "choice-text", {inline_nodes(c).into_iter()} }
                            }
                        }
                    }
                }
            }

            if picked >= 0 {
                {
                    let ok = picked as u8 == q.answer;
                    rsx! {
                        div { class: if ok { "feedback ok" } else { "feedback bad" },
                            div { class: "feedback-head",
                                if ok { "정답입니다" } else { "오답 · 정답 {q.answer + 1}번" }
                            }
                            div { class: "feedback-body", {inline_nodes(&q.explanation).into_iter()} }
                        }
                    }
                }
            }

            div { class: "quiz-foot",
                button {
                    class: "btn ghost",
                    disabled: sess.idx == 0,
                    onclick: prev,
                    "이전"
                }
                if picked >= 0 {
                    button { class: "btn primary", onclick: next,
                        if pos == len { "결과 보기" } else { "다음 문제" }
                    }
                } else {
                    div { class: "hint", "보기를 눌러 정답 확인" }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- result

#[component]
fn ResultView(mut state: Signal<AppState>, mut screen: Signal<Screen>) -> Element {
    let s = state.read();
    let Some(sess) = s.session.as_ref() else {
        return rsx! { div { class: "screen", "결과가 없습니다." } };
    };
    let scores = subject_scores(sess);
    let correct: usize = scores.values().map(|score| score.correct).sum();
    let answered: usize = scores.values().map(|score| score.answered).sum();
    let wrong_count = answered - correct;
    let total = sess.queue.len();
    let pct = if total > 0 {
        correct as f32 / total as f32 * 100.0
    } else {
        0.0
    };
    let wrong_questions = || {
        session_answers(sess).filter_map(|(q, answer)| (answer == Some(false)).then_some(q))
    };

    let retry = move |_| {
        let mut st = state();
        if let Some(x) = st.session.as_mut() {
            x.idx = 0;
            for p in x.picks.iter_mut() {
                *p = -1;
            }
        }
        state.set(st.clone());
        persist(&st);
        screen.set(Screen::Quiz);
    };

    let home = move |_| screen.set(Screen::Home);

    let review_wrong = move |_| {
        let mut st = state.write();
        if let Some(sess) = &st.session {
            let ids: Vec<_> = session_answers(sess)
                .filter_map(|(q, answer)| (answer == Some(false)).then(|| q.id.clone()))
                .collect();
            start_session(&mut st, format!("오답 복습 {}문항", ids.len()), ids);
            persist(&st);
            drop(st);
            screen.set(Screen::Quiz);
        }
    };

    rsx! {
        div { class: "screen result",
            div { class: "result-hero",
                div { class: "result-score", "{correct} / {total}" }
                div { class: "result-pct", "정답률 {pct:.1}%" }
                div { class: "result-note", "{total}문항 중 {answered}문항 응답" }
            }

            div { class: "card",
                div { class: "stat-row", style: "flex-wrap: wrap",
                    for (&subject, score) in &scores {
                        div { class: "stat",
                            key: "{subject}",
                            style: "flex-basis: 7rem",
                            div { class: "stat-v", "{score.correct}/{score.total}" }
                            div { class: "stat-k", "{subject_label(subject)}" }
                        }
                    }
                }
            }

            if wrong_count > 0 {
                div { class: "card",
                    div { class: "card-title", "틀린 문항 {wrong_count}개" }
                    div { class: "wrong-list",
                        for q in wrong_questions() {
                            div { class: "wrong-item",
                                key: "{q.id}",
                                div { class: "wrong-num", "{question_number(&q.id)}" }
                                div { class: "wrong-text", {inline_nodes(&q.prompt).into_iter()} }
                            }
                        }
                    }
                    button { class: "btn ghost wide", onclick: review_wrong, "틀린 문항만 다시 풀기" }
                }
            }

            div { class: "result-actions",
                button { class: "btn primary wide", onclick: retry, "같은 세트 다시 풀기" }
                button { class: "btn ghost wide", onclick: home, "홈으로" }
            }
        }
    }
}

// ---------------------------------------------------------------- notes

#[component]
fn NotesView(mut screen: Signal<Screen>) -> Element {
    rsx! {
        div { class: "screen notes",
            div { class: "topbar",
                button { class: "icon-btn", onclick: move |_| screen.set(Screen::Home), "‹" }
                div { class: "topbar-title", "핵심 요약" }
                div { class: "topbar-pos" }
            }
            div { class: "md",
                {md_blocks(NOTES_MD).into_iter()}
            }
        }
    }
}

// ---------------------------------------------------------------- stats

#[component]
fn StatsView(mut state: Signal<AppState>, mut screen: Signal<Screen>) -> Element {
    let s = state.read();
    let acc = if s.total_answered > 0 {
        s.total_correct as f32 / s.total_answered as f32 * 100.0
    } else {
        0.0
    };
    let mut confirm = use_signal(|| false);

    let reset = move |_| {
        state.set(AppState::default());
        persist(&AppState::default());
        confirm.set(false);
    };

    let rounds = EXAM_ROUNDS.iter().map(|&key| {
        let (done, total) = questions_in_round(key).fold((0, 0), |(done, total), q| {
            let answered = s.stats.get(&q.id).is_some_and(|x| x.attempts > 0);
            (done + answered as usize, total + 1)
        });
        (key, done, total)
    });

    let mut weak: Vec<_> = s
        .stats
        .iter()
        .filter(|(_, x)| x.wrong > 0 && !x.last_ok)
        .filter_map(|(id, x)| find_question(id).map(|q| (q, x.wrong)))
        .collect();
    weak.sort_by_key(|(_, n)| std::cmp::Reverse(*n));

    rsx! {
        div { class: "screen stats",
            div { class: "topbar",
                button { class: "icon-btn", onclick: move |_| screen.set(Screen::Home), "‹" }
                div { class: "topbar-title", "학습 통계" }
                div { class: "topbar-pos" }
            }
            div { class: "card",
                div { class: "stat-row",
                    div { class: "stat", div { class: "stat-v", "{s.total_answered}" }, div { class: "stat-k", "총 응답" } }
                    div { class: "stat", div { class: "stat-v", "{acc:.1}%" }, div { class: "stat-k", "정답률" } }
                    div { class: "stat", div { class: "stat-v", "{s.streak}" }, div { class: "stat-k", "현재 연속" } }
                }
                div { class: "stat-row",
                    div { class: "stat", div { class: "stat-v", "{s.best_streak}" }, div { class: "stat-k", "최고 연속 정답" } }
                    div { class: "stat", div { class: "stat-v", "{s.total_correct}" }, div { class: "stat-k", "누적 정답" } }
                    div { class: "stat", div { class: "stat-v", "{weak.len()}" }, div { class: "stat-k", "복습 대기" } }
                }
            }

            section { class: "section",
                div { class: "section-head", "회차별 진행" }
                div { class: "list",
                    for (k, done, total) in rounds {
                        div { class: "row static",
                            div { class: "row-main",
                                div { class: "row-title", "{round_label(k)}" }
                                div { class: "mini-progress",
                                    div { class: "mini-bar", style: "width: {done as f32 / total.max(1) as f32 * 100.0}%" }
                                }
                            }
                            div { class: "row-arrow", "{done}/{total}" }
                        }
                    }
                }
            }

            if !weak.is_empty() {
                section { class: "section",
                    div { class: "section-head", "복습 대기 문항" }
                    div { class: "list",
                        for (q, n) in weak {
                            div { class: "row static",
                                div { class: "row-main",
                                    div { class: "row-title small", {inline_nodes(&q.prompt).into_iter()} }
                                }
                                div { class: "row-arrow", "{n}회 오답" }
                            }
                        }
                    }
                }
            }

            div { class: "card",
                if confirm() {
                    div { class: "confirm-row",
                        span { "모든 기록을 지울까요?" }
                        button { class: "btn danger", onclick: reset, "초기화" }
                        button { class: "btn ghost", onclick: move |_| confirm.set(false), "취소" }
                    }
                } else {
                    button { class: "btn ghost wide", onclick: move |_| confirm.set(true), "기록 초기화" }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn sample_bank_supports_distinct_complete_practice_rounds() {
        assert!(!bank().is_empty());
        assert_eq!(EXAM_ROUNDS.iter().collect::<BTreeSet<_>>().len(), EXAM_ROUNDS.len());

        let mut ids = BTreeSet::new();
        let mut seen_subjects = BTreeSet::new();
        for q in bank() {
            assert!(!q.id.trim().is_empty() && ids.insert(q.id.as_str()), "{}", q.id);
            assert!(EXAM_ROUNDS.contains(&q.round.as_str()), "{}", q.id);
            assert!(SUBJECTS.iter().any(|(id, _)| *id == q.subject), "{}", q.id);
            seen_subjects.insert(q.subject);
            assert!(!q.prompt.trim().is_empty(), "{}", q.id);
            assert!(!q.explanation.trim().is_empty(), "{}", q.id);
            assert!(!q.fig, "{} relies on an external figure", q.id);

            let choices: BTreeSet<_> = q.choices.iter().map(|c| c.trim()).collect();
            assert!(choices.len() > 1 && choices.len() == q.choices.len(), "{}", q.id);
            assert!(!choices.contains(""), "{}", q.id);
            assert!(q.choices.len() <= i8::MAX as usize + 1, "{}", q.id);
            assert!((q.answer as usize) < q.choices.len(), "{}", q.id);
        }
        assert_eq!(
            seen_subjects,
            SUBJECTS.iter().map(|(id, _)| *id).collect::<BTreeSet<_>>()
        );

        for round in EXAM_ROUNDS {
            assert!(!round.trim().is_empty() && questions_in_round(round).next().is_some());
            for (index, q) in questions_in_round(round).enumerate() {
                assert_eq!(question_number(&q.id), index + 1, "{}", q.id);
            }
        }
    }

    #[test]
    fn practice_scores_distinguish_wrong_and_unanswered_items() {
        let q = &bank()[0];
        let mut state = AppState::default();
        start_session(&mut state, "연습".into(), vec![q.id.clone()]);
        let session = state.session.as_mut().unwrap();
        for (pick, expected) in [(-1, (0, 0, 1)), (i8::from(q.answer == 0), (0, 1, 1)),
                                  (q.answer as i8, (1, 1, 1))] {
            session.picks[0] = pick;
            let scores = subject_scores(session);
            let score = &scores[&q.subject];
            assert_eq!((score.correct, score.answered, score.total), expected);
        }
    }
}
