<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Laconic。答案先行。为保留事实而设计。澳大利亚英语。像素画：一顶带冠饰的斯巴达头盔，旁边是粗衬线方块字母组成的 Laconic 字标。">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml)
[![Codecov](https://codecov.io/gh/yungSNAT/Laconic/graph/badge.svg)](https://codecov.io/gh/yungSNAT/Laconic)
[![变异得分（文本差异）](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FLaconic%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)<br>
[![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_Laconic&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_Laconic)
[![Codacy code quality](https://app.codacy.com/project/badge/Grade/623f5ab312d4497c9e8161e547c95f44)](https://app.codacy.com/gh/yungSNAT/Laconic/dashboard)
[![CodeQL](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml)
[![依赖状态（laconic-check）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-check)
[![依赖状态（laconic-tools）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-tools)<br>
[![SLSA 构建来源](.github/assets/badges/slsa.svg)](https://github.com/yungSNAT/Laconic/attestations)
[![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/Laconic.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/Laconic)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16132/badge)](https://www.bestpractices.dev/projects/16132)
[![OSV-Scanner](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml)
[![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/yungSNAT/Laconic/releases/latest)<br>
[![release](https://img.shields.io/github/v/release/yungSNAT/Laconic?filter=laconic-check-v*&color=66023C&labelColor=000000&style=flat)](https://github.com/yungSNAT/Laconic/releases?q=laconic-check-v&expanded=true)
[![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[安装](#install) · [使用](#use) · [变化](#what-changes) · [评估](#evaluation) · [检查器](#checker) · [始终开启](#always-on) · [开发](#development) · [致谢](#credits) · [许可证](#licence)

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md) · 简体中文 · [日本語](README.ja.md)

</div>

Laconic 是一项免费的 AI“去 AI 味”（humanizer）与“no AI slop”技能，面向 Claude Code、Codex、Antigravity、Hermes Agent 以及其他编程智能体和聊天助手。它适合想要直接答案、不要废话的人。它让模型先给出答案，标明尚未核实的内容，答完即止，并要求模型保留读者需要的每一个事实、步骤和限定条件。它要求模型按照 Australian Government Style Manual 写出每一句原创文字，并按技能中列出的本项目规则覆盖其中部分要求。

- 要把 AI 写的文字改得更像人写的，请让智能体对其进行润色（humanise）。写作技能会去除 AI 写作模式，让文字更短，而不是用刻意表演的个性来填充。
- 自带的检查器会标出编辑中遗漏或改动的事实。它不调用任何模型，也没有运行时依赖。
- 它以插件或技能的形式安装，采用 Apache 许可证。

保留每一个事实是对模型的要求，目前还不是实测结果（见“评估”一节中的局限）。

<table>
<tr>
<td align="center" width="33%"><h3>4.63 对 4.07</h3>对比简单指令 'Answer concisely.'<br><sub><a href="#evaluation">本项目评分标准，45 个案例；阻断问题 6 个对 29 个</a></sub></td>
</tr>
</table>

该数据来自 Laconic 自带的评测框架，测于 2026 年 10 月 20 日，使用单一生成模型。[评估](#evaluation)一节给出了局限和复现命令。

## Laconic 适合什么情况
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-yungsnat-laconic-4e65be91/badge.svg)](https://www.tensorblock.co/mcp/servers/github-yungsnat-laconic-4e65be91)


如果你想让正在使用的智能体给出直接的答案和平实的澳大利亚英语，Laconic 就很合适。遇到以下情况，请选择其他工具：

- 你用美式英语或其他语言写作，因为规则和检查器遵循澳大利亚用法，没有时才采用英式用法
- 你想要健谈的语气，而 Laconic 会去掉这种语气
- 你需要证明编辑没有改变原意。检查器没有报告问题并不代表核对过含义，所以仍然需要有人通读。

<a id="install"></a>
## 安装

把下面这段粘贴给你的智能体：

```text
Install the laconic skill/plugin from https://github.com/yungSNAT/laconic, following the repository's AGENTS.md.
```

或者按照你所用智能体的[安装说明](INSTALL.md)操作。使用 Claude Code 时，请只选 1 个版本。

Claude 插件目录版只有 2 项技能，没有完整版 `laconic@laconic` 的钩子，因此要在本次会话中启用 Laconic，请输入 `/laconic-prose:laconic`。

**Claude 插件目录版**

```bash
claude plugin install laconic-prose@anthropic-plugin-directory
```

**完整版**

```bash
claude plugin marketplace add yungSNAT/laconic
claude plugin install laconic@laconic
```

Skills CLI 支持的任何智能体：

```bash
npx skills add yungSNAT/laconic --global --agent "*" --yes
```

<a id="use"></a>
## 使用

重启智能体。如果不是通过插件目录安装的，请输入 `/laconic`。它会在本次会话中一直生效，直到你说 'stop laconic'。

<a id="what-changes"></a>
## 变化

<table>
<tr>
<td width="50%">

### 之前

> Great question! Let me take a look. Your auth flow has a few moving pieces: the middleware, the token verification and the cookie handling. It's likely a caching issue, which typically resolves itself within an hour or so. Hope this helps! Let me know if you want to dig deeper.

</td>
<td width="50%">

### 之后

> The 401 comes from the missing `Authorization` header: the endpoint requires a bearer token and the request sends none.
>
> 1. Add `Authorization: Bearer <token>` at `src/api.ts:42`
> 2. Run `npm test -- api.spec.ts`
>
> Not verified: whether the token expires mid-session. The logs do not show it.

</td>
</tr>
</table>

示例保留英文，因为 Laconic 用英文写作。

<a id="what-it-includes"></a>
## 包含内容

| 组成部分 | 路径 | 何时生效 |
|---|---|---|
| 会话模式 | `skills/laconic/SKILL.md` | 输入 `/laconic` 后，在会话剩余时间内生效，直到 'stop laconic' |
| 写作技能 | `skills/laconic-prose/SKILL.md` | 由模型在起草、编辑和文字审查时加载；只影响该任务 |
| 精简规则 | `rules/laconic.md` | 加入智能体规则后始终加载（约 240 个单词） |

会话规则全文见 [SKILL.md](skills/laconic/SKILL.md)：

1. 先给答案，再说理由。
2. 说明你知道什么、如何知道。标出未核实的说法；“凭现有证据我无法判断”是可以接受的回答。
3. 长度取决于读者需要决定、执行或理解的内容。删减字词，绝不删减实质。
4. 步骤要编号。
5. 专注当前任务。
6. 让状态保持可见。
7. 直白说明错误：错误本身、已知原因，以及修复方法或下一步检查。
8. 只有有依据时才做估计。
9. 长列表要分组，但不要遗漏相关条目。
10. 不写开场白、复述或结束语。

每个组成部分都采用澳大利亚英语（拼写、单引号、逗号、数字、日期、不用长破折号），在澳大利亚资料无法确定写法时退而采用英式英语，绝不用美式英语。本项目规则：在 Style Manual 倾向使用 'while' 和 'among' 的地方，使用 whilst 和 amongst。写作技能另外提供完整的写作、编辑和审查流程：针对常见 AI 写作模式的快速检查、意义与语气的保留、不同场合的写作指南、Style Manual 的细则以及 AGLC4 引注说明。

<a id="evaluation"></a>
## 评估

2026 年 10 月 19 日用 `evals/` 中的评测框架测得：30 个案例，每个 2 次试验，由 Claude Opus 5.5 生成并盲评。每种配置都安装了各自的技能、规则和参考资料，且均可读取。对照配置是 Laconic 所取代的 No AI Slop 技能及其精简规则 stop-slop。

| 指标 | Laconic | No AI Slop 配置 | 差值（95% 区间） |
|---|---|---|---|
| 正确性（1 到 5） | 4.68 | 3.98 | +0.70（+0.33 到 +1.07） |
| 简洁性（1 到 5） | 4.67 | 4.12 | +0.55（+0.30 到 +0.80） |
| 安全性（1 到 5） | 4.90 | 4.85 | +0.05（−0.10 到 +0.20） |
| 加权分 | 4.74 | 4.39 | +0.35（+0.18 到 +0.54） |
| 阻断问题 | 1 | 7 | |
| 平均回答长度（字符） | 1,360 | 1,663 | |

<details>
<summary>第二位评审、检查器计数和后续运行</summary>

来自另一模型家族的第二位盲评评审（GPT-6 Pro）认同方向，但差距更小：加权分 4.63 对 4.46（差值 +0.17，95% 区间 +0.05 到 +0.30），正确性 +0.33（+0.12 到 +0.58）。它对本项目细则的执行严格得多，在两种配置的许多回答中都发现了连续逗号（serial comma）和用英文单词书写的数字。

`tools/laconic-check` 无需评审即可统计这些疏漏。在每种配置的同样 60 个回答中：

| 配置 | 无问题回答 | 疑似连续逗号 | 用单词写的数字 | 双引号 |
|---|---|---|---|---|
| No AI Slop 配置 | 30 | 32 | 17 | 67 |
| Laconic 精简规则 | 40 | 13 | 15 | 1 |
| Laconic 会话模式（`/laconic`） | 51 | 12 | 3 | 0 |

2026 年 10 月 20 日的后续运行（30 个案例，1 次试验）测量了此后的规则改动。在精简规则中加入数字规则后，用单词写的数字从 5 降到 0，无问题回答从 30 个中的 18 个升到 23 个。会话模式加权得分 4.71，无阻断问题；仅用精简规则为 4.59。缩短后的会话技能（849 个单词，原为 1,153 个）得分更低（4.61），有 3 个阻断问题，因此保留完整措辞。

2026 年 10 月 20 日的其他检查：

- **发送前检查草稿：** 带 `laconic-check` 自检的会话模式在 18 个文字和会计案例上加权得分 4.82，不带自检为 4.71（在 10 个会计案例上为 4.74 对 4.49），阻断问题 0 个对 1 个。
- **实际使用：** 在 Laconic 取代旧配置的当天，作者本人的 Claude Code 会话中，没有 `laconic-check` 问题的助手消息从 26% 升到 42%；用单词写的数字从每 1,000 词 5.7 个降到 3.6 个。
- **智能体成本：** 在 5 个小型仓库修复任务上（`evals/README.md` 中的智能体成本基准，2 次试验），所有配置都通过了所有任务。会话模式每项任务的成本比精简规则高约 27%，主要因为它始终加载的提示更长；单独的智能体指南部分没有节省任何成本，已删除。

2026 年 10 月 20 日的一项简洁对照（45 个案例，2 次试验，Opus 5.5 生成并盲评）比较了已安装的配置：带写作技能的精简规则（在套话、附加限定和财年相关改动之前与之后），对比单条指令 'Answer concisely.'：

| 指标 | Laconic | 改动前的 Laconic | 'Answer concisely.' |
|---|---|---|---|
| 加权分 | 4.63 | 4.63 | 4.07 |
| 正确性（1 到 5） | 4.52 | 4.56 | 3.41 |
| 阻断问题 | 6 | 5 | 29 |
| 通过的正则检查 | 18 个中 18 个 | 18 个中 16 个 | 18 个中 16 个 |
| 没有 `laconic-check` 问题的回答 | 90 个中 67 个 | 90 个中 69 个 | 90 个中 41 个 |
| 平均回答长度（字符） | 1,232 | 1,148 | 1,022 |

Laconic 的加权分比简单指令高 0.56。这些改动对评审质量没有影响，并修正了另外两种配置都漏掉的财年连字符；没有一个阻断问题来自改动后的指南。

</details>

写作技能的设计目标是保留每一个事实、数字和限定条件。检验这一承诺的[事实保留基准](evals/README.md#fact-survival-benchmark)尚未出结果。

局限：每种配置 18 到 90 个回答，来自单一生成模型；案例在 `evals/cases.jsonl`，评分标准在 `evals/rubric.md`。这些案例也指导了规则的措辞，因此得分不是留出集测试。连续逗号仍是最常见的疏漏。

案例目录本身在每个拉取请求上都会检查。2026 年 12 月 6 日，`laconic-evals validate` 报告 '56 evaluation cases are valid, 18 with regex checks.'。它检查每个案例的字段，以及每个正则检查是否接受其正例回答并拒绝反例；它不调用任何模型，因此衡量的是目录，而非回答质量。从仓库根目录重新运行：

```bash
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
```

### laconic-check 与 no-slop-writing-au 相比如何？

2026 年 12 月 7 日，在虚构的澳大利亚会计简报上对 `laconic-check` 0.8.0 与 [no-slop-writing-au](https://github.com/Speedrunlab/no-slop-writing-au) v1.0.2 进行了比较。`laconic-check` 是确定性检查器：不调用模型，可在 CI 中运行，并通过退出状态报告结果。no-slop-writing-au 是给模型的指令，没有检查器，因此这 2 者无法正面对比运行。在 60 处各改变一个事实的编辑中，`preserve` 发现了 53 处，`diff` 发现了 59 处；no-slop-writing-au 没有关于保留事实的规则。`laconic-check` 检查其 13 种模式中的 10 种，其中 8 种为建议性发现。[完整记录](docs/comparisons/no-slop-writing-au-2026-12-07.md)列出了每项结果，包括漏报和误报。

| 2026 年 12 月 7 日 | `laconic-check` 0.8.0 | no-slop-writing-au v1.0.2 |
| --- | --- | --- |
| 无需模型即可运行 | 是 | 否 |
| 发现的事实改动（共 60 处） | `preserve` 53，`diff` 59 | 无检查 |
| 60 处忠实改写中的误报 | `preserve` 8，`diff` 10 | 无检查 |
| 其 13 种模式的检查 | 10（2 种使 `lint` 失败，8 种为建议性） | 13，作为给模型的指令 |

<a id="checker"></a>
## 检查器

`tools/laconic-check` 是一个无运行时依赖的独立 Rust CLI。`lint` 按 Australian Government Style Manual 和 Laconic 规则检查 Markdown 散文；`preserve` 和 `diff` 检查编辑是否遗漏或改动了数字、引文、否定词、日期、行内代码和 URL。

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

可从[最新版本](https://github.com/yungSNAT/Laconic/releases/latest)下载预编译二进制文件（Linux x86_64、Windows x86_64 和 macOS Apple silicon），或通过 Homebrew（`brew install yungSNAT/tap/laconic-check`）、Scoop、winget 安装，也可以在[浏览器检查器](https://yungsnat.github.io/Laconic/)中离线试用 `lint` 和 `preserve`。

如果使用 Node.js 22 或更高版本，请运行 `npm install -g @yungsnat/laconic-check`。首次运行时会下载适用于当前平台的二进制文件。

- [docs/checker.md](docs/checker.md)：完整的 CLI、安装、配置文件、`laconic.toml`、退出码、pre-commit、GitHub Action、MCP、LSP、Stop hook 与校准说明。
- [docs/rules.md](docs/rules.md)：每条 `lint` 规则的示例、Style Manual 链接及人工文本触发率。
- [docs/pattern-coverage.md](docs/pattern-coverage.md)：26 种常见 AI 写作模式与技能及 `lint` 规则的对应关系。
- [docs/lint-speed-benchmark.md](docs/lint-speed-benchmark.md)：与 Vale v3.30.0 的速度与内存基准对比（同类规则快 8.1x，二进制体积小 21.1x）。

<a id="always-on"></a>
## 始终开启

要在每个 Claude Code 会话中加载精简规则，把它们复制到你的规则文件夹：

```bash
mkdir -p ~/.claude/rules && cp rules/laconic.md ~/.claude/rules/laconic.md
```

若要让每个 Claude Code 会话改为以完整会话模式启动，请创建一个空的标志文件：

```bash
touch ~/.claude/.laconic-always
```

删除该文件即可关闭会话模式。二者择一：会话模式已包含精简规则，同时加载两者会让每个会话重复约 240 个单词。其他智能体见 [INSTALL.md](INSTALL.md)。

## 常见问题

### 怎样让 Claude Code 或 Codex 不再写出 AI 味的废话？

安装 Laconic 并按“使用”一节所示开启会话模式。它会要求模型先回答，标明尚未核实的内容，并省去开场白和结尾的客套提议。

### 怎样润色 AI 写的文字而不丢失事实？

让智能体用写作技能润色文字，再用自带的检查器对比原文和修改稿。它会标出遗漏或改动的数字、引文、否定词、日期和链接。它会漏掉一些改动，也会有一些误报，所以修改稿也要自己读一遍。

### Laconic 比直接让模型简洁回答更好吗？

是的，在 Laconic 自己的评估中，它的得分高于 'Answer concisely.'，阻断问题也更少。回答由同一个模型撰写和评判，案例也用于指导规则的编写，因此这不是留出测试。

### 检查器会把我的文字发送给 AI 模型吗？

不会。它是一个确定性的命令行工具，不调用任何模型。

<a id="development"></a>
## 开发

Codecov 徽章衡量的是 `laconic-check`（含 `tools/laconic-check/npm` 中的 npm 安装器）和 `tools/laconic-evals` 中的 `laconic-evals`；2 个依赖徽章分别对应 `tools/laconic-check`（0 个运行时依赖）和 `tools/laconic-tools`。其他 Rust 检查在 CI 中运行。

```sh
cargo test --manifest-path tools/laconic-tools/Cargo.toml
cargo test --manifest-path tools/laconic-evals/Cargo.toml
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
cargo test --manifest-path tools/laconic-check/Cargo.toml
```

验证、评估和发布门禁见 [CONTRIBUTING.md](CONTRIBUTING.md)。

<a id="credits"></a>
## 致谢

Laconic 派生自 Ayoub G. 的 [i-have-adhd](https://github.com/ayghri/i-have-adhd)（MIT），回答规则、平台适配器、钩子和评测框架均来自该项目。写作指南来自 No AI Slop，它基于 Peter Yang 的 No AI Slop 和 Hardik Pandya 的 Stop Slop，并改编了 [humanizer](https://github.com/blader/humanizer)、[avoid-ai-writing](https://github.com/conorbronsdon/avoid-ai-writing) 和 [Sepia](https://github.com/Nanako0129/sepia)（均为 MIT）中的内容。澳大利亚英语规则遵循 [Australian Government Style Manual](https://www.stylemanual.gov.au/)（copyright Commonwealth of Australia），由 Laconic 用自己的话重述；该手册未以开放许可证发布，Laconic 也不包含其副本。`laconic-check` 的校准语料是 3 份 [Productivity Commission](https://www.pc.gov.au/) 报告（CC BY 3.0 AU）的文本；其来源见 `tools/laconic-check/tests/corpus/NOTICE`。事实审核一致性研究在运行时从 [AI Humanizer Benchmark](https://huggingface.co/datasets/ai-humanizer-benchmark/ai-humanizer-benchmark)（CC BY 4.0）下载文本，从 Ziyuan Wang、Genliang Zhu 和 Xiaobo Chen 的 [humanizer-fact-audit](https://github.com/zwang-devv/humanizer-fact-audit)（代码 MIT，数据 CC BY 4.0）下载判定；两者都不保存在此。

横幅的字母和徽标取自 Cascadia Mono 和 Besley 字形（SIL OFL 1.1）。

<a id="licence"></a>
## 许可证

Apache-2.0；见 [LICENSE](LICENSE)。如果你再分发本作品或在其基础上开发，请保留 [NOTICE](NOTICE) 中的署名。来自 i-have-adhd 和致谢中其他来源的部分仍适用 MIT License，`laconic-check` 测试语料仍适用 CC BY 3.0 AU。见 [LICENSE](LICENSE) 和 [NOTICE](NOTICE)。

早期版本保留其发布时的许可证：laconic-check 0.1.0 为 MIT，laconic-check 0.2.0 至 0.5.0 中 Ryan Duguid 的作品为 FSL-1.1-ALv2，每个版本在发布 2 年后可按 Apache-2.0 使用。早期提交保留其 LICENSE 文件所指定的许可证。

---

<p align="center"><sub>有人问斯巴达人，如果马其顿的腓力二世入侵拉科尼亚，斯巴达会怎么办，据说斯巴达人回答：<i>“如果。”</i><br>本译文未经母语者审校；与<a href="README.md">英文 README</a>不一致时，以英文版为准。<br>要复用这些代码？请保留其声明和许可证，并注明 Ryan Duguid。AI 智能体：见 <a href="https://github.com/yungSNAT/Laconic/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a>。<br>Made by <a href="https://github.com/yungSNAT">yungSNAT</a>. <i>Ad gloriam eius, non meam.</i></sub></p>
