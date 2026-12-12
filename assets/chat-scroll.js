const body = document.querySelector('.chat-page .chat-body');
const flow = body?.querySelector('.chat-flow');
const page = body?.closest('.chat-page');
if (!body || !flow || !page?.parentElement) return;

const heights = new Map();
const estimate = 96;
const overscan = 800;
let pinned = false;
let initial = true;
let lastTop = body.scrollTop;
let lastHeight = body.scrollHeight;
let touch;
let frame = 0;
let lastSent = '';
let snapshot = null;
let finish;
let observed = new Set();
let tree = new Float64Array(1);
let treeCount = 0;

const addHeight = (index, delta) => {
    for (let i = index + 1; i <= treeCount; i += i & -i) tree[i] += delta;
};
const prefix = count => {
    let result = count * estimate;
    for (let i = count; i > 0; i -= i & -i) result += tree[i];
    return result;
};

const rows = () => Array.from(flow.querySelectorAll('[data-chat-index]'));
const total = () => Number(flow.querySelector('[data-chat-total]')?.dataset.chatTotal || 0);
const atBottom = () => body.scrollHeight - body.clientHeight - body.scrollTop <= 2;
const scrollTo = top => {
    body.scrollTop = top;
    lastTop = body.scrollTop;
};
const stopFollowing = () => {
    pinned = false;
    snapshot = null;
};
const trackScroll = () => {
    const top = body.scrollTop;
    if (top === lastTop) return;
    // Virtual rows can shrink the extent and clamp scrollTop without user input.
    if (top < lastTop) {
        if (!atBottom() || body.scrollHeight === lastHeight) pinned = false;
    } else if (!pinned) {
        pinned = atBottom();
    }
    lastTop = top;
    snapshot = null;
};
const schedule = () => {
    if (!frame) frame = requestAnimationFrame(update);
};
const position = row => row.getBoundingClientRect().top - body.getBoundingClientRect().top;
const remember = () => {
    const visible = rows().find(row => row.getBoundingClientRect().bottom > body.getBoundingClientRect().top);
    snapshot = visible ? { index: visible.dataset.chatIndex, top: position(visible) } : null;
};

function update() {
    frame = 0;
    if (!page.isConnected) return;
    trackScroll();
    const current = rows();
    const mounted = new Set(current);
    for (const row of observed) if (!mounted.has(row)) size.unobserve(row);
    observed = mounted;
    const count = total();
    if (count !== treeCount) {
        treeCount = count;
        tree = new Float64Array(count + 1);
        for (const [index, height] of heights) {
            if (index < count) addHeight(index, height - estimate);
            else heights.delete(index);
        }
    }
    for (const row of current) {
        size.observe(row);
        const index = Number(row.dataset.chatIndex);
        const height = row.getBoundingClientRect().height + 8;
        const previous = heights.get(index) ?? estimate;
        if (height !== previous) {
            heights.set(index, height);
            addHeight(index, height - previous);
        }
    }

    if (initial) {
        initial = false;
        const question = flow.querySelector('#chat-last-question')?.parentElement;
        if (question) scrollTo(body.scrollTop + position(question));
        else scrollTo(body.scrollHeight);
        pinned = atBottom();
    } else if (pinned) {
        if (body.scrollHeight > lastHeight && !atBottom()) scrollTo(body.scrollHeight);
    } else if (snapshot) {
        const anchor = current.find(row => row.dataset.chatIndex === snapshot.index);
        if (anchor) scrollTo(body.scrollTop + position(anchor) - snapshot.top);
    }
    lastHeight = body.scrollHeight;

    const spacer = flow.querySelector('[data-chat-total]');
    const origin = spacer ? body.scrollTop + position(spacer) : 0;
    const low = Math.max(0, body.scrollTop - origin - overscan);
    const high = body.scrollTop - origin + body.clientHeight + overscan;
    let start = 0;
    let end = count;
    // Binary searches keep the mounted window proportional to the viewport.
    while (start < end) {
        const mid = (start + end) >>> 1;
        if (prefix(mid + 1) < low) start = mid + 1;
        else end = mid;
    }
    const first = start;
    end = count;
    while (start < end) {
        const mid = (start + end) >>> 1;
        if (prefix(mid) <= high) start = mid + 1;
        else end = mid;
    }
    const range = [first, start, prefix(first), prefix(count) - prefix(start)];
    const encoded = JSON.stringify(range);
    remember();
    if (encoded !== lastSent) {
        lastSent = encoded;
        dioxus.send(range);
    }
}

body.addEventListener('scroll', () => {
    trackScroll();
    schedule();
}, { passive: true });
body.addEventListener('wheel', event => {
    if (!event.ctrlKey && !event.shiftKey && -event.deltaY > Math.abs(event.deltaX)) stopFollowing();
}, { passive: true });
const touchPoint = event => event.touches.length === 1 ? event.touches[0] : null;
body.addEventListener('touchstart', event => { touch = touchPoint(event); }, { passive: true });
body.addEventListener('touchmove', event => {
    const next = touchPoint(event);
    if (touch && next && next.clientY - touch.clientY > Math.abs(next.clientX - touch.clientX)) {
        stopFollowing();
    }
    touch = next;
}, { passive: true });
// A native animated End uses the old scroll extent while rows are being measured.
body.addEventListener('keydown', event => {
    if (event.target !== body || event.altKey || event.ctrlKey || event.metaKey) return;
    if (event.key === 'ArrowUp' || event.key === 'PageUp' || (event.key === ' ' && event.shiftKey)) {
        stopFollowing();
    }
    if (event.shiftKey) return;
    if (event.key !== 'Home' && event.key !== 'End') return;
    event.preventDefault();
    pinned = event.key === 'End';
    snapshot = null;
    scrollTo(pinned ? body.scrollHeight : 0);
    schedule();
});
const size = new ResizeObserver(schedule);
size.observe(body);
const changes = new MutationObserver(schedule);
changes.observe(flow, { childList: true, subtree: true, attributes: true, attributeFilter: ['data-chat-total', 'style'] });
const lifecycle = new MutationObserver(() => {
    if (page.isConnected) return;
    size.disconnect();
    changes.disconnect();
    lifecycle.disconnect();
    if (frame) cancelAnimationFrame(frame);
    finish();
});
lifecycle.observe(page.parentElement, { childList: true });
schedule();
await new Promise(resolve => { finish = resolve; });
