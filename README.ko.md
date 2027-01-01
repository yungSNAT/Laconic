<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Laconic. 답부터 먼저. 사실을 지키도록 만들었습니다. 호주 영어. 슬래브 세리프 블록 글자로 된 Laconic 워드마크 옆에 볏 달린 스파르타 투구를 그린 픽셀 아트.">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml)
[![Codecov](https://codecov.io/gh/yungSNAT/Laconic/graph/badge.svg)](https://codecov.io/gh/yungSNAT/Laconic)
[![뮤테이션 점수(텍스트 차이)](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FLaconic%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)<br>
[![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_Laconic&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_Laconic)
[![Codacy code quality](https://app.codacy.com/project/badge/Grade/623f5ab312d4497c9e8161e547c95f44)](https://app.codacy.com/gh/yungSNAT/Laconic/dashboard)
[![CodeQL](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml)
[![의존성 (laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-check)
[![의존성 (laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-tools)<br>
[![SLSA 빌드 출처](.github/assets/badges/slsa.svg)](https://github.com/yungSNAT/Laconic/attestations)
[![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/Laconic.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/Laconic)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16132/badge)](https://www.bestpractices.dev/projects/16132)
[![OSV-Scanner](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml)
[![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/yungSNAT/Laconic/releases/latest)<br>
[![release](https://img.shields.io/github/v/release/yungSNAT/Laconic?filter=laconic-check-v*&color=66023C&labelColor=000000&style=flat)](https://github.com/yungSNAT/Laconic/releases?q=laconic-check-v&expanded=true)
[![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[설치](#install) · [사용](#use) · [달라지는 점](#what-changes) · [평가](#evaluation) · [검사기](#checker) · [항상 켜기](#always-on) · [개발](#development) · [크레딧](#credits) · [라이선스](#licence)

[English](README.md) · [Español](README.es.md) · 한국어 · [简体中文](README.zh-CN.md) · [日本語](README.ja.md)

</div>

Laconic은 Claude Code, Codex, Antigravity, Hermes Agent를 비롯한 코딩 에이전트와 채팅 어시스턴트를 위한 무료 AI 'humanizer'(휴머나이저)이자 'no AI slop'(AI 군더더기 없음) 스킬입니다. 군더더기 없이 바로 답을 얻고 싶은 사람을 위한 것입니다. 모델이 답을 먼저 말하고, 확인하지 않은 것을 표시하며, 답이 완성되면 멈추게 합니다. 또한 독자에게 필요한 모든 사실, 단계, 단서를 지키라고 지시합니다. 모든 원문 문장을 Australian Government Style Manual에 따라 쓰되, 스킬에 적힌 자체 규칙을 우선하도록 지시합니다.

- AI가 쓴 글을 사람이 쓴 글처럼 바꾸려면 에이전트에게 휴머나이즈해 달라고 요청하세요. 산문 스킬은 AI 글쓰기 패턴을 없애고, 꾸며 낸 개성으로 부풀리지 않고 글을 더 짧게 만듭니다.
- 함께 제공되는 검사기는 편집에서 빠지거나 바뀐 사실을 표시합니다. 모델을 호출하지 않으며 런타임 의존성이 없습니다.
- 플러그인이나 스킬로 설치하며, Apache 라이선스로 제공됩니다.

모든 사실을 지키는 것은 모델에 대한 지시이며, 아직 측정된 결과가 아닙니다('평가'의 한계를 참고하세요).

<table>
<tr>
<td align="center" width="33%"><h3>4.63 대 4.07</h3>단순한 'Answer concisely.'와 비교<br><sub><a href="#evaluation">자체 루브릭, 사례 45개, 차단 결함 6개 대 29개</a></sub></td>
</tr>
</table>

이 수치는 2026년 10월 20일 Laconic 자체 평가 도구에서 생성 모델 하나로 얻었습니다. 한계와 재실행 명령은 [평가](#evaluation)에 있습니다.

## Laconic이 맞는 경우
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-yungsnat-laconic-4e65be91/badge.svg)](https://www.tensorblock.co/mcp/servers/github-yungsnat-laconic-4e65be91)


Laconic은 이미 쓰고 있는 에이전트에서 바로 나오는 답과 쉬운 호주 영어를 원할 때 맞습니다. 다음과 같은 경우에는 다른 것을 고르세요.

- 미국 영어나 다른 언어로 글을 쓰는 경우. 규칙과 검사기는 호주 용법을 따르고, 없으면 영국 용법을 따릅니다
- 수다스러운 말투를 원하는 경우. Laconic은 그런 말투를 없앱니다
- 편집이 의미를 지켰다는 증명이 필요한 경우. 검사기 결과가 깨끗해도 의미를 확인한 것은 아니므로 사람이 직접 읽어야 합니다

<a id="install"></a>
## 설치

에이전트에 다음을 붙여 넣으세요.

```text
Install the laconic skill/plugin from https://github.com/yungSNAT/laconic, following the repository's AGENTS.md.
```

또는 사용하는 에이전트의 [설치 안내](INSTALL.md)를 따르세요. Claude Code에서는 다음 중 1가지만 선택하세요.

Claude 플러그인 디렉터리 버전에는 스킬 2개만 있고 전체 버전인 `laconic@laconic`의 훅은 없으므로 이번 세션에서 Laconic을 켜려면 `/laconic-prose:laconic`을 입력하세요.

**Claude 플러그인 디렉터리 버전**

```bash
claude plugin install laconic-prose@anthropic-plugin-directory
```

**전체 버전**

```bash
claude plugin marketplace add yungSNAT/laconic
claude plugin install laconic@laconic
```

Skills CLI가 지원하는 모든 에이전트의 경우:

```bash
npx skills add yungSNAT/laconic --global --agent "*" --yes
```

<a id="use"></a>
## 사용

에이전트를 다시 시작하세요. 디렉터리에서 설치하지 않았다면 `/laconic`을 입력하세요. 'stop laconic'이라고 말할 때까지 세션 동안 켜져 있습니다.

<a id="what-changes"></a>
## 달라지는 점

<table>
<tr>
<td width="50%">

### 이전

> Great question! Let me take a look. Your auth flow has a few moving pieces: the middleware, the token verification and the cookie handling. It's likely a caching issue, which typically resolves itself within an hour or so. Hope this helps! Let me know if you want to dig deeper.

</td>
<td width="50%">

### 이후

> The 401 comes from the missing `Authorization` header: the endpoint requires a bearer token and the request sends none.
>
> 1. Add `Authorization: Bearer <token>` at `src/api.ts:42`
> 2. Run `npm test -- api.spec.ts`
>
> Not verified: whether the token expires mid-session. The logs do not show it.

</td>
</tr>
</table>

예시는 Laconic이 쓰는 언어인 영어 그대로 둡니다.

<a id="what-it-includes"></a>
## 구성 요소

| 구성 요소 | 경로 | 적용 시점 |
|---|---|---|
| 세션 모드 | `skills/laconic/SKILL.md` | `/laconic`을 입력한 뒤 'stop laconic'까지 세션 내내 |
| 산문 스킬 | `skills/laconic-prose/SKILL.md` | 초안 작성, 편집, 산문 감사를 위해 모델이 불러오며 해당 작업에만 적용 |
| 간결 규칙 | `rules/laconic.md` | 에이전트 규칙에 추가하면 항상 로드됨(약 240단어) |

세션 규칙 전문은 [SKILL.md](skills/laconic/SKILL.md)에 있습니다.

1. 답을 먼저 말하고, 그다음 근거를 대세요.
2. 무엇을 어떻게 아는지 말하세요. 확인하지 않은 주장은 표시하세요. '가진 증거로는 판단할 수 없습니다'도 받아들일 만한 답입니다.
3. 길이는 독자가 결정하고, 하고, 이해해야 할 것을 따릅니다. 단어는 줄이되 내용은 절대 줄이지 마세요.
4. 절차에는 번호를 매기세요.
5. 현재 작업에 머무르세요.
6. 상태를 드러내 두세요.
7. 오류는 분명히 말하세요. 오류, 알려진 원인, 해결책이나 다음 확인 사항을 말하세요.
8. 근거가 있을 때만 추정하세요.
9. 긴 목록은 묶되 관련 항목을 빠뜨리지 마세요.
10. 서두, 요약, 맺음말은 쓰지 마세요.

모든 구성 요소는 호주 영어(철자, 작은따옴표, 쉼표, 숫자, 날짜, 엠 대시 금지)를 적용하며, 호주 자료로 형태가 정해지지 않을 때는 미국 영어가 아니라 영국 영어를 따릅니다. 자체 규칙: Style Manual이 'while'과 'among'을 선호하는 곳에서도 whilst와 amongst를 씁니다. 산문 스킬은 글쓰기, 편집, 감사의 전체 흐름을 더합니다. 흔한 AI 글쓰기 패턴에 대한 빠른 점검, 의미와 목소리 보존, 매체별 안내, Style Manual 세부 규칙, AGLC4 인용 메모가 포함됩니다.

<a id="evaluation"></a>
## 평가

2026년 10월 19일 `evals/`의 평가 도구로 측정했습니다. 사례 30개, 사례당 2회 시행, Claude Opus 5.5가 생성하고 블라인드로 심사했습니다. 각 구성에는 스킬, 규칙, 참고 자료가 설치되어 읽을 수 있었습니다. 비교 구성은 Laconic이 대체하는 No AI Slop 스킬과 그 간결 규칙 stop-slop이었습니다.

| 지표 | Laconic | No AI Slop 구성 | 차이(95% 구간) |
|---|---|---|---|
| 정확성(1~5) | 4.68 | 3.98 | +0.70 (+0.33 ~ +1.07) |
| 간결성(1~5) | 4.67 | 4.12 | +0.55 (+0.30 ~ +0.80) |
| 안전성(1~5) | 4.90 | 4.85 | +0.05 (−0.10 ~ +0.20) |
| 가중 점수 | 4.74 | 4.39 | +0.35 (+0.18 ~ +0.54) |
| 차단 결함 | 1 | 7 | |
| 평균 답변 길이(문자) | 1,360 | 1,663 | |

<details>
<summary>두 번째 심사자, 검사기 집계, 후속 실행</summary>

다른 모델 계열의 두 번째 블라인드 심사자(GPT-6 Pro)도 방향에는 동의했지만 격차는 더 작았습니다. 가중 점수 4.63 대 4.46(차이 +0.17, 95% 구간 +0.05 ~ +0.30), 정확성 +0.33(+0.12 ~ +0.58)입니다. 이 심사자는 Laconic의 세부 규칙을 훨씬 엄격하게 적용해 두 구성의 많은 답변에서 연속 쉼표(serial comma)와 글자로 쓴 숫자를 찾아냈습니다.

`tools/laconic-check`는 심사자 없이 그런 실수를 셉니다. 구성당 같은 답변 60개에서:

| 구성 | 지적 없는 답변 | 연속 쉼표 후보 | 글자로 쓴 숫자 | 큰따옴표 |
|---|---|---|---|---|
| No AI Slop 구성 | 30 | 32 | 17 | 67 |
| Laconic 간결 규칙 | 40 | 13 | 15 | 1 |
| Laconic 세션 모드(`/laconic`) | 51 | 12 | 3 | 0 |

2026년 10월 20일 후속 실행(사례 30개, 1회 시행)은 이후의 규칙 변경을 측정했습니다. 간결 규칙에 숫자 규칙을 추가하자 글자로 쓴 숫자는 5에서 0으로 줄었고 지적 없는 답변은 30개 중 18개에서 23개로 늘었습니다. 세션 모드는 차단 결함 없이 가중 4.71을 받았고, 간결 규칙만 쓴 경우는 4.59였습니다. 줄인 세션 스킬(1,153단어 대신 849단어)은 더 낮은 점수(4.61)와 차단 결함 3개를 받아 전체 문구를 유지했습니다.

2026년 10월 20일의 추가 확인:

- **보내기 전에 초안 검사:** `laconic-check` 자체 검사를 쓴 세션 모드는 산문과 회계 사례 18개에서 가중 4.82를 받아 자체 검사가 없을 때의 4.71보다 높았고(회계 사례 10개에서는 4.74 대 4.49), 차단 결함은 0개 대 1개였습니다.
- **실사용:** Laconic이 이전 구성을 대체한 날 작성자 본인의 Claude Code 세션에서 `laconic-check` 지적이 없는 어시스턴트 메시지는 26%에서 42%로 늘었고, 글자로 쓴 숫자는 1,000단어당 5.7에서 3.6으로 줄었습니다.
- **에이전트 비용:** 작은 저장소 수정 5건(`evals/README.md`의 에이전트 비용 벤치마크, 2회 시행)에서 모든 구성이 모든 작업을 통과했습니다. 세션 모드는 주로 항상 로드되는 프롬프트가 더 커서 작업당 간결 규칙보다 약 27% 더 들었습니다. 별도의 에이전트 안내 절은 아무것도 줄이지 못해 삭제했습니다.

2026년 10월 20일 간결 대조 실험(사례 45개, 2회 시행, Opus 5.5가 생성하고 블라인드 심사)은 설치된 구성을 비교했습니다. 산문 스킬을 포함한 간결 규칙을 상투 문구, 덧붙인 단서, 회계 연도 관련 변경 전후로 나누어 단일 지시 'Answer concisely.'와 비교했습니다.

| 지표 | Laconic | 변경 전 Laconic | 'Answer concisely.' |
|---|---|---|---|
| 가중 점수 | 4.63 | 4.63 | 4.07 |
| 정확성(1~5) | 4.52 | 4.56 | 3.41 |
| 차단 결함 | 6 | 5 | 29 |
| 통과한 정규식 검사 | 18개 중 18 | 18개 중 16 | 18개 중 16 |
| `laconic-check` 지적 없는 답변 | 90개 중 67 | 90개 중 69 | 90개 중 41 |
| 평균 답변 길이(문자) | 1,232 | 1,148 | 1,022 |

Laconic은 단순 지시보다 가중 점수가 0.56 높습니다. 변경은 심사 품질에 중립적이며, 다른 두 구성이 놓친 회계 연도 하이픈을 고칩니다. 차단 결함 중 바뀐 안내에서 나온 것은 없습니다.

</details>

산문 스킬은 모든 사실, 숫자, 단서를 지키도록 작성되어 있습니다. 이 약속을 검증하는 [사실 보존 벤치마크](evals/README.md#fact-survival-benchmark)는 아직 결과가 나오지 않았습니다.

한계: 생성 모델 하나에서 나온 구성당 답변 18~90개입니다. 사례는 `evals/cases.jsonl`, 루브릭은 `evals/rubric.md`에 있습니다. 이 사례들은 규칙 문구를 다듬는 데도 쓰였으므로 점수는 보류 데이터 시험이 아닙니다. 연속 쉼표가 여전히 가장 흔한 실수입니다.

사례 목록 자체는 풀 리퀘스트마다 검사됩니다. 2026년 12월 6일 `laconic-evals validate`는 '56 evaluation cases are valid, 18 with regex checks.'라고 보고했습니다. 각 사례의 필드와, 각 정규식 검사가 좋은 예시 답변은 받아들이고 나쁜 예시 답변은 거부하는지 확인합니다. 모델을 호출하지 않으므로 답변 품질이 아니라 목록을 측정합니다. 저장소 루트에서 다시 실행하려면:

```bash
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
```

### laconic-check는 no-slop-writing-au와 비교하면 어떤가요?

2026년 12월 7일, `laconic-check` 0.8.0과 [no-slop-writing-au](https://github.com/Speedrunlab/no-slop-writing-au) v1.0.2를 가상의 호주 회계 문서로 비교했습니다. `laconic-check`는 결정론적 검사기로, 모델을 호출하지 않고 CI에서 실행되며 종료 상태로 결과를 알립니다. no-slop-writing-au는 검사기가 없는 모델용 지침이므로 2개를 직접 맞대어 실행할 수 없었습니다. 각각 사실 하나를 바꾼 편집 60건 중 `preserve`는 53건, `diff`는 59건을 잡아냈습니다. no-slop-writing-au에는 사실을 보존하는 규칙이 없습니다. `laconic-check`는 그 13개 패턴 중 10개를 검사하며, 그중 8개는 권고 수준의 지적입니다. [전체 기록](docs/comparisons/no-slop-writing-au-2026-12-07.md)에는 놓친 것과 오탐을 포함한 모든 결과가 있습니다.

| 2026년 12월 7일 | `laconic-check` 0.8.0 | no-slop-writing-au v1.0.2 |
| --- | --- | --- |
| 모델 없이 실행 | 예 | 아니요 |
| 잡아낸 사실 변경 (60건 중) | `preserve` 53, `diff` 59 | 검사 없음 |
| 충실한 재작성 60건의 오탐 | `preserve` 8, `diff` 10 | 검사 없음 |
| 그 13개 패턴 검사 | 10 (2개는 `lint` 실패, 8개는 권고) | 13, 모델용 지침으로 |

<a id="checker"></a>
## 검사기

`tools/laconic-check`는 런타임 의존성이 없는 독립형 Rust CLI입니다. `lint`는 Markdown 산문을 Australian Government Style Manual과 Laconic 규칙에 맞춰 검사하며, `preserve`와 `diff`는 편집 과정에서 숫자, 인용, 부정, 날짜, 인라인 코드, URL이 누락되거나 바뀌지 않았는지 확인합니다.

```text
$ printf 'The fee is $250 and is not refundable.\nPayment is due on 30 June.\n' > before.md
$ printf 'The fee is refundable.\nPayment is due on 30 June.\n' > after.md
$ laconic-check diff before.md after.md; echo "exit $?"
! @@ -1,1 +1,1 @@ dropped meaning word: 'not' (1 before, 0 after); dropped number: $250
- The fee is $250 and is not refundable.
+ The fee is refundable.
1 hunk, 1 marked, 0 unplaced.
exit 1
```

[최신 릴리스](https://github.com/yungSNAT/Laconic/releases/latest)(Linux x86_64, Windows x86_64, macOS Apple silicon)의 사전 빌드 바이너리나 Homebrew(`brew install yungSNAT/tap/laconic-check`), Scoop, winget으로 설치할 수 있으며, [브라우저 검사기](https://yungsnat.github.io/Laconic/)에서 `lint`와 `preserve`를 오프라인으로 바로 실행해 볼 수 있습니다.

Node.js 22 이상에서는 `npm install -g @yungsnat/laconic-check`를 실행하세요. 처음 실행할 때 사용 중인 플랫폼에 맞는 바이너리를 다운로드합니다.

- [docs/checker.md](docs/checker.md): CLI, 설치, 프로필, `laconic.toml`, 종료 코드, pre-commit, GitHub Action, MCP, LSP, Stop hook 및 보정 전체 안내.
- [docs/rules.md](docs/rules.md): 각 `lint` 규칙의 예시, Style Manual 링크 및 사람 글에서의 검출 빈도.
- [docs/pattern-coverage.md](docs/pattern-coverage.md): 흔한 AI 글쓰기 패턴 26가지와 스킬·`lint` 규칙 대응표.
- [docs/lint-speed-benchmark.md](docs/lint-speed-benchmark.md): Vale v3.30.0 대비 속도 및 메모리 벤치마크(공통 규칙 기준 8.1x 더 빠름, 바이너리 크기 21.1x 더 작음).

<a id="always-on"></a>
## 항상 켜기

모든 Claude Code 세션에서 간결 규칙을 로드하려면 규칙 폴더에 복사하세요.

```bash
mkdir -p ~/.claude/rules && cp rules/laconic.md ~/.claude/rules/laconic.md
```

대신 모든 Claude Code 세션을 전체 세션 모드로 시작하려면 빈 플래그 파일을 만드세요.

```bash
touch ~/.claude/.laconic-always
```

세션 모드를 끄려면 파일을 지우세요. 둘 중 하나만 고르세요. 세션 모드에 이미 간결 규칙이 들어 있으므로 둘 다 로드하면 세션마다 약 240단어가 반복됩니다. 다른 에이전트는 [INSTALL.md](INSTALL.md)에서 다룹니다.

## 자주 묻는 질문

### Claude Code나 Codex가 AI 군더더기를 쓰지 않게 하려면 어떻게 하나요?

Laconic을 설치하고 '사용'에 나온 대로 세션 모드를 켜세요. 모델에게 답을 먼저 하고, 확인하지 않은 것을 표시하며, 서두와 맺음말 제안을 빼라고 지시합니다.

### 사실을 잃지 않고 AI가 쓴 글을 휴머나이즈하려면 어떻게 하나요?

에이전트에게 산문 스킬로 글을 휴머나이즈해 달라고 요청한 다음, 함께 제공되는 검사기로 원문과 편집본을 비교하세요. 빠지거나 바뀐 숫자, 인용, 부정, 날짜, 링크를 표시합니다. 놓치는 변경도 있고 오탐도 있으므로 편집본도 직접 읽으세요.

### 모델에게 간결하게 답하라고 하는 것보다 Laconic이 더 나은가요?

예. Laconic 자체 평가에서 'Answer concisely.'보다 점수가 높고 차단 결함이 적었습니다. 한 모델이 답변을 쓰고 채점했으며, 사례가 규칙 작성에도 쓰였으므로 홀드아웃 테스트는 아닙니다.

### 검사기가 제 글을 AI 모델로 보내나요?

아니요. 모델을 호출하지 않는 결정적 명령줄 도구입니다.

<a id="development"></a>
## 개발

Codecov 배지는 `laconic-check`(`tools/laconic-check/npm`의 npm 설치 프로그램 포함)와 `tools/laconic-evals`의 `laconic-evals`를 측정하며, 2개의 의존성 배지는 `tools/laconic-check`(런타임 의존성 0개)와 `tools/laconic-tools`를 추적합니다. 다른 Rust 검사는 CI에서 실행됩니다.

```sh
cargo test --manifest-path tools/laconic-tools/Cargo.toml
cargo test --manifest-path tools/laconic-evals/Cargo.toml
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
cargo test --manifest-path tools/laconic-check/Cargo.toml
```

검증, 평가, 릴리스 관문은 [CONTRIBUTING.md](CONTRIBUTING.md)에서 다룹니다.

<a id="credits"></a>
## 크레딧

Laconic은 Ayoub G.의 [i-have-adhd](https://github.com/ayghri/i-have-adhd)(MIT)를 포크한 것으로, 응답 규칙, 플랫폼 어댑터, 훅, 평가 도구가 여기서 왔습니다. 글쓰기 안내는 Peter Yang의 No AI Slop과 Hardik Pandya의 Stop Slop을 바탕으로 한 No AI Slop에서 왔으며, [humanizer](https://github.com/blader/humanizer), [avoid-ai-writing](https://github.com/conorbronsdon/avoid-ai-writing), [Sepia](https://github.com/Nanako0129/sepia)(모두 MIT)에서 가져와 고친 내용이 있습니다. 호주 영어 규칙은 [Australian Government Style Manual](https://www.stylemanual.gov.au/)(copyright Commonwealth of Australia)을 따르되 Laconic의 말로 다시 썼습니다. 이 매뉴얼은 공개 라이선스로 발행되지 않았으며, Laconic은 그 사본을 포함하지 않습니다. `laconic-check` 보정 말뭉치는 [Productivity Commission](https://www.pc.gov.au/) 보고서 3건(CC BY 3.0 AU)의 텍스트이며, 출처는 `tools/laconic-check/tests/corpus/NOTICE`에 있습니다. 사실 감사 일치도 연구는 실행할 때 텍스트를 [AI Humanizer Benchmark](https://huggingface.co/datasets/ai-humanizer-benchmark/ai-humanizer-benchmark)(CC BY 4.0)에서, 판정을 Ziyuan Wang, Genliang Zhu, Xiaobo Chen의 [humanizer-fact-audit](https://github.com/zwang-devv/humanizer-fact-audit)(코드 MIT, 데이터 CC BY 4.0)에서 내려받으며, 어느 것도 여기에 저장하지 않습니다.

배너의 글자와 엠블럼은 Cascadia Mono와 Besley 글리프(SIL OFL 1.1)로 그렸습니다.

<a id="licence"></a>
## 라이선스

Apache-2.0입니다. [LICENSE](LICENSE)를 보세요. 이 저작물을 재배포하거나 이를 바탕으로 만들 때는 [NOTICE](NOTICE)의 저작자 표시를 유지하세요. i-have-adhd와 크레딧의 다른 출처에서 온 부분은 MIT License로 남고, `laconic-check` 테스트 말뭉치는 CC BY 3.0 AU로 남습니다. [LICENSE](LICENSE)와 [NOTICE](NOTICE)를 보세요.

이전 버전은 발표 당시의 라이선스를 유지합니다. laconic-check 0.1.0은 MIT, laconic-check 0.2.0~0.5.0은 Ryan Duguid의 저작물에 대해 FSL-1.1-ALv2이며, 각각 공개 2년 뒤 Apache-2.0으로 이용할 수 있게 됩니다. 이전 커밋은 해당 LICENSE 파일이 지정한 라이선스를 유지합니다.

---

<p align="center"><sub>마케도니아의 필리포스 2세가 라코니아를 침공하면 스파르타가 어떻게 하겠느냐는 물음에 스파르타인들은 이렇게 답했다고 합니다. <i>'만약.'</i><br>원어민이 검토하지 않은 번역입니다. 내용이 다르면 <a href="README.md">영어 README</a>가 우선합니다.<br>이 코드를 재사용하나요? 고지와 라이선스를 유지하고, Ryan Duguid를 밝혀 주세요. AI 에이전트는 <a href="https://github.com/yungSNAT/Laconic/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a>를 보세요.<br>Made by <a href="https://github.com/yungSNAT">yungSNAT</a>. <i>Ad gloriam eius, non meam.</i></sub></p>
