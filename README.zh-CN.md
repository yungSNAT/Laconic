<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Laconic。答案先行。为保留事实而设计。澳大利亚英语。像素画：一顶带冠饰的斯巴达头盔，旁边是粗衬线方块字母组成的 Laconic 字标。">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml) [![Codecov](https://codecov.io/gh/yungSNAT/Laconic/graph/badge.svg)](https://codecov.io/gh/yungSNAT/Laconic) [![变异得分（文本差异）](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FLaconic%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md) [![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_Laconic&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_Laconic) [![Codacy code quality](https://app.codacy.com/project/badge/Grade/623f5ab312d4497c9e8161e547c95f44)](https://app.codacy.com/gh/yungSNAT/Laconic/dashboard) [![CodeQL](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml) [![OSV-Scanner](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml) [![依赖状态（laconic-check）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-check) [![依赖状态（laconic-tools）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-tools) [![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/Laconic.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/Laconic) [![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16132/badge)](https://www.bestpractices.dev/projects/16132)<br>
[![SLSA 构建来源](.github/assets/badges/slsa.svg)](https://github.com/yungSNAT/Laconic/attestations) [![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/yungSNAT/Laconic/releases/latest) [![release](https://img.shields.io/github/v/release/yungSNAT/Laconic?filter=laconic-check-v*&color=66023C&labelColor=000000&style=flat)](https://github.com/yungSNAT/Laconic/releases?q=laconic-check-v&expanded=true) [![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[安装](#install) · [使用](#use) · [变化](#what-changes) · [评估](#evaluation) · [检查器](#checker) · [始终开启](#always-on) · [开发](#development) · [致谢](#credits) · [许可证](#licence)

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md) · 简体中文 · [日本語](README.ja.md)

</div>

Laconic 是面向编程智能体和聊天助手的 AI“去 AI 味”（humanizer）与“no AI slop”技能。它让模型先给出答案，标明尚未核实的内容，答完即止，并要求模型保留读者需要的每一个事实、步骤和限定条件。它要求模型按照 Australian Government Style Manual 写出每一句原创文字，并按技能中列出的本项目规则覆盖其中部分要求。

要把 AI 写的文字改得更像人写的，请让智能体对其进行润色（humanise）。写作技能会去除 AI 写作模式，其设计目标是保留每一个事实、数字和限定条件，并让文字更短，而不是用刻意表演的个性来填充。检验这一承诺的[事实保留基准](evals/README.md#fact-survival-benchmark)尚未出结果。

<table>
<tr>
<td align="center" width="33%"><h3>4.63 对 4.07</h3>对比简单指令 'Answer concisely.'<br><sub><a href="#evaluation">本项目评分标准，45 个案例；阻断问题 6 个对 29 个</a></sub></td>
</tr>
</table>

该数据来自 Laconic 自带的评测框架，测于 2026 年 10 月 20 日，使用单一生成模型。[评估](#evaluation)一节给出了局限和复现命令。

<a id="install"></a>
## 安装

把下面这段粘贴给你的智能体：

```text
Install the laconic skill/plugin from https://github.com/yungSNAT/laconic, following the repository's AGENTS.md.
```

或者按照你所用智能体的[安装说明](INSTALL.md)操作。Claude Code：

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

重启智能体，然后输入 `/laconic`。它会在本次会话中一直生效，直到你说 'stop laconic'。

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

`tools/laconic-check` 是一个没有依赖的小型 Rust CLI。`lint` 会在 Markdown 文字中标出候选问题：长破折号、美式拼写、用作连词和介词的 'while' 和 'among'、双引号、疑似连续逗号、用单词写的数字、'5 %' 或 '$ 27.99' 中的空格、不符合 Style Manual 的日期和时间写法（如 '21st of September' 和年代 '1980's'）、与日期不符的星期几、拉丁缩写、聊天机器人式结束语、'Bottom line:' 或 'circle back' 之类的套话、刻意对比（'it's not X, it's Y'；'not just X but Y'）、无动词的揭晓式问句（'The result? A 40% cut.'）、'since the dawn of time' 之类的空泛开头，以及 'open-source' 或 'e-mail' 之类的多余连字符；它会跳过代码、URL 和引文。它还能不借助词典进行校对：'recieve'、'seperate'、'witholding' 之类的常见拼写错误、缺少撇号的缩写（'dont'）、用作代词的小写 'i'、重复的单词（'the the'，但 Wagga Wagga 和 'had had' 除外），以及标点前后多余或缺失的空格。它的词表只收录绝不构成单词的形式，因此人名和地名不会被标记。`--only possible-typo` 会加入一项可选的词典检查：一个只用了一次、有 5 个或更多字母的小写单词，若补回一个漏掉的字母或把 2 个对调的字母换回后恰好成为一个澳大利亚英语单词（如 'ledgrs'），就会被标出。它还会标出聊天工具的残留，如零宽字符、引用标记和 ChatGPT 跟踪标签（包括链接内的），以及能隐藏或重排文字的不可见字符：成串的 Unicode 标签字符（英格兰、苏格兰和威尔士旗帜除外）和双向控制字符。作为永远不会使 `lint` 失败的建议，它会标出：在 2 个或更多句子中使用插入语破折号（长破折号，或两侧有空格的短破折号、连字符或双连字符）的段落，其中围住同一插入语的一对只算一次；'could potentially' 和 'may possibly' 之类叠加的含糊措辞；以及连续 3 个或更多以粗体标签开头的列表项（'**Cause:** ...'）。`preserve` 报告编辑删掉的数字、大小和单位（'$47.3 million' 变为 '$47.3 billion'，'150 km' 变为 '150 miles'）、带日期的月份、'Thursday' 之类的星期名（自 0.6.0 起）、行内代码、URL、引文、'not'、'must'、'will'、'if'、'before'、'likely' 之类的词，以及 'up to' 和 'about 50%' 之类的界限，并因此判为失败。使用 `--loose` 时，表示频率、数量、能力、预测、原因或含糊语气的丢失词（如 'often'、'some'、'can'、'will'、'because' 或 'likely'）改为列出供检查，因为大幅改写常会去掉这样的词而不改变事实；丢失的含糊词仍可能夸大说法，因此请逐一阅读列出的词（自 0.6.0 起）。`--facts` 适用于可以自由改变措辞的改写：只有数字、数量、日期、引文、行内代码、URL 或对调的付款会导致失败，丢失或新增的语义词、名称和量词都列出供检查，丢失的 'not' 也不例外（自下一版本起）。所有模式都在整个编辑稿中查找每项事实，所以 'Rent is $500 and power is $300' 中两个金额对调后仍会通过；标识符只有放在反引号中才计入，链接只按 http 或 https 地址计入。数字会保留其符号、货币，以及金额或千位分隔数字外的会计括号，所以 '-3%' 变为 '3%'、'(1,200)' 变为 '1,200'、'$500' 变为 '£500' 都算改动；其他带括号的数字（如 '(62%)'）属于插入语。货币是数字前的符号（'$'、'£'、'¥'，或 Unicode Currency Symbols 区块中的符号，如 '€'、'₹' 和 '₩'），或数字后的 'dollars'、'euros' 或 'yen'，所以 '$30 billion' 和 '30 billion dollars' 相匹配。数字后的 'Pounds' 在任一文本把 '£' 与该数字一起写出时算作金额，否则算作重量。货币单词、Currency Symbols 区块的其余部分和 'pounds' 自 0.6.0 起支持。它把 'three' 和 '3'、'1000' 和 '1,000'、'5 per cent' 和 '5%' 视为同一数值，把 '45 to 60 minutes' 或 '45-60 minutes' 的两个界限都读作分钟（自 0.6.0 起），把 'didn't' 和 'did not' 视为相同，但区分 'can't' 和 'won't'，把 '5:00 p.m.' 和 '5pm' 视为同一时刻；不过 '5:30' 这样带冒号的数字只有在 'at' 或 'until' 之类的词之后、'am' 或 'pm' 之前，或在跟随某个时间的 'to' 或 'and' 之后才算时间，否则算作 2 个数字，如比例（自 0.6.0 起）；它会忽略最多 2 位数的有序列表标记，包括粗体的。它也会把编辑新增的内容（如编造的数字）作为建议列出；对于不得增加任何内容的改写，`--strict` 也会因此判为失败。编辑丢失或新增的由 2 或 3 个首字母大写单词组成的名称会列出供检查。从下一个版本起，替换当事方会导致失败：某个句子丢失了一个明确的名称，而编辑中对应的句子多了一个新的明确名称，或者 2 个明确的名称互换了位置。带有 'Ms' 之类的称谓、'Pty Ltd' 或 'Trust' 之类的实体后缀，或者是句子内部一串首字母大写的单词，就算明确的名称；位于句首、冒号之后、粗体中或标题行上的则不算。在同一句中把 'each'、'every' 或 'all' 缩小为 'most'、'some' 或 'many' 也会导致失败，使用 `--loose` 时则列出供检查。可能的反转也会列出供检查，且从不导致失败：编辑中的某句不带否定地陈述了原文某句所否定的内容，如 'is not cast' 变为 'is cast'；删掉刻意对比中被否定的那一半也会同时丢掉否定词，因此不会列出。在 AI Humanizer Benchmark 2026-10 和 2026-11 期的 693 篇商业改写中，它列出了 4 处，全是误报：2 篇改写用别的说法保留了原意（'So stop guessing'；'Otherwise ...'），2 篇匹配到了表达另一主张的句子（自 0.6.0 起）。它的最后一行给出两份文本按空白分隔的单词数，以及编辑稿占原文的比例。它并不理解语义，所以结果干净只说明排除了上述这些丢失。一条问题提示只是值得查看的理由，并不证明存在缺陷。

`laconic-check diff <original> <edited>` 按行显示编辑片段，并在删除、更改或新增 `preserve` 所报告项目（如数字、引文、否定、名称、量词或代码）的片段前加 '!'，方便审阅者找到它们。标出片段或项目时以退出状态 1 结束，所以与 `preserve` 不同，新增也会使它失败。移动的行显示为一次删除和一次插入，仅当 `preserve` 发现项目丢失时才会标出。下例中，编辑删去了费用，并把拒绝变成了承诺：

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

```bash
cargo run --manifest-path tools/laconic-check/Cargo.toml -- lint README.md
cargo run --manifest-path tools/laconic-check/Cargo.toml -- preserve original.md edited.md
```

`lint` 和 `preserve` 也被编译为 WebAssembly，可在浏览器中运行于 [yungsnat.github.io/Laconic](https://yungsnat.github.io/Laconic/)，从 `main` 构建。该页面是单个 HTML 文件，其内容安全策略会阻止一切网络请求，因此粘贴进去的文字不会离开本机；`web/index.html` 是其源文件，`tools/laconic-web` 是 WebAssembly crate。构建方法：

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --manifest-path tools/laconic-web/Cargo.toml
cargo run --manifest-path tools/laconic-tools/Cargo.toml -- web-page tools/laconic-web/target/wasm32-unknown-unknown/release/laconic_web.wasm laconic.html
```

每个 `laconic-check-v*` 发布版都附有 Linux（x86_64，静态链接）、Windows（x86_64）和 macOS（Apple silicon）的预编译二进制文件及 SHA-256 校验和；把二进制文件放到 PATH 中即可。从源码构建只需要 Rust。

对已经使用 [Vale](https://vale.sh) 的项目，`vale/Laconic` 是根据 `lint` 规则表生成的 Vale 样式，作为 `Laconic.zip` 包附在每个发布版中（自 0.6.0 起）。它涵盖可用正则表达式表达的规则；[vale/README.md](vale/README.md) 列出了无法表达的 16 条规则，以及其余规则与 `lint` 的不同之处。

自 0.4.0 起的发布版还为每个归档附带构建来源证明，以及 Scoop、Homebrew、winget 和 MCP Registry 的清单。其 MCP 包 `laconic-check.mcpb` 可一步安装到 Claude Desktop。用 `gh attestation verify <archive> --repo yungSNAT/Laconic` 校验下载的归档。Scoop 可直接从发布版安装：

```bash
scoop install https://github.com/yungSNAT/Laconic/releases/latest/download/laconic-check.json
```

运行 `brew install yungSNAT/tap/laconic-check` 即可从 [Homebrew tap](https://github.com/yungSNAT/homebrew-tap) 安装。每个发布版本也都包含 winget 清单。

[docs/rules.md](docs/rules.md) 按名称介绍每条规则，附有示例、依据的 Style Manual 页面和章节（没有则注明）以及它标记人类文字的频率；它还列出检查器覆盖了 Style Manual 的哪些章节。误报请通过[问题表单](https://github.com/yungSNAT/Laconic/issues/new?template=false-positive.yml)报告。[docs/pattern-coverage.md](docs/pattern-coverage.md) 把同类人性化技能列出的 26 种模式逐一对应到涵盖它的规则和写作技能章节：技能涵盖全部 26 种，`lint` 能以某种形式标出其中 8 种。

2026 年 12 月 6 日，`laconic-evals lint-speed` 用 `laconic-check` 0.6.1 的发布构建，对本仓库中 git 跟踪的 61 个 Markdown 文件（提交 0df68c9，2090389 字节）计时 `lint`，机器是一台运行 Linux 的 8 核 AMD Ryzen 7 4800H 笔记本，当时还与其他任务共用。连续 3 次运行各对全部文件检查 5 遍，中位耗时分别为 0.813 秒、0.727 秒和 0.642 秒；最慢的一次检查耗时 1.368 秒。它只为本检查器计时，不与任何其他工具比较。将 `laconic-check` 的发布构建放在 PATH 上，从仓库根目录重新运行：

```bash
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- lint-speed
```

2026 年 12 月 12 日，在 Linux x86-64 上将 `laconic-check` 0.9.0 与运行 Laconic 生成的 `vale/Laconic` 规则包的 Vale v3.30.0 在全部 65 个受跟踪 Markdown 文件（2,191,083 字节）上进行了直接对比：`laconic-check` 体积小 21.1x（1,499,960 对比 31,711,392 字节），冷启动 `--version` 快 13.8x（6.612 对比 91.510 ms；峰值 RSS 1,672 对比 29,284 KiB），匹配规则下检查 65 个文件快 8.1x（1.196 对比 9.717 s），峰值 RSS 低 90.0x（2,976 对比 267,952 KiB）。方法、校验和与注意事项见 [docs/lint-speed-benchmark.md](docs/lint-speed-benchmark.md)。

要在 CI 或 pre-commit 钩子中把 `lint` 用作门禁，以下选项决定它报告什么、何时失败：

| 选项 | 作用 |
| --- | --- |
| `--format <format>` | 选择输出格式：`text`（默认）、`json`（与 `--json` 相同）或 `sarif`（与 `--sarif` 相同）。 |
| `--json` | 输出一个 JSON 对象，包含 `scope`（'Checks house style, prose patterns and substance heuristics; never infers authorship.'）、`findings`（每项含 `file`、`line`、`column`、`rule`、`advisory`、`severity`、`confidence`、`message` 和 `url`）、`failing` 和 `suppressed`。 |
| `--sarif` | 为 GitHub code scanning 和其他 SARIF 查看器输出 [SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html) 日志：包含每条规则及其描述和链接，每个问题作为级别为 `warning`（若为建议则为 `note`）的结果，每条结果带 `severity` 和 `confidence` 属性且整次运行带 `scope`，用文件的绝对 `file` URI 定位（code scanning 会把它映射到仓库路径），列按 SARIF 的计数方式以 UTF-16 码元计。不能与 `--json` 同用；自 0.6.0 起。 |
| `--metrics` | 在问题之后，打印每个文件的文字指标；有 2 个或更多文件时，还打印合计。配合 `--json` 时，增加一个含 `files` 和 `overall` 的 `metrics` 对象。不能与 `--sarif` 同用；自 0.6.0 起。 |
| `--statistics` | 按从多到少的顺序，把按规则统计的问题数打印到标准错误；配合 `--json` 时，改为增加一个 `statistics` 数组（每项含 `rule` 和 `findings`）。问题和退出状态都不变。 |
| `--sample` | 按问题数从多到少，把触发的规则概况打印到标准错误：每条规则的问题数、涉及的文件数、每 1,000 词的问题数（按 `--metrics` 的方式计词）和最多 2 行示例。配合 `--json` 时，改为增加一个 `sample` 对象，含 `schema`（1）、`files`、`words` 和 `rules`（每项含 `rule`、`hits`、`files`、`per_1000_words`（没有词的文本为 null）和 `examples`（每项含 `file`、`line` 和 `text`））。问题和退出状态都不变。 |
| `--profile <name>` | 应用一种文体预设：`email`、`report`、`docs`、`chat` 或 `essay`。`laconic.toml` 或 `.laconic-check` 中的 `profile = <name>` 行作用相同，`--profile` 优先于它。自 0.6.0 起。 |
| `--disable <rules>` | 丢弃这些规则的问题；用逗号分隔，可重复。 |
| `--only <rules>` | 只保留这些规则的问题；`--disable` 优先。 |
| `--max-findings <n>` | 只有失败问题多于 n 个时才失败（默认 0）。 |
| `--warn` | 永不因问题而失败。 |
| `--commit-msg` | 把每个文件当作 Git 提交信息读取，忽略注释行和剪刀线以下的内容。 |
| `--config <file>` | 从此文件而不是 `laconic.toml` 或 `.laconic-check` 读取设置。 |

预设决定运行哪些规则、哪些规则会导致失败；不指定时，`lint` 不变。`email`、`report` 和 `essay` 会启用 [`unglossed-term`](docs/rules.md#unglossed-term)，这是一条建议性规则，针对前文没有 'Full Name (ACR)' 或 'ACR stands for' 之类说明、由 3 到 8 个大写字母组成的缩写；'BHP' 之类广为人知的形式和用于强调的大写词会通过。每个预设还会启用其他一些可选规则；[docs/rules.md](docs/rules.md) 在各条规则下注明是哪些。`--only unglossed-term` 可在不用预设时启用它。这 3 个预设会因 `stacked-hedge` 失败，`email` 和 `essay` 还会因 `bold-label`，`essay` 还会因 `clause-dashes`，`report` 还会因 `hyphen-consistency` 和 `acronym-before-definition` 失败。`chat` 会因 `stacked-hedge`、`bold-label` 和 `clause-dashes` 失败，并去掉 `acronym-before-definition` 和 `hyphen-consistency`；`docs` 去掉 `bold-label` 和 `acronym-before-definition`，并把 `number-word` 改为建议性。预设还会启用 5 条可选的实质启发式和聊天套话规则（自 0.6.0 起，默认均为建议性）：`email` 启用 `ai-placeholder`；`report` 和 `essay` 启用 `unanchored-magnitude`、`unattributed-superlative`、`unnamed-evidence` 和 `ai-placeholder`；`docs` 启用 `unattributed-superlative` 和 `ai-placeholder`；`chat` 启用 `ai-placeholder` 并因 `chat-filler` 失败。`docs` 还启用 [`broken-anchor`](docs/rules.md#broken-anchor) 和 [`broken-link`](docs/rules.md#broken-link)，链接的目标文件、标题或引用定义不存在时失败。`report`、`essay` 和 `docs` 还启用 [`reference-shape`](docs/rules.md#reference-shape)，这是一条检查格式错误的 ISBN 和 arXiv 标识符的建议性规则。因预设而导致失败的问题，其消息中不再有 '(advisory)'：

```text
$ printf 'Each member gets a QBR plan. This could potentially slip a week.\n' > memo.md
$ laconic-check lint memo.md; echo "exit $?"
memo.md:1:35: stacked-hedge: stacked hedge 'could potentially' (advisory); keep one qualifier at the confidence the source supports
exit 0
$ laconic-check lint --profile report memo.md; echo "exit $?"
memo.md:1:35: stacked-hedge: stacked hedge 'could potentially'; keep one qualifier at the confidence the source supports
memo.md:1:20: unglossed-term: 'QBR' is used without an earlier gloss (advisory); expand it at first use, as in 'Full Name (QBR)' or 'QBR (Full Name)'
exit 1
$ printf 'The quarterly business review (QBR) sets targets. Each member gets a QBR plan.\n' > glossed.md
$ laconic-check lint --only unglossed-term memo.md glossed.md; echo "exit $?"
memo.md:1:20: unglossed-term: 'QBR' is used without an earlier gloss (advisory); expand it at first use, as in 'Full Name (QBR)' or 'QBR (Full Name)'
exit 0
```

`--metrics` 只测量正文，跳过代码、URL、HTML 标签、front matter，以及除 `> [!NOTE]` 之类提示外的引文。它报告词数、句数、平均词长、长词（7 个或更多字母）的比例、名词化词（3 个或更多字母的词干后接 '-tion'、'-sion'、'-ment'、'-ness'、'-ity'、'-ance' 或 '-ence'）的比例、'logs, metrics and traces' 这样的 3 项列举，以及句长的平均值和中位数。它还统计被动句（'was approved'）、'very' 和 'really' 之类的强调词，以及 30 个词或更长的句子。它不改变任何问题或退出状态，因此可用来比较草稿和改写稿：

```text
$ printf 'We reviewed the logs, metrics and traces. The implementation of the measurement is complete.\n' > notes.md
$ laconic-check lint --metrics notes.md
metrics: notes.md: words=14 sentences=2 mean_word_len=5.43 long_words=35.7% nominalisations=14.3% triads=1 passives=0 intensifiers=0 sentence_len=mean 7.0 / median 7.0 long_sentences=0
```

在运行 `lint` 的目录中，`laconic.toml` 或 `.laconic-check` 文件（优先读取 `laconic.toml`）包含 `disable`、`only`、`profile`、`accept` 和 `max_findings`（`.laconic-check` 中为 `max-findings`）的 `key = value` 行，以及 `#` 注释行。`accept` 行列出 `us-spelling` 不再标记的纯字母单词，每个词按整词并区分大小写匹配，因此 `accept = color` 仍会标记句首的 'Color'（自 0.6.0 起）。`[protect]` 部分列出可豁免匹配区间内问题的作者短语（`phrases = [...]` 或每行一个短语，自 0.6.0 起）。命令行上的规则会追加到其列表中，`--max-findings` 会替换其计数：

```text
# The CSS property names color and center are expected here.
accept = color, center
# This project uses serial commas.
disable = serial-comma
```

```toml
# laconic.toml uses TOML arrays, max_findings and [protect] phrase exemptions.
accept = ["color", "center"]
disable = ["serial-comma"]
max_findings = 0

[protect]
phrases = ["deep dive"]
```

在设置之后，`[rules]` 部分存放项目自己的规则，每行一个短语：`id: phrase = replacement` 建议替换词，`id: phrase =` 禁用该短语（自 0.6.0 起）。每个问题把其规则命名为 `project/<id>`，`disable`、`only`、`--disable`、`--only` 和抑制注释都接受它；多行可以共用一个 id。短语是由字母和数字组成的一个或多个单词，单词内部可以有连字符或撇号。它在正文中按整词匹配，可以跨越换行，但从不在代码、URL 或引文中匹配。全小写时不区分大小写；含大写字母时只按原样匹配。与替换词完全一致的文字不会被标记，所以 `github = GitHub` 不会动 'GitHub'。项目问题与 Laconic 自身的问题一样会使 `lint` 失败。它们没有规则参考链接：在 `--json` 中 `url` 为 `null`，SARIF 日志把它们的规则列在 Laconic 规则之后，不带链接。格式错误的行或未知部分会让 `lint` 停止并给出该行的行号：

```text
[rules]
plain-words: utilise = use
plain-words: leverage = use
plain-words: in order to = to
plain-words: prior to = before
filler: going forward =
names: Javascript = JavaScript
```

要屏蔽某个问题，在它之前单独一行写一条注明其规则的注释。它只覆盖下一个非空行；对于每个没有屏蔽任何内容的规则名，`lint` 都会报告 `unused-suppression`，即使该注释屏蔽了另一条规则：

```markdown
<!-- laconic-check-disable-next-line us-spelling -->
Set the color property of the heading to red.
```

| 退出状态 | 含义 |
| --- | --- |
| 0 | `lint` 找到的失败问题不多于 `--max-findings` 允许的数量，或以 `--warn` 运行；`preserve` 没有发现删除，在 `--strict` 下也没有发现新增；`mcp` 读到输入末尾；`lsp` 在 `shutdown` 之后收到 `exit`；`hook` 回应了其事件；`--version` 或 `--help` 输出了其文本。 |
| 1 | `lint` 找到的失败问题多于允许的数量；`preserve` 发现有内容被删除，或在 `--strict` 下有内容被新增；`lsp` 未经 `shutdown` 就收到 `exit`，或其输入结束；`hook` 无法读取其事件、项目文件或未提交的 Markdown 文件，或 Git 因找不到仓库以外的原因失败。 |
| 2 | 用法错误；`hook` 以外的命令出现项目文件错误或读取错误；或 `mcp`、`lsp` 出现输入输出错误。出现读取错误后，`lint` 仍会检查其他文件（自 0.6.0 起）。 |

要通过 [pre-commit](https://pre-commit.com) 运行，把 `laconic-check` 放到 PATH 中并添加其钩子；提交信息钩子还需要 `pre-commit install --hook-type commit-msg`，以及 laconic-check 0.4.0 或更高版本，因为 0.3.0 没有 `--commit-msg`：

```yaml
repos:
  - repo: https://github.com/yungSNAT/Laconic
    rev: <commit>
    hooks:
      - id: laconic-check
      - id: laconic-check-commit-msg
```

在 GitHub Actions 中，组合 Action 会为运行器（Linux x86_64、Windows x86_64 或 Apple silicon 上的 macOS）下载 laconic-check 发布版，用发布版的 SHA-256 文件校验，然后检查并为每个问题添加注解。校验和能发现损坏或被替换的下载，但不能发现被攻破的发布版：

```yaml
- uses: actions/checkout@v7
- uses: yungSNAT/Laconic@<commit>
  with:
    version: 0.15.0    # the laconic-check release; 0.15.0 by default
    files: README.md   # one path a line; default: every .md and .markdown file Git tracks
    args: --warn       # further lint options
```

若想改为在 GitHub code scanning 中列出问题，把 `laconic-check` 放到 PATH 中，使用 0.6.0 或更高版本，给作业 `security-events: write` 权限并上传日志。使用 `--warn` 时，问题不会使该步骤失败，因此它只会因用法或读取错误而失败，这时也不会上传不完整的内容；如果也想因问题使作业失败，请添加上面的 Action 或另一个不带 `--warn` 的 `lint` 步骤：

```yaml
- run: laconic-check lint --sarif --warn README.md docs/*.md > laconic-check.sarif
- uses: github/codeql-action/upload-sarif@v4
  with:
    sarif_file: laconic-check.sarif
```

`lint -` 读取标准输入，因此智能体无需保存就能检查草稿。当 `laconic-check` 在 PATH 中时，两个技能都会在发送书面成果前运行它。它的美式到澳式单词表合并了一份手写列表，以及约 2,400 对从 [English Speller Database](https://github.com/en-wl/wordlist) 生成、并对照 Style Manual 审核过的词（`laconic-tools gen-au-words`）。植入缺陷测试会在干净的文字中为每条规则植入一个已知缺陷，要求检查器把每个缺陷恰好找出一次，且在干净文本上没有任何问题。校准测试在 2018 年和 2021 年发布的 3 份 Productivity Commission 报告（约 198,500 个单词的人类文字，CC BY 3.0 AU）上运行 `lint`，如果其 2,246 个问题、67 条建议（41 个插入语破折号段落、8 处叠加含糊措辞、14 个在定义前使用的缩略语，以及 4 个既写作合写又写作带连字符的复合词），或其中的 7 处套话、刻意对比和多余连字符有所增加，测试就会失败，以防人类文字上的问题出现净增长。2026 年 11 月 5 日的一次外部运行检查了 [jenna-russell/human_detectors](https://github.com/jenna-russell/human_detectors) 中提交 `afcf03d` 的 150 篇人类撰写的文章（110,723 个单词，大多是美式非虚构作品，未保存在此）：每 1,000 词 25.9 个问题，其中 97% 是本项目文风差异（双引号、美式拼写、长破折号、用单词写的数字、用词选择和连续逗号）。AI 痕迹规则触发了 18 次（每 1,000 词 0.16 次：8 处刻意对比、7 处套话、2 个揭晓式问句和 1 句聊天机器人式结束语），尚未标注真伪。这些文章是纯文本，所以这次运行没有测试 `bold-label`。

2026 年 11 月 13 日，`preserve` 在 [AI Humanizer Benchmark](https://huggingface.co/datasets/ai-humanizer-benchmark/ai-humanizer-benchmark) 2026-10 期中 11 款商业去 AI 味工具的 363 篇改写上运行，其结果与论文 [Humanized but Still True?](https://arxiv.org/abs/2611.00359) 随附发布的逐篇事实判定进行了比较。[evals/README.md](evals/README.md#fact-audit-agreement) 给出固定版本和命令：

| 论文标记的文档类型 | 文档数 | laconic-check 0.4.0 | laconic-check 0.5.0 | 带 `--loose` 的 `main` | 带 `--facts` 的 `main` |
| --- | --- | --- | --- | --- | --- |
| 有任何单元被改动 | 105 | 105 篇失败 | 105 篇失败 | 105 篇失败 | 96 篇失败 |
| 数字被改动 | 47 | 44 篇报告删除了数字或数量 | 43 | 43 | 43 |
| 3 个及以上单词的引文被改动 | 58 | 58 篇报告删除了引文 | 58 | 58 | 58 |
| 名称被改动 | 28 | 20 篇列出待查名称 | 20 | 20 | 20 |
| 所有单元都保留 | 258 | 17 篇通过；224 篇只因语义词失败；0 篇因月份、行内代码或 URL 失败；17 篇因数字、数量或引文失败 | 23 篇通过；222；0；13 | 64 篇通过；182；0；12 | 246 篇通过；0；0；12 |

`--facts` 一列于 2026 年 12 月 25 日测得。它放行的 9 篇有改动的改写只丢失了名称或 'first' 一词，而该模式不会因此判为失败。

`laconic-check instructions` 输出编程智能体在仓库中使用检查器所需的内容：`lint` 和 `preserve` 检查什么、如何阅读和处理一条发现、如何在 CI 中设卡，以及如何设置 `laconic.toml`。`laconic-check instructions config` 列出项目文件的键，`laconic-check instructions rules` 列出每条规则，以及它是否会让 `lint` 失败、是否需要选择启用。`laconic-check mcp` 以提示 `instructions` 提供相同内容。

`laconic-check mcp` 通过标准输入输出把 `lint` 和 `preserve` 作为 MCP 工具提供，无需另外安装任何东西。`preserve` 工具接受 `loose: true`，作用与 `--loose` 相同，也接受 `facts: true`，作用与 `--facts` 相同（自下一版本起）；`lint` 工具与 `lint` 一样，应用服务器运行目录中的 `laconic.toml` 或 `.laconic-check` 文件，每次调用都重新读取；文件格式错误时，调用会返回一个指出其行号的错误（两者均自 0.6.0 起）：

```bash
claude mcp add --scope user laconic-check -- laconic-check mcp
```

它包含在 laconic-check 0.3.0 及更高版本中。

`laconic-check lsp` 是通过标准输入输出运行的语言服务器，让编辑器在你输入时显示 `lint` 的问题（自 0.6.0 起）。每当打开的 Markdown 文档发生变化，它就检查一遍，并把每个问题标为警告（若为建议则为提示），链接到对应规则。它应用包含该文档的工作区文件夹（文件夹嵌套时取最内层）中的 `laconic.toml` 或 `.laconic-check` 文件，并把无法读取或解析的文件作为错误显示在第一行。自 0.6.0 起，凡规则知道唯一替换写法之处，它还提供快速修复，例如美式拼写、用文字写的数字、拉丁缩写、时间或日期格式、双引号和不可见字符。修复只改动被标出的文字，而且只在你选择时才应用（Neovim 中为 `gra`，Helix 中为 `space a`）。需要改写的规则，例如长破折号、套话和可能的连续逗号，不提供修复。修复会注明文档的版本，因此编辑器会拒绝在文本改动之后才到达的修复，而不会把它应用到错误的位置。不声明接受这种编辑的编辑器得不到修复，唯一的例外是 Neovim，它接受这种编辑但不作声明。Neovim 不检查文档第一次改动之前生成的修复，因此只有在文档打开后发生过改动时它才会得到修复。在 Neovim 0.11 或更高版本中（它会把包含 `laconic.toml`、`.laconic-check` 或 `.git` 的文件夹作为工作区文件夹）：

```lua
vim.lsp.config('laconic_check', {
  cmd = { 'laconic-check', 'lsp' },
  filetypes = { 'markdown' },
  root_markers = { 'laconic.toml', '.laconic-check', '.git' },
})
vim.lsp.enable('laconic_check')
```

在 Helix 的 `languages.toml` 中，该列表会替换 Helix 默认的 Markdown 服务器，因此请把你使用的其他服务器也加进去：

```toml
[language-server.laconic-check]
command = "laconic-check"
args = ["lsp"]

[[language]]
name = "markdown"
language-servers = ["laconic-check"]
```

`laconic-check hook` 是适用于 Claude Code 和 Codex 的 Stop 钩子，添加之前处于关闭状态（自 0.6.0 起）。当智能体即将结束本轮时，它会用仓库顶层的 `laconic.toml` 或 `.laconic-check` 文件，检查包含会话目录的仓库中未提交的 Markdown（已暂存、未暂存和未跟踪的）。如果 `lint` 会失败，它会请智能体先查看失败的问题，并列出最多 50 个。每轮只请求一次，因此当某个问题是误报时，智能体仍可结束。它也会检查你自己未提交的编辑，而不只是智能体的。在 Claude Code 中，把下面的内容加到 `.claude/settings.json` 或 `~/.claude/settings.json`；Codex 从 `~/.codex/hooks.json` 读取同样的配置块，并会把新钩子标为不受信任，直到你在 `/hooks` 中审核它：

```json
{
  "hooks": {
    "Stop": [
      { "hooks": [{ "type": "command", "command": "laconic-check hook", "timeout": 60 }] }
    ]
  }
}
```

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
