// Mermaid v11.17.2, MIT licensed; vendored from https://cdn.jsdelivr.net/npm/mermaid@11.17.2/dist/mermaid.min.js.
use dioxus::prelude::*;

const MERMAID_JS: Asset = asset!("/assets/mermaid.min.js");

#[derive(Debug)]
struct Fence<'a> {
    marker: char,
    length: usize,
    info: &'a str,
}

fn indentation(line: &str) -> usize {
    line.bytes().take_while(|&byte| byte == b' ').count()
}

fn opening_fence(line: &str) -> Option<Fence<'_>> {
    let indent = indentation(line);
    if indent > 3 {
        return None;
    }
    let line = &line[indent..];
    let marker = line.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let length = line.chars().take_while(|&c| c == marker).count();
    (length >= 3).then_some(Fence {
        marker,
        length,
        info: line[length..].trim(),
    })
}

fn closes_fence(line: &str, fence: &Fence<'_>) -> bool {
    let indent = indentation(line);
    if indent > 3 {
        return false;
    }
    let line = &line[indent..];
    let count = line.chars().take_while(|&c| c == fence.marker).count();
    count >= fence.length && line[count..].trim().is_empty()
}

fn inline_nodes(text: &str) -> Vec<Element> {
    let mut nodes = Vec::new();
    let mut buf = String::new();
    let mut i = 0;
    while i < text.len() {
        let rest = &text[i..];
        let marked = [
            ("`", "`", 1u8),
            ("**", "**", 2),
            ("__", "__", 2),
            ("*", "*", 1),
            ("_", "_", 1),
        ]
        .into_iter()
        .find_map(|(open, close, kind)| {
            if !rest.starts_with(open) {
                return None;
            }
            let body = &rest[open.len()..];
            let end = body.find(close)?;
            (end > 0).then_some((open.len(), end, kind))
        });
        if let Some((open_len, end, kind)) = marked {
            if !buf.is_empty() {
                let value = std::mem::take(&mut buf);
                nodes.push(rsx! { "{value}" });
            }
            let value = rest[open_len..open_len + end].to_string();
            nodes.push(match kind {
                1 if rest.starts_with('`') => rsx! { code { "{value}" } },
                1 => rsx! { em { "{value}" } },
                _ => rsx! { strong { "{value}" } },
            });
            i += open_len + end + open_len;
            continue;
        }
        let ch = rest.chars().next().expect("non-empty remainder");
        buf.push(ch);
        i += ch.len_utf8();
    }
    if !buf.is_empty() {
        nodes.push(rsx! { "{buf}" });
    }
    nodes
}

fn inline(text: &str) -> Element {
    rsx! { {inline_nodes(text).into_iter()} }
}

fn render_fence(source: String, language: String, closed: bool) -> Element {
    if closed && language.eq_ignore_ascii_case("mermaid") {
        let loader = format!(
            r#"(() => {{
                const url = {};
                const state = window.__quizloom_mermaid_state || (window.__quizloom_mermaid_state = {{}});
                const fail = (item, message) => {{
                    item.dataset.rendered = 'true';
                    item.dataset.error = 'true';
                    const error = item.querySelector('.chat-mermaid-error');
                    const details = item.querySelector('.chat-mermaid-source');
                    if (error) error.textContent = message;
                    if (details) details.open = true;
                }};
                const renderPending = async () => {{
                    const mermaid = window.mermaid;
                    if (!mermaid) throw new Error('Mermaid runtime unavailable');
                    if (!state.configured) {{
                        mermaid.initialize({{
                            startOnLoad: false,
                            securityLevel: 'strict',
                            theme: 'base',
                            fontFamily: 'system-ui, sans-serif',
                            fontSize: 18,
                            themeVariables: {{
                                darkMode: true, background: '#12151b',
                                fontSize: '18px',
                                primaryColor: '#25344b', primaryTextColor: '#f1f5ff',
                                primaryBorderColor: '#8299bc', lineColor: '#b5c6e0',
                                textColor: '#f1f5ff', secondaryColor: '#243c38',
                                tertiaryColor: '#26283a', edgeLabelBackground: '#1e2839'
                            }},
                            secure: ['securityLevel', 'htmlLabels', 'themeCSS', 'startOnLoad', 'maxTextSize', 'maxEdges', 'suppressErrorRendering'],
                            htmlLabels: false,
                            flowchart: {{ htmlLabels: false, curve: 'linear' }},
                            maxTextSize: 10000,
                            maxEdges: 100,
                            suppressErrorRendering: true
                        }});
                        state.configured = true;
                    }}
                    for (const item of document.querySelectorAll('.chat-mermaid:not([data-rendered]):not([data-rendering])')) {{
                        const code = item.querySelector('.chat-mermaid-source code');
                        if (!code) continue;
                        const source = code.textContent || '';
                        if (source.length > 10000) {{
                            fail(item, '도식이 너무 길어 원문만 표시합니다.');
                            continue;
                        }}
                        if (/%%\{{|^---\s*$/m.test(source)) {{
                            fail(item, '보안상 Mermaid 설정 지시문은 렌더링하지 않습니다.');
                            continue;
                        }}
                        item.dataset.rendering = 'true';
                        const canvas = item.querySelector('.chat-mermaid-canvas');
                        const details = item.querySelector('.chat-mermaid-source');
                        try {{
                            state.nextId = (state.nextId || 0) + 1;
                            const mobile = matchMedia('(max-width: 600px)').matches;
                            const layout = mobile
                                ? source.replace(/^((?:(?:[ \t]*%%[^\n]*|[ \t]*)\r?\n)*[ \t]*(?:flowchart|graph)[ \t]+)LR\b/, '$1TD')
                                : source;
                            const result = await mermaid.render('chat-mermaid-' + state.nextId, layout);
                            if (!item.isConnected) continue;
                            const parsed = new DOMParser().parseFromString(result.svg, 'image/svg+xml');
                            const svg = parsed.documentElement;
                            if (svg.localName !== 'svg' || svg.namespaceURI !== 'http://www.w3.org/2000/svg' || parsed.querySelector('parsererror')) {{
                                throw new Error('Invalid SVG');
                            }}
                            const allowed = new Set(['svg', 'g', 'rect', 'polygon', 'polyline', 'line', 'path', 'circle', 'ellipse', 'text', 'tspan', 'textpath', 'defs', 'marker', 'clippath', 'mask', 'pattern', 'lineargradient', 'radialgradient', 'stop', 'style', 'title', 'desc']);
                            for (const node of [svg, ...Array.from(svg.querySelectorAll('*')).reverse()]) {{
                                if (!allowed.has(node.localName.toLowerCase())) {{
                                    node.remove();
                                    continue;
                                }}
                                if (node.localName.toLowerCase() === 'style' && /@import|url\s*\(\s*['"]?(?!#)|expression\s*\(|javascript:/i.test(node.textContent || '')) {{
                                    node.remove();
                                    continue;
                                }}
                                for (const attr of Array.from(node.attributes)) {{
                                    const name = attr.name.toLowerCase();
                                    if (name.startsWith('on') || name === 'href' || name === 'xlink:href' || name === 'src' ||
                                        /(?:url\s*\(\s*['"]?(?!#)|javascript\s*:|data\s*:)/i.test(attr.value) ||
                                        (name === 'style' && /expression\s*\(/i.test(attr.value))) {{
                                        node.removeAttribute(attr.name);
                                    }}
                                }}
                            }}
                            const diagram = document.importNode(svg, true);
                            const natural = Math.ceil(svg.viewBox.baseVal.width) || 320;
                            diagram.removeAttribute('style');
                            diagram.removeAttribute('height');
                            const inlineWidth = () => {{
                                const available = Math.max(1, canvas.clientWidth - 16);
                                diagram.style.width = Math.round(Math.max(natural * 0.9, Math.min(natural, available))) + 'px';
                            }};
                            canvas.replaceChildren(diagram);
                            const dialog = item.querySelector('dialog');
                            const viewport = dialog.querySelector('.chat-mermaid-viewport');
                            let drag;
                            viewport.addEventListener('pointerdown', (event) => {{
                                if (event.pointerType !== 'mouse' || event.button !== 0) return;
                                if (event.target !== viewport && !diagram.contains(event.target)) return;
                                event.preventDefault();
                                drag = [event.clientX, event.clientY, viewport.scrollLeft, viewport.scrollTop];
                                viewport.setPointerCapture(event.pointerId);
                                viewport.classList.add('is-dragging');
                            }});
                            viewport.addEventListener('pointermove', (event) => {{
                                if (!drag || !viewport.hasPointerCapture(event.pointerId)) return;
                                viewport.scrollTo(drag[2] + drag[0] - event.clientX, drag[3] + drag[1] - event.clientY);
                            }});
                            viewport.addEventListener('lostpointercapture', () => {{
                                drag = null;
                                viewport.classList.remove('is-dragging');
                            }});
                            let zoom = 1;
                            const setZoom = (value) => {{
                                const fit = Math.max(1, viewport.clientWidth - 16) / natural;
                                zoom = Math.min(Math.max(3, fit), Math.max(Math.min(0.4, fit), value));
                                diagram.style.width = Math.round(natural * zoom) + 'px';
                            }};
                            item.querySelector('[data-diagram-open]').onclick = () => {{
                                viewport.appendChild(diagram);
                                dialog.showModal();
                                setZoom(1);
                                viewport.scrollTo(0, 0);
                            }};
                            dialog.querySelector('[data-diagram-out]').onclick = () => setZoom(zoom / 1.25);
                            dialog.querySelector('[data-diagram-in]').onclick = () => setZoom(zoom * 1.25);
                            dialog.querySelector('[data-diagram-fit]').onclick = () => {{
                                setZoom((viewport.clientWidth - 16) / natural);
                                viewport.scrollTo(0, 0);
                            }};
                            dialog.querySelector('[data-diagram-close]').onclick = () => dialog.close();
                            dialog.addEventListener('close', () => {{
                                canvas.appendChild(diagram);
                                inlineWidth();
                                item.querySelector('[data-diagram-open]').focus();
                            }});
                            item.dataset.rendering = '';
                            item.dataset.rendered = 'true';
                            item.classList.add('is-rendered');
                            inlineWidth();
                            if (details) details.open = false;
                        }} catch (_) {{
                            fail(item, '도식을 렌더링할 수 없어 원문을 표시합니다.');
                        }}
                    }}
                }};
                state.promise ||= new Promise((resolve, reject) => {{
                    const script = document.createElement('script');
                    script.src = url;
                    script.onload = () => resolve(true);
                    script.onerror = () => reject(new Error('Mermaid bundle failed to load'));
                    document.head.appendChild(script);
                }});
                state.promise.then(renderPending).catch(() => {{
                    for (const item of document.querySelectorAll('.chat-mermaid:not([data-rendered])')) {{
                        fail(item, '도식 렌더러를 불러올 수 없어 원문을 표시합니다.');
                    }}
                }});
            }})();"#,
            serde_json::to_string(&MERMAID_JS.to_string()).unwrap_or_else(|_| "\"\"".into())
        );
        rsx! {
            figure {
                class: "chat-mermaid",
                onmounted: move |_| {
                    let _ = document::eval(&loader);
                },
                div { class: "chat-mermaid-canvas", "aria-label": "Mermaid diagram" }
                button { class: "quiz-chip chat-mermaid-open", "data-diagram-open": "", "다이어그램 크게 보기" }
                dialog { class: "chat-mermaid-dialog", "aria-label": "다이어그램 크게 보기",
                    div { class: "chat-mermaid-toolbar",
                        button { class: "quiz-chip", "data-diagram-out": "", "aria-label": "축소", "−" }
                        button { class: "quiz-chip", "data-diagram-in": "", "aria-label": "확대", "+" }
                        button { class: "quiz-chip", "data-diagram-fit": "", "너비 맞춤" }
                        button { class: "quiz-chip", "data-diagram-close": "", "닫기" }
                    }
                    div { class: "chat-mermaid-viewport", tabindex: "0", "aria-label": "스크롤 가능한 다이어그램" }
                }
                div { class: "chat-mermaid-error", role: "status" }
                details { class: "chat-mermaid-source", open: true,
                    summary { "Mermaid 원문" }
                    pre { code { "{source}" } }
                }
            }
        }
    } else {
        rsx! { pre { code { "{source}" } } }
    }
}

fn table_cells(line: &str) -> Vec<String> {
    let line = line.trim().strip_prefix('|').unwrap_or(line.trim());
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' if chars.peek() == Some(&'|') => { chars.next(); cell.push('|'); }
            '|' => cells.push(std::mem::take(&mut cell).trim().to_owned()),
            _ => cell.push(ch),
        }
    }
    if !line.ends_with('|') || !cell.is_empty() {
        cells.push(cell.trim().to_owned());
    }
    cells
}

fn table_header(lines: &[&str]) -> Option<(Vec<String>, Vec<&'static str>)> {
    let [head, separator, ..] = lines else { return None };
    if !head.contains('|') { return None; }
    let headings = table_cells(head);
    let delimiters = table_cells(separator);
    if headings.is_empty() || headings.len() != delimiters.len() { return None; }
    let alignment = delimiters.iter().map(|cell| {
        let left = cell.starts_with(':');
        let right = cell.ends_with(':');
        let dashes = cell.trim_start_matches(':').trim_end_matches(':');
        if dashes.is_empty() || !dashes.bytes().all(|b| b == b'-')
            || cell.len() != dashes.len() + usize::from(left) + usize::from(right) {
            return None;
        }
        Some(match (left, right) {
            (true, true) => "center",
            (_, true) => "right",
            _ => "left",
        })
    }).collect::<Option<Vec<_>>>()?;
    Some((headings, alignment))
}

#[component]
fn ChatTable(headings: Vec<String>, alignment: Vec<&'static str>, rows: Vec<Vec<String>>) -> Element {
    rsx! {
        div { class: "md-table", tabindex: "0", role: "region", "aria-label": "가로로 스크롤할 수 있는 표",
            onmounted: move |_| {
                let _ = document::eval(r#"
                    for (const table of document.querySelectorAll('.chat-markdown .md-table:not([data-scroll-ready])')) {
                        table.dataset.scrollReady = '';
                        let origin;
                        table.addEventListener('pointerdown', event => {
                            if (event.pointerType !== 'mouse' || event.button !== 0 ||
                                table.scrollWidth <= table.clientWidth || event.target.closest('a, button')) return;
                            if (event.clientY - table.getBoundingClientRect().top >= table.clientHeight) return;
                            origin = [event.clientX, table.scrollLeft];
                        });
                        table.addEventListener('pointermove', event => {
                            if (!origin || event.pointerType !== 'mouse') return;
                            if (!event.buttons) { origin = undefined; delete table.dataset.dragging; return; }
                            const delta = event.clientX - origin[0];
                            if (Math.abs(delta) < 5 && !table.hasAttribute('data-dragging')) return;
                            if (!table.hasPointerCapture(event.pointerId)) {
                                table.setPointerCapture(event.pointerId);
                                window.getSelection()?.removeAllRanges();
                            }
                            table.dataset.dragging = '';
                            table.scrollLeft = origin[1] - delta;
                        });
                        for (const type of ['pointerup', 'pointercancel', 'pointerleave', 'lostpointercapture']) {
                            table.addEventListener(type, () => { origin = undefined; delete table.dataset.dragging; });
                        }
                    }
                "#);
            },
            table {
                thead { tr {
                    for (cell, align) in headings.iter().zip(&alignment) {
                        th { scope: "col", style: "text-align: {align}", {inline(cell)} }
                    }
                } }
                tbody {
                    for row in &rows {
                        tr {
                            for (column, align) in alignment.iter().enumerate() {
                                td { style: "text-align: {align}", {inline(row.get(column).map_or("", String::as_str))} }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn markdown_blocks(text: &str) -> Vec<Element> {
    let lines: Vec<&str> = text.lines().collect();
    let mut blocks = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.trim().is_empty() {
            i += 1;
            continue;
        }
        if let Some(fence) = opening_fence(line) {
            let language = fence.info.split_whitespace().next().unwrap_or("").to_string();
            i += 1;
            let mut code = String::new();
            let mut closed = false;
            while i < lines.len() {
                if closes_fence(lines[i], &fence) {
                    closed = true;
                    i += 1;
                    break;
                }
                code.push_str(lines[i]);
                code.push('\n');
                i += 1;
            }
            blocks.push(render_fence(code, language, closed));
            continue;
        }
        if let Some((headings, alignment)) = table_header(&lines[i..]) {
            i += 2;
            let mut rows = Vec::new();
            while i < lines.len() && lines[i].contains('|')
                && opening_fence(lines[i]).is_none()
                && heading(lines[i].trim_start()).is_none()
                && list_item(lines[i]).is_none()
                && table_header(&lines[i..]).is_none()
            {
                rows.push(table_cells(lines[i]));
                i += 1;
            }
            blocks.push(rsx! { ChatTable { headings, alignment, rows } });
            continue;
        }
        let trimmed = line.trim_start();
        if let Some((level, title)) = heading(trimmed) {
            let title = title.to_string();
            blocks.push(match level {
                1 => rsx! { h1 { {inline(&title)} } },
                2 => rsx! { h2 { {inline(&title)} } },
                3 => rsx! { h3 { {inline(&title)} } },
                4 => rsx! { h4 { {inline(&title)} } },
                5 => rsx! { h5 { {inline(&title)} } },
                _ => rsx! { h6 { {inline(&title)} } },
            });
            i += 1;
            continue;
        }
        if list_item(line).is_some() {
            let mut items = Vec::new();
            while i < lines.len() {
                if let Some(item) = list_item(lines[i]) {
                    items.push(item.to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            blocks.push(rsx! {
                ul { for item in items { li { {inline(&item)} } } }
            });
            continue;
        }
        let mut paragraph = line.trim().to_string();
        i += 1;
        while i < lines.len()
            && !lines[i].trim().is_empty()
            && opening_fence(lines[i]).is_none()
            && heading(lines[i].trim_start()).is_none()
            && list_item(lines[i]).is_none()
            && table_header(&lines[i..]).is_none()
        {
            paragraph.push(' ');
            paragraph.push_str(lines[i].trim());
            i += 1;
        }
        blocks.push(rsx! { p { {inline(&paragraph)} } });
    }
    blocks
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.chars().take_while(|&c| c == '#').count();
    if !(1..=6).contains(&level)
        || !line.as_bytes().get(level).is_some_and(u8::is_ascii_whitespace)
    {
        return None;
    }
    Some((level, line[level..].trim()))
}

fn list_item(line: &str) -> Option<&str> {
    let line = line.trim_start();
    for prefix in ["- ", "* ", "+ "] {
        if let Some(text) = line.strip_prefix(prefix) {
            return Some(text);
        }
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    if digits > 0 {
        let rest = &line[digits..];
        if let Some(item) = rest.strip_prefix(". ").or_else(|| rest.strip_prefix(") ")) {
            return Some(item);
        }
    }
    None
}

#[component]
pub fn ChatText(text: String) -> Element {
    rsx! {
        div { class: "md chat-markdown",
            {markdown_blocks(&text).into_iter()}
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{closes_fence, heading, list_item, opening_fence};

    #[test]
    fn table_header_validates_alignment_and_preserves_escaped_pipes() {
        use super::{table_cells, table_header};
        let (cells, align) = table_header(&["| `a\\|b` | 역할 |", "| :---: | ---: |"]).unwrap();
        assert_eq!(cells, ["`a|b`", "역할"]);
        assert_eq!(align, ["center", "right"]);
        assert_eq!(table_cells(" 값 | "), ["값"]);
        assert!(table_header(&["A | B", "---"]).is_none());
        assert!(table_header(&["A | B", "--- | ::---"]).is_none());
    }

    #[test]
    fn recognizes_mermaid_fences_but_not_partial_or_indented_fences() {
        let open = opening_fence("  ```mermaid").unwrap();
        assert_eq!(open.info, "mermaid");
        assert!(closes_fence("   ```", &open));
        assert!(!closes_fence("    ```", &open));
        assert!(opening_fence("    ```mermaid").is_none());
        assert!(opening_fence("```mermaid").is_some());
    }

    #[test]
    fn recognizes_headings_and_both_list_forms() {
        assert_eq!(heading("### Diagram"), Some((3, "Diagram")));
        assert!(heading("####### Not a heading").is_none());
        assert_eq!(list_item("- unordered"), Some("unordered"));
        assert_eq!(list_item("12. ordered"), Some("ordered"));
    }
}
