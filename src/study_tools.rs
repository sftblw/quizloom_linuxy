use serde_json::{json, Value};
use crate::{bank, find_question, question_number, subject_label, Question, EXAM_ROUNDS, EXAM_TITLE, NOTES_MD};

const ARCHIVE: &str = "앱에 포함된 연습문제 (공식 출제 통계 아님)";

pub(super) fn definitions() -> Vec<Value> {
    vec![
        json!({"name":"search_past_exams", "description":"앱의 연습문제를 문항 ID 또는 키워드로 검색. round는 선택적 회차 ID.",
            "parameters":{"type":"object","properties":{"query":{"type":"string"},"round":{"type":"string"}},"required":["query"],"additionalProperties":false}}),
        json!({"name":"exam_scope", "description":"앱의 학습 노트와 연습 회차 확인. 공식 시험 범위가 아님.",
            "parameters":{"type":"object","properties":{},"additionalProperties":false}}),
        json!({"name":"exam_trends", "description":"연습문제에서 topic 키워드가 등장한 문항 수를 회차별로 확인. 실제 출제 빈도가 아님.",
            "parameters":{"type":"object","properties":{"topic":{"type":"string"}},"additionalProperties":false}}),
    ]
}

fn terms(query: &str) -> Vec<String> {
    query.split(|c: char| !(c.is_alphanumeric() || matches!(c, '/' | '.' | '_' | '-')))
        .map(|word| word.trim_matches(['.', '-', '_']))
        .filter(|word| !word.is_empty())
        .take(6).map(str::to_lowercase).collect()
}

fn contains(haystack: &str, term: &str) -> bool {
    let boundary = |c: char| !c.is_ascii_alphanumeric() && !matches!(c, '_' | '-');
    haystack.match_indices(term).any(|(index, _)| !term.is_ascii() || (
        haystack[..index].chars().next_back().is_none_or(boundary) &&
        haystack[index + term.len()..].chars().next().is_none_or(boundary)
    ))
}

fn match_score(q: &Question, words: &[String]) -> u16 {
    let prompt = q.prompt.to_lowercase();
    let pre = q.pre.as_deref().unwrap_or_default().to_lowercase();
    let answer = q.choices.get(usize::from(q.answer)).map(|s| s.to_lowercase()).unwrap_or_default();
    let topic = q.topic.as_deref().unwrap_or_default().to_lowercase();
    let explanation = q.explanation.to_lowercase();
    words.iter().map(|word| {
        if contains(&topic, word) || contains(&prompt, word) || contains(&pre, word) { 4 }
        else if contains(&answer, word) { 3 }
        else if contains(&explanation, word) { 1 }
        else { 0 }
    }).sum()
}

fn question(q: &Question) -> Value {
    json!({"id":q.id, "round":q.round,
        "number":question_number(&q.id),
        "subject":subject_label(q.subject), "topic":q.topic,
        "prompt":q.prompt, "context":q.pre, "choices":q.choices,
        "correct_choice":q.answer + 1, "explanation":q.explanation, "has_figure":q.fig})
}

fn search(query: &str, round: Option<&str>) -> Value {
    if query.chars().count() > 160 { return json!({"error":"160자 이내의 명령어·키워드로 검색하세요."}); }
    if round.is_some_and(|r| !EXAM_ROUNDS.contains(&r)) {
        return json!({"error":"연습문제에 없는 회차입니다.", "available_rounds":EXAM_ROUNDS,"source":ARCHIVE});
    }
    let words = terms(query);
    if words.is_empty() { return json!({"error":"명령어, 키워드 또는 문항 ID가 필요합니다."}); }
    let eligible = |q: &Question| EXAM_ROUNDS.contains(&q.round.as_str()) && round.is_none_or(|r| q.round == r);
    if let Some(q) = find_question(query).filter(|q| eligible(q)) {
        return json!({"source":ARCHIVE,"matches":[question(q)]});
    }
    let mut ranked: Vec<_> = bank().iter().filter(|q| eligible(q)).filter_map(|q| {
        let score = match_score(q, &words);
        (score > 0).then_some((score, q))
    }).collect();
    ranked.sort_unstable_by(|(a, q1), (b, q2)| b.cmp(a).then(q2.round.cmp(&q1.round)).then(q1.id.cmp(&q2.id)));
    json!({"source":ARCHIVE,"bank_size":bank().len(), "total_matches":ranked.len(),
        "matches":ranked.iter().take(4).map(|(_, q)| question(q)).collect::<Vec<_>>()})
}

fn scope() -> Value {
    json!({"source":ARCHIVE, "exam":EXAM_TITLE, "rounds":EXAM_ROUNDS,
           "notes":NOTES_MD.chars().take(2000).collect::<String>()})
}

fn trends(topic: &str) -> Value {
    let words = terms(topic);
    let mut counts = [0usize; EXAM_ROUNDS.len()];
    for q in bank() {
        if words.is_empty() || match_score(q, &words) > 0 {
            if let Some(i) = EXAM_ROUNDS.iter().position(|r| *r == q.round) {
                counts[i] += 1;
            }
        }
    }
    let rounds = EXAM_ROUNDS.iter().zip(counts).map(|(id,count)| json!({"round":id,"count":count})).collect::<Vec<_>>();
    json!({"source":ARCHIVE, "topic":topic, "rounds":rounds})
}

pub(super) fn run(name: &str, args: &Value) -> Value {
    match name {
        "search_past_exams" => search(args["query"].as_str().unwrap_or_default().trim(), args["round"].as_str()),
        "exam_scope" => scope(),
        "exam_trends" => trends(args["topic"].as_str().unwrap_or_default().trim()),
        _ => json!({"error":"지원하지 않는 학습 도구입니다."}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_uses_round_order_and_one_based_choices() {
        let q = &bank()[0];
        let result = search(&q.id, Some(&q.round));
        let hit = &result["matches"][0];
        assert_eq!(hit["number"], 1);
        assert_eq!(hit["correct_choice"], q.answer + 1);
        assert_eq!(hit["subject"], subject_label(q.subject));
        assert!(search(&q.id, Some(""))["error"].is_string());
    }

    #[test]
    fn counts_cover_the_installed_bank() {
        let result = trends("");
        for row in result["rounds"].as_array().unwrap() {
            assert_eq!(row["count"],bank().iter().filter(|q| q.round == row["round"]).count());
        }
    }
}
