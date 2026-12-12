# quizloom_linuxy

## 너도 될 수 있다 리눅스 마스터

리눅스 마스터가 되는 방법을 알아보겠습니다.

일단 기출을 한 회 풀어 봅니다. 어? 이거 왠지 문제만 열심히 풀어도 딸 수 있을 것 같습니다.

두 회쯤 풀면 아까 틀린 놈이 또 나옵니다. 반갑습니다. 또 틀렸습니다.

이놈들만 따로 모아서 자기 전에 폰으로 좀 보고 자면 되겠다 싶어서 만들었습니다. 제가 바이브코딩으로 대충 만들었고요. 대충 만든 걸 어떻게든 폰에서 돌아가게 하느라 Astra님이 힘을 많이 써 주셨습니다.

그렇게 시험 전날 밤, 저는 리눅스 명령어 대신 Rust 컴파일 에러를 보고 있었습니다.

**근데 시험에 진짜 Rust가 나옴.**

---

`quizloom_linuxy`는 Rust와 Dioxus로 만든 객관식 연습 앱입니다. 서버 없이도 회차별로 풀거나, 아직 안 풀어 본 문제와 자주 틀리는 문제를 섞어 짧게 연습할 수 있습니다. 아까 그놈은 **오답 복습**에 가면 있습니다.

공개판을 열면 정보처리기사 문제가 나옵니다. 앱은 제대로 받으셨습니다. 리눅스마스터 [원자료](#라이선스와-출처)는 재배포 허락을 확인하지 못해 빼고, 문제은행을 바꿔 쓰실 분들을 위해 정보처리기사 5과목을 소재로 예제 9문항을 만들었습니다. 공식 기출은 아닙니다.

## 지원 범위

공식 지원 대상은 **Android**입니다. 웹은 브라우저에서 실행할 수 있지만, 별도 배포나 기기별 호환성 지원은 하지 않습니다. Dioxus에 iOS 빌드 대상도 있지만 이 프로젝트에서는 macOS·Xcode 빌드, 서명, 마이크 권한 설정과 실기기 동작을 검증하지 않았습니다.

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
2. [assets/sample_questions.json](assets/sample_questions.json)의 배열을 교체합니다. 배열 안에서 같은 회차에 속한 문항의 순서가 문항 번호입니다. `id`는 전체에서 유일해야 합니다. 문항 내용이 달라지면 ID도 바꿔 예전 오답 기록과 섞이지 않게 하세요.
3. [assets/sample_notes.md](assets/sample_notes.md)를 수정하고 `cargo test --locked`로 회차·과목 참조, 선택지와 정답을 검사한 뒤 다시 빌드합니다. 다른 브랜드로 배포할 때는 `Dioxus.toml`의 제목과 앱 식별자도 변경하세요.

예시 배열 원소 (`answer`는 **0부터** 셉니다. 아래 정답은 두 번째 보기입니다):

```json
{
  "id": "stack-pop-1", "round": "sample-01", "subject": 2,
  "topic": "스택", "pre": "push(3); push(7);",
  "prompt": "빈 스택에서 위 연산 직후 pop()의 반환값은?",
  "choices": ["3", "7", "10", "0"], "answer": 1,
  "explanation": "스택에서는 마지막으로 넣은 7이 먼저 나옵니다.", "fig": false
}
```

`topic`과 `pre`는 생략할 수 있습니다. 외부 그림은 지원하지 않으므로 `fig`는 `false`로 둡니다. 같은 웹 출처에서 문제은행을 교체한다면 먼저 앱에서 기존 기록을 초기화하거나 별도 출처로 배포하세요. 기록은 브라우저 또는 WebView의 localStorage에 저장되고 기기 간 동기화되지 않습니다.

## 선택 기능: AI와 음성 입력

`vi`에서 `yy`는 한 줄 복사, `p`는 붙여넣기. 여기까진 저도 외웠습니다.

“그래서 커서가 7번째 줄에 있었으면 복사한 줄은 몇 번째 줄에 들어가는데?”

이런 걸 시험장에 가기 **전에** 물어보시라고 문제 옆에 채팅을 달아 뒀습니다. 손이 바쁘면 말로 물어보셔도 됩니다.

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

AI 프록시는 `POST /responses`의 스트리밍·함수 호출과 일반 응답을 지원해야 합니다. `GET /models`에 문맥 길이가 없으면 16,384토큰을 기준으로 요약합니다. 문제 검색, 노트 조회, 회차별 키워드 집계는 앱에 포함된 자료만 사용합니다. 외부 검색이나 실제 출제 빈도 조사가 아닙니다. ASR은 multipart `file`(WAV)을 받아 `{"text":"인식 결과"}`를 반환해야 합니다.

**공개 웹·APK에 빌드 키를 넣지 마세요.** 환경 변수로 넣어도 바이너리에서 추출할 수 있습니다. URL·모델명에도 인증 정보를 넣지 마세요. 공용 서비스 키가 필요하면 서버 측 프록시에서 관리하고 접근 권한과 비용을 제한하세요. 프록시는 포함되지 않습니다. 웹에서는 같은 출처를 권장하며, 교차 출처라면 Authorization 헤더와 OPTIONS를 허용해야 합니다. CORS는 인증이 아닙니다.

채팅을 사용하면 대화, 현재 문제·정답·해설, 요청된 도구 결과와 요약용 내용이 AI 서비스로 전달될 수 있습니다. 음성 토글은 기기에 유지됩니다. 켜진 채로 채팅을 열면 발화 구간을 감지해 ASR로 전송하고 인식한 텍스트를 자동으로 AI에 보냅니다. 마이크에는 HTTPS 또는 localhost 및 사용자 권한이 필요합니다. 로컬 기록 삭제는 서버 기록을 삭제하지 않습니다.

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

프로젝트 자체 코드와 창작 예제는 [MIT](LICENSE-MIT) 또는 [Apache-2.0](LICENSE-APACHE) 중 선택할 수 있습니다. 다른 사람이 만든 콘텐츠를 추가할 때는 원문·해설·도표별로 수정 및 재배포 권한을 확인하세요. 학습 방식에 참고한 [비공식 리눅스마스터 가이드](https://github.com/jinjin-jara/linux_master_2)의 문제·해설·그림은 포함하지 않습니다.

번들 파일에는 각각의 조건이 적용됩니다. 배포 시 다음 고지를 유지하세요.

- [Mermaid](assets/MERMAID-LICENSE.txt) — MIT
- [vad-web](assets/vad/vad-web-LICENSE.txt) — ISC, [Silero VAD](assets/vad/silero-vad-LICENSE.txt) — MIT
- [ONNX Runtime Web](assets/vad/onnxruntime-web-LICENSE.txt) — MIT, [제3자 고지](assets/vad/onnxruntime-ThirdPartyNotices.txt), [번들 고지](assets/vad/bundle.min.js.LICENSE.txt)

---

이 Readme는 GPT 6.3 Astra가 썼습니다. sftblw가 검증하지 않았습니다.
