# quizloom_linuxy

## 너도 될 수 있다 리눅스 마스터

리눅스 마스터가 되는 방법을 알아보겠습니다.

일단 기출을 한 회 풀어 봅니다. 어? 이거 왠지 문제만 열심히 풀어도 딸 수 있을 것 같습니다.

두 회쯤 풀면 아까 틀린 놈이 또 나옵니다. 반갑습니다. 또 틀렸습니다.

이놈들만 따로 모아서 자기 전에 폰으로 좀 보고 자면 되겠다 싶어서 만들었습니다. 제가 바이브코딩으로 대충 만들었고요. 대충 만든 걸 어떻게든 폰에서 돌아가게 하느라 Astra님이 힘을 많이 써 주셨습니다.

그렇게 시험 전날 밤, 저는 AI가 짜고 있는 Rust 코드를 보고 고나리질을 열심히 하고 있었습니다.

**근데 시험에 진짜 Rust가 나옴.**

---

`quizloom_linuxy`는 Rust와 Dioxus로 만든 객관식 연습 앱입니다. 서버 없이도 회차별로 풀거나, 아직 안 풀어 본 문제와 자주 틀리는 문제를 섞어 짧게 연습할 수 있습니다. 아까 그놈은 **오답 복습**에 가면 있습니다.

리눅스마스터 2급 2차를 준비하며 직접 만든 **312문항**과 [핵심 요약 노트](assets/notes.md)를 넣었습니다. 공식 기출은 아닙니다.

- 어디부터 공부할지 모르겠다면 진단 문제 32문항
- 시험처럼 한 회씩 풀려면 모의고사 2회, 각 80문항
- 두 회 다 외워 버렸다면 추가 연습 A·B, 각 60문항

버스가 열 정거장 남았다면 **빠른 연습**을 누르세요. 10문항입니다. 한 정거장에 하나씩.

## 화면 미리보기

| 이어 풀기 | 정답과 해설 | 핵심 요약 |
| :---: | :---: | :---: |
| [![진단 문제를 이어 풀 수 있는 홈 화면](screenshots/home.png)](screenshots/home.png) | [![umask 문제의 정답과 해설](screenshots/answer.png)](screenshots/answer.png) | [![파일과 권한을 정리한 요약표](screenshots/notes.png)](screenshots/notes.png) |

| AI 질답 · `chmod 754` 권한 계산 | Mermaid · `vi`에서 `p`와 `P`의 차이 |
| :---: | :---: |
| [![AI가 소유자와 그룹, 기타 사용자의 권한을 표로 설명하는 화면](screenshots/ai-chat.png)](screenshots/ai-chat.png) | [![7번째 줄에서 yy로 복사한 줄이 p와 P에 따라 어디에 붙는지 보여 주는 흐름도](screenshots/mermaid.png)](screenshots/mermaid.png) |

웹 버전을 모바일 크기로 캡처했습니다. 마지막 두 장은 AI를 연결한 개발용 빌드의 실제 대화입니다. 이미지를 누르면 크게 볼 수 있습니다.

## 지원 범위

공식 지원 대상은 **Android**입니다. 웹은 브라우저에서 실행할 수 있지만, 별도 배포나 기기별 호환성 지원은 하지 않습니다. Dioxus에 iOS 빌드 대상도 있지만 이 프로젝트에서는 macOS·Xcode 빌드, 서명, 마이크 권한 설정과 실기기 동작을 검증하지 않았습니다.

여러분의 AI한테 iOS 판으로 만들어달라고 하면 아주 잘 해줄 겁니다.

## 웹에서 실행

최신 안정 Rust와 rustup을 준비하고 프로젝트 루트에서 실행하세요.

```sh
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.10 --locked
cargo test --locked
dx serve --web
```

터미널에 표시된 주소를 엽니다. 배포용 웹 빌드는 `dx build --web --release`입니다. 문제와 정답은 프로그램에 포함되므로 평가용 비밀 시험에는 적합하지 않습니다.

## 다른 시험으로 바꾸기

저는 문제 좀 풀어 보겠다고 앱까지 만들었지만 여러분은 아래 세 군데만 고치시면 됩니다.

1. [src/main.rs](src/main.rs) 상단에서 `EXAM_TITLE`, `ROUNDS`(회차 ID와 이름), `SUBJECTS`(숫자 ID와 과목명)를 수정합니다. 회차·과목마다 한 문항 이상 넣습니다.
2. [assets/questions.json](assets/questions.json)의 배열을 교체합니다. 첫 문항을 양식으로 쓰세요. `round`와 `subject`는 1단계에서 정한 ID입니다. 같은 회차의 문항은 배열 순서대로 번호가 붙습니다. `id`는 전체에서 유일해야 하고, `answer`는 **0부터** 셉니다. 두 번째 보기가 정답이면 `1`입니다. `topic`과 `pre`는 생략해도 됩니다. 외부 그림은 지원하지 않으므로 `fig`는 `false`로 둡니다.
3. [assets/notes.md](assets/notes.md)를 새 시험의 요약 노트로 바꾸고 `cargo test --locked`로 회차·과목 참조, 선택지와 정답을 검사한 뒤 다시 빌드합니다.

학습 기록과 대화는 브라우저 또는 WebView의 localStorage에 시험명별로 저장됩니다. 같은 시험에서 문항을 교체할 때는 새 `id`를 부여하세요. 다른 앱으로 배포할 때는 `Dioxus.toml`의 제목과 앱 식별자도 변경하세요.

## 선택 기능: AI와 음성 입력

`vi`에서 `yy`는 한 줄 복사, `p`는 붙여넣기. 여기까진 저도 외웠습니다.

“그래서 커서가 7번째 줄에 있었으면 복사한 줄은 몇 번째 줄에 들어가는데?”

이런 걸 시험장에 가기 **전에** 물어보시라고 문제 옆에 채팅을 달아 뒀습니다.

누워서 뒹굴거리면서 보고있다면 입력도 귀찮겠죠. 음성인식을 연결하시면 말로도 물어볼 수 있습니다.

기본 빌드에서는 둘 다 꺼져 있습니다. 홈의 **AI · 음성 설정**에서 AI 기본 주소와 모델명을 입력하면 채팅이 열립니다. 음성 입력은 별도의 전사 주소가 필요합니다. 인증이 필요하면 서비스별 키를 `Bearer ` 접두사 없이 입력하세요. 사용자 정보, 쿼리, 프래그먼트가 없는 HTTPS 주소만 허용합니다.

**빌드할 때 주소·모델·키를 지정했다면 APK 설치 직후부터 설정 화면을 거치지 않고 사용할 수 있습니다.** 앱을 다시 열어도 재입력할 필요가 없습니다. 빌드 키 자체는 localStorage에 복사하지 않습니다.

설정에서 직접 입력한 키는 주소와 함께 기기의 localStorage에 암호화 없이 저장됩니다. 공용 기기에서는 개인 키를 저장하지 마세요. 같은 주소에서 키를 비워 저장하면 현재 키가 유지됩니다. 주소를 변경하면 이전 키를 전달하지 않습니다. **빌드 기본값 복원**은 입력한 설정과 음성 토글을 지웁니다. 기존 대화를 다른 서버에서 이어가면 이전 대화 내용도 해당 서버에 전송될 수 있습니다.

개인용 빌드의 초기값은 `dx` 실행 전에 셸 환경 변수로 지정할 수 있습니다. `.env`를 자동으로 읽지 않습니다. 저장된 설정이 빌드 기본값보다 우선하며, 시작 시 주소가 빌드 주소와 일치할 때만 빌드 키를 사용합니다.

| 빌드 환경 변수 | 값 |
| --- | --- |
| `QUIZLOOM_AI_BASE_URL` | 운영자가 관리하는 HTTPS 프록시의 API 루트. 예: `https://example.org/v1` |
| `QUIZLOOM_AI_MODEL` | 프록시에서 허용한 모델 ID. 위 URL과 함께 설정해야 채팅이 표시됩니다. |
| `QUIZLOOM_AI_KEY` | 선택 사항. Responses와 모델 목록 조회에 사용할 Bearer 키. 개인 빌드 전용. |
| `QUIZLOOM_ASR_URL` | 선택 사항. `https://example.org/v1/audio/transcriptions`처럼 전체 경로를 지정합니다. 음성 입력은 채팅 안에서만 동작합니다. |
| `QUIZLOOM_ASR_KEY` | 선택 사항. 음성 전사용 Bearer 키. 개인 빌드 전용. |

AI 프록시는 `POST /responses`의 스트리밍·함수 호출과 일반 응답을 지원해야 합니다. `GET /models`에 문맥 길이가 없으면 16,384토큰을 기준으로 요약합니다. 문제 검색, 노트 조회, 회차별 키워드 집계는 앱에 포함된 자료만 사용합니다. 외부 검색이나 실제 출제 빈도 조사가 아닙니다.

**공개 웹·APK에 빌드 키를 넣지 마세요.** 환경 변수로 넣어도 바이너리에서 추출할 수 있습니다. URL·모델명에도 인증 정보를 넣지 마세요. 공용 서비스 키가 필요하면 서버 측 프록시에서 관리하고 접근 권한과 비용을 제한하세요. 프록시는 포함되지 않습니다. 웹에서는 같은 출처를 권장하며, 교차 출처라면 Authorization 헤더와 OPTIONS를 허용해야 합니다. CORS는 인증이 아닙니다.

채팅을 사용하면 대화, 현재 문제·정답·해설, 요청된 도구 결과와 요약용 내용이 AI 서비스로 전달될 수 있습니다. 음성 토글은 기기에 유지됩니다. 켜진 채로 채팅을 열면 발화 구간을 감지해 ASR로 전송하고 인식한 텍스트를 자동으로 AI에 보냅니다. 마이크에는 HTTPS 또는 localhost 및 사용자 권한이 필요합니다. 로컬 기록 삭제는 서버 기록을 삭제하지 않습니다.

### ASR 서버 입출력 형식

앱이 기기에서 말소리 구간을 잘라 **한 발화당 WAV 파일 하나**를 보냅니다. 실시간 스트리밍이 아닙니다. `QUIZLOOM_ASR_URL`에 지정한 전체 주소로 `POST`하며 요청 제한 시간은 60초입니다.

**요청** — `multipart/form-data`

| 항목 | 형식 |
| --- | --- |
| `file` | `speech.wav` (`audio/wav`). 16 kHz, 모노, 부호 있는 16비트 리틀엔디언 PCM. Base64 문자열이 아닌 파일 바이너리입니다. |
| `response_format` | Android는 `json`을 보냅니다. 웹은 이 필드를 생략하므로 서버 기본 응답도 JSON이어야 합니다. |
| `Authorization` 헤더 | ASR 키가 있을 때만 `Bearer <키>`를 보냅니다. AI 키와 별개입니다. |

앱은 `model`이나 `language`를 보내지 않습니다. 전사 엔진에서 필수로 받는 값이라면 서버나 프록시에서 지정하세요.

Android와 같은 요청을 `curl`로 보내려면 아래처럼 실행합니다. 인증이 필요 없다면 `-H` 줄을 빼세요.

```bash
curl "$QUIZLOOM_ASR_URL" \
  -H "Authorization: Bearer $QUIZLOOM_ASR_KEY" \
  -F 'file=@speech.wav;type=audio/wav' \
  -F 'response_format=json'
```

**성공 응답** — HTTP `200 OK`, `Content-Type: application/json`

```json
{"text":"커서가 7번째 줄에 있었으면 몇 번째 줄에 붙나요?"}
```

앱은 최상위 `text` 문자열의 앞뒤 공백을 제거한 뒤 채팅에 자동 전송합니다. `text`가 없거나 공백뿐이면 전송하지 않습니다. 서버 오류는 HTTP `4xx` 또는 `5xx`로 반환하세요.

## Android (Windows)

Android SDK, NDK, JDK, Python 3, Git Bash가 필요합니다. `ANDROID_HOME`과 `ANDROID_NDK_HOME`을 설치 경로로 설정하세요. `.cargo/config.toml`의 링커 래퍼는 Windows용입니다.

```sh
rustup target add aarch64-linux-android
ndk_bin="$ANDROID_NDK_HOME/toolchains/llvm/prebuilt/windows-x86_64/bin"
export CC_aarch64_linux_android="$ndk_bin/aarch64-linux-android26-clang.cmd"
export AR_aarch64_linux_android="$ndk_bin/llvm-ar.exe"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$PWD/tools/link-arm64.cmd"
# 기본 빌드라면 바로 아래 빌드 명령을 실행합니다.
bash tools/build-android.sh
```

개인용 APK에 서비스 기본값을 넣으려면 위 `bash tools/build-android.sh` 한 줄 대신 아래 명령을 실행하세요. 예시 주소와 모델명을 실제 값으로 바꾸고, 인증이 필요 없는 서비스는 키 입력에서 Enter를 누르세요.

```bash
export QUIZLOOM_AI_BASE_URL=https://example.org/v1
export QUIZLOOM_AI_MODEL=your-model-id
export QUIZLOOM_ASR_URL=https://example.org/v1/audio/transcriptions
read -rsp 'AI key: ' QUIZLOOM_AI_KEY; echo
read -rsp 'ASR key: ' QUIZLOOM_ASR_KEY; echo
export QUIZLOOM_AI_KEY QUIZLOOM_ASR_KEY
bash tools/build-android.sh
unset QUIZLOOM_AI_KEY QUIZLOOM_ASR_KEY
```

빌드 스크립트는 Dioxus가 생성한 프로젝트에 런처 리소스와 마이크 출처 검사를 적용한 뒤 Gradle을 다시 실행합니다. 첫 단계의 APK를 배포하지 마세요. 마이크 권한은 매니페스트에 선언되어 있지만 ASR 미설정 시 녹음 UI는 열리지 않습니다. 배포 서명은 저장소 밖에서 본인 키로 진행하세요.

## 라이선스와 출처

프로젝트 자체 코드와 자체 제작 문항·해설·노트는 [MIT](LICENSE-MIT) 또는 [Apache-2.0](LICENSE-APACHE) 중 선택할 수 있습니다. 다른 사람이 만든 콘텐츠를 추가할 때는 원문·해설·도표별로 수정 및 재배포 권한을 확인하세요. 학습 방식에 참고한 [비공식 리눅스마스터 가이드](https://github.com/jinjin-jara/linux_master_2)의 문제·해설·그림과 KAIT 공식 답안 PDF는 포함하지 않습니다.

번들 파일에는 각각의 조건이 적용됩니다. 배포 시 다음 고지를 유지하세요.

- [Mermaid](assets/MERMAID-LICENSE.txt) — MIT
- [vad-web](assets/vad/vad-web-LICENSE.txt) — ISC, [Silero VAD](assets/vad/silero-vad-LICENSE.txt) — MIT
- [ONNX Runtime Web](assets/vad/onnxruntime-web-LICENSE.txt) — MIT, [제3자 고지](assets/vad/onnxruntime-ThirdPartyNotices.txt), [번들 고지](assets/vad/bundle.min.js.LICENSE.txt)

---

이 Readme는 GPT 6.3 Astra가 썼습니다. sftblw가 검증하지 않았습니다.
