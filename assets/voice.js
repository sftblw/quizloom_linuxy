const { native, vadPath, asrUrl, asrKey } = await dioxus.recv();
if (typeof asrUrl !== 'string' || !asrUrl.startsWith('https://')) return;
const button = document.getElementById('voice-toggle');
const status = document.getElementById('voice-status');
const page = button?.closest('.chat-page');
if (!page?.parentElement || !status) return;

const base = new URL(vadPath.replace(/\/?$/, '/'), document.baseURI).href;
const preferenceKey = 'quizloom-voice-enabled';
let enabled = localStorage.getItem(preferenceKey) === 'true', capture, request, nativeFlight = false;
const setStatus = text => { status.textContent = text; };
const busy = () => page.dataset.chatBusy === 'true';
const current = session => capture === session && enabled && !document.hidden && page.isConnected;
const listening = () => busy() ? 'AI 응답 중에는 음성 입력을 건너뛰어요.' : '듣고 있어요. 인식되면 자동으로 보내요.';
const stopTracks = stream => stream?.getTracks().forEach(track => track.stop());

function loadScript(file) {
    return new Promise((resolve, reject) => {
        const script = document.createElement('script');
        script.src = base + file;
        script.onload = resolve;
        script.onerror = () => { script.remove(); reject(new Error('음성 감지 모델을 불러오지 못했어요.')); };
        document.head.append(script);
    });
}
function loadVad() {
    return window.quizloomVad ??= (async () => {
        if (!window.ort) await loadScript('ort.wasm.min.js');
        if (!window.vad) await loadScript('bundle.min.js');
        return window.vad.MicVAD;
    })().catch(error => { delete window.quizloomVad; throw error; });
}

function wavBytes(samples) {
    const bytes = new Uint8Array(44 + samples.length * 2);
    const view = new DataView(bytes.buffer);
    bytes.set([82, 73, 70, 70], 0); // RIFF
    view.setUint32(4, bytes.length - 8, true);
    bytes.set([87, 65, 86, 69, 102, 109, 116, 32], 8); // WAVEfmt
    view.setUint32(16, 16, true);
    view.setUint16(20, 1, true);
    view.setUint16(22, 1, true);
    view.setUint32(24, 16000, true);
    view.setUint32(28, 32000, true);
    view.setUint16(32, 2, true);
    view.setUint16(34, 16, true);
    bytes.set([100, 97, 116, 97], 36); // data
    view.setUint32(40, samples.length * 2, true);
    for (let i = 0; i < samples.length; i++) {
        const sample = Math.max(-1, Math.min(1, samples[i]));
        view.setInt16(44 + i * 2, sample * (sample < 0 ? 32768 : 32767), true);
    }
    return bytes;
}

function cancelRecognition() {
    const job = request;
    if (!job || job.cancelled) return;
    job.cancelled = true;
    if (nativeFlight) dioxus.send({ kind: 'cancel' });
    else job.controller?.abort();
}
async function recognize(samples, session) {
    if (!current(session) || busy() || request || nativeFlight) return;
    const job = request = {};
    setStatus('음성을 인식하고 있어요…');
    let timeout;
    try {
        const wav = wavBytes(samples);
        let result;
        if (native) {
            let binary = '';
            for (let i = 0; i < wav.length; i += 8192) binary += String.fromCharCode(...wav.subarray(i, i + 8192));
            nativeFlight = true;
            try {
                dioxus.send({ kind: 'audio', audio: btoa(binary) });
                result = await dioxus.recv();
            } finally { nativeFlight = false; }
        } else {
            const form = new FormData();
            form.append('file', new Blob([wav], { type: 'audio/wav' }), 'speech.wav');
            job.controller = new AbortController();
            timeout = setTimeout(() => job.controller.abort(), 60000);
            const headers = asrKey ? { Authorization: `Bearer ${asrKey}` } : {};
            const response = await fetch(asrUrl, { method: 'POST', headers, body: form, signal: job.controller.signal });
            if (!response.ok) throw new Error(`음성 인식 서버 오류 (${response.status})`);
            result = await response.json();
        }
        if (job.cancelled || !current(session) || busy()) return;
        if (result.error) throw new Error(result.error);
        const text = typeof result.text === 'string' ? result.text.trim() : '';
        if (!text) throw new Error('말소리를 찾지 못했어요.');
        dioxus.send({ kind: 'transcript', text });
        setStatus(listening());
    } catch (error) {
        if (!job.cancelled && current(session) && !busy()) {
            setStatus(error?.name === 'AbortError' ? '음성 인식 시간이 초과됐어요.' : error?.message || '음성 인식에 실패했어요.');
        }
    } finally {
        clearTimeout(timeout);
        request = undefined;
    }
}

function suspend() {
    const session = capture;
    capture = undefined;
    cancelRecognition();
    if (!session) return;
    clearTimeout(session.limit);
    stopTracks(session.stream);
    void session.detector?.destroy();
    void session.context?.close();
}
async function start() {
    if (capture || !enabled || document.hidden || !page.isConnected) return;
    const session = capture = {};
    setStatus('마이크를 준비하고 있어요…');
    try {
        if (!navigator.mediaDevices?.getUserMedia) throw new Error('이 환경에서는 마이크를 사용할 수 없어요.');
        session.context = new AudioContext();
        const resumed = session.context.resume();
        const stream = await navigator.mediaDevices.getUserMedia({ audio: {
            channelCount: 1, echoCancellation: true, noiseSuppression: true, autoGainControl: true,
        } });
        if (!current(session)) { stopTracks(stream); return; }
        session.stream = stream;
        await resumed;
        const MicVAD = await loadVad();
        if (!current(session)) return;
        const clearSpeech = () => {
            const eligible = session.eligible;
            session.eligible = false;
            clearTimeout(session.limit);
            return eligible;
        };
        const detector = await MicVAD.new({
            model: 'v5', audioContext: session.context, startOnLoad: false,
            baseAssetPath: base, onnxWASMBasePath: base,
            ortConfig: ort => { ort.env.wasm.numThreads = 1; },
            redemptionMs: 3000, minSpeechMs: 600, preSpeechPadMs: 500,
            submitUserSpeechOnPause: true,
            getStream: async () => stream,
            pauseStream: async () => {},
            resumeStream: async () => stream,
            onSpeechStart: () => { session.eligible = current(session) && !busy() && !request; },
            onSpeechRealStart: () => {
                session.limit = setTimeout(async () => {
                    if (!current(session)) return;
                    await session.detector.pause();
                    if (current(session)) await session.detector.start();
                }, 60000);
            },
            onVADMisfire: clearSpeech,
            onSpeechEnd: audio => { if (clearSpeech()) void recognize(audio, session); },
        });
        if (!current(session)) { await detector.destroy(); return; }
        session.detector = detector;
        await detector.start();
        if (current(session)) setStatus(listening());
    } catch (error) {
        if (!current(session)) return;
        suspend();
        setStatus(`마이크를 사용할 수 없어요: ${error?.message || error}`);
    }
}
const updateToggle = () => {
    button.setAttribute('aria-pressed', String(enabled));
    button.textContent = enabled ? '음성 입력 끄기' : '음성 입력 켜기';
};
const toggle = () => {
    enabled = !enabled;
    localStorage.setItem(preferenceKey, String(enabled));
    updateToggle();
    if (enabled) void start();
    else { suspend(); setStatus(''); }
};
const visibility = () => {
    if (document.hidden) suspend();
    else void start();
};
button.addEventListener('click', toggle);
document.addEventListener('visibilitychange', visibility);
await new Promise(resolve => {
    const observer = new MutationObserver(() => {
        if (!page.isConnected) {
            observer.disconnect();
            enabled = false;
            suspend();
            button.removeEventListener('click', toggle);
            document.removeEventListener('visibilitychange', visibility);
            resolve();
        } else if (capture?.detector) {
            if (busy()) { capture.eligible = false; cancelRecognition(); }
            setStatus(listening());
        }
    });
    observer.observe(page.parentElement, { childList: true });
    observer.observe(page, { attributes: true, attributeFilter: ['data-chat-busy'] });
    updateToggle();
    void start();
});
