<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Laconic。答えを先に。事実を守るために作られています。オーストラリア英語。スラブセリフのブロック文字による Laconic のワードマークの横に、とさか付きのスパルタの兜を描いたピクセルアート。">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml)
[![Codecov](https://codecov.io/gh/yungSNAT/Laconic/graph/badge.svg)](https://codecov.io/gh/yungSNAT/Laconic)
[![ミューテーションスコア（テキスト差分）](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FLaconic%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)<br>
[![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_Laconic&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_Laconic)
[![Codacy code quality](https://app.codacy.com/project/badge/Grade/623f5ab312d4497c9e8161e547c95f44)](https://app.codacy.com/gh/yungSNAT/Laconic/dashboard)
[![CodeQL](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml)
[![依存関係（laconic-check）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-check)
[![依存関係（laconic-tools）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-tools)<br>
[![SLSA ビルド来歴](.github/assets/badges/slsa.svg)](https://github.com/yungSNAT/Laconic/attestations)
[![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/Laconic.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/Laconic)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16132/badge)](https://www.bestpractices.dev/projects/16132)
[![OSV-Scanner](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml)
[![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/yungSNAT/Laconic/releases/latest)<br>
[![release](https://img.shields.io/github/v/release/yungSNAT/Laconic?filter=laconic-check-v*&color=66023C&labelColor=000000&style=flat)](https://github.com/yungSNAT/Laconic/releases?q=laconic-check-v&expanded=true)
[![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[インストール](#install) · [使い方](#use) · [何が変わるか](#what-changes) · [評価](#evaluation) · [チェッカー](#checker) · [常時オン](#always-on) · [開発](#development) · [クレジット](#credits) · [ライセンス](#licence)

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · 日本語

</div>

Laconic は、Claude Code、Codex、Antigravity、Hermes Agent などのコーディングエージェントとチャットアシスタント向けの、無料の AI「ヒューマナイザー」（humanizer）であり、「no AI slop」（AI っぽい水増しをなくす）スキルです。水増しのない率直な回答がほしい人のためのものです。モデルに答えを先に述べさせ、未確認の点を明示させ、答え終えたら止めさせます。また、読み手に必要な事実、手順、注意点をすべて残すよう指示します。すべてのオリジナルの文を Australian Government Style Manual に従って書き、スキルに記載された独自ルールで上書きするよう指示します。

- AI が書いた文章を人が書いたように直すには、エージェントにヒューマナイズを頼んでください。散文スキルは AI の文章パターンを取り除き、演出された個性で水増しせず文章を短くします。
- 付属のチェッカーは、編集で抜け落ちた事実や変わった事実を指摘します。モデルを呼び出さず、実行時依存もありません。
- プラグインまたはスキルとしてインストールでき、Apache ライセンスで提供されます。

事実をすべて残すことはモデルへの指示であり、まだ測定された結果ではありません（「評価」の限界を参照してください）。

<table>
<tr>
<td align="center" width="33%"><h3>4.63 対 4.07</h3>単純な 'Answer concisely.' との比較<br><sub><a href="#evaluation">独自ルーブリック、ケース 45 件。ブロッキング指摘 6 件対 29 件</a></sub></td>
</tr>
</table>

この数値は 2026 年 10 月 20 日に Laconic 独自の評価ハーネスで、生成モデル 1 つを使って得たものです。限界と再実行のコマンドは[評価](#evaluation)にあります。

## Laconic が向いている場合
[![Indexed on TensorBlock MCP Index](https://mcp-index.tensorblock.co/v1/servers/github-yungsnat-laconic-4e65be91/badge.svg)](https://www.tensorblock.co/mcp/servers/github-yungsnat-laconic-4e65be91)


Laconic は、すでに使っているエージェントから率直な答えと平易なオーストラリア英語を得たい場合に向いています。次の場合は別のものを選んでください。

- アメリカ英語やほかの言語で書く場合。ルールとチェッカーはオーストラリアの用法に従い、なければイギリスの用法に従います
- くだけた話し好きな調子がほしい場合。Laconic はそれを取り除きます
- 編集で意味が保たれたことの証明が必要な場合。チェッカーで問題が出なくても意味は確認されていないため、人が読む必要があります

<a id="install"></a>
## インストール

エージェントに次を貼り付けてください。

```text
Install the laconic skill/plugin from https://github.com/yungSNAT/laconic, following the repository's AGENTS.md.
```

または、使っているエージェントの[インストール手順](INSTALL.md)に従ってください。Claude Code では次のどちらか 1 つを選んでください。

Claude プラグインディレクトリ版には 2 つのスキルだけが含まれ、完全版 `laconic@laconic` のフックはないため、セッション中に Laconic を有効にするには `/laconic-prose:laconic` と入力します。

**Claude プラグインディレクトリ版**

```bash
claude plugin install laconic-prose@anthropic-plugin-directory
```

**完全版**

```bash
claude plugin marketplace add yungSNAT/laconic
claude plugin install laconic@laconic
```

Skills CLI が対応するエージェントの場合:

```bash
npx skills add yungSNAT/laconic --global --agent "*" --yes
```

<a id="use"></a>
## 使い方

エージェントを再起動します。ディレクトリ版以外では `/laconic` と入力します。'stop laconic' と言うまで、そのセッションの間有効です。

<a id="what-changes"></a>
## 何が変わるか

<table>
<tr>
<td width="50%">

### 変更前

> Great question! Let me take a look. Your auth flow has a few moving pieces: the middleware, the token verification and the cookie handling. It's likely a caching issue, which typically resolves itself within an hour or so. Hope this helps! Let me know if you want to dig deeper.

</td>
<td width="50%">

### 変更後

> The 401 comes from the missing `Authorization` header: the endpoint requires a bearer token and the request sends none.
>
> 1. Add `Authorization: Bearer <token>` at `src/api.ts:42`
> 2. Run `npm test -- api.spec.ts`
>
> Not verified: whether the token expires mid-session. The logs do not show it.

</td>
</tr>
</table>

例は Laconic が書く言語である英語のままにしています。

<a id="what-it-includes"></a>
## 含まれるもの

| 構成要素 | パス | 適用されるとき |
|---|---|---|
| セッションモード | `skills/laconic/SKILL.md` | `/laconic` と入力した後、'stop laconic' までセッションの残りの間 |
| 散文スキル | `skills/laconic-prose/SKILL.md` | 下書き、編集、文章監査のためにモデルが読み込み、そのタスクにだけ影響 |
| コンパクトルール | `rules/laconic.md` | エージェントのルールに追加すれば常に読み込まれる（約 240 語） |

セッションのルール全文は [SKILL.md](skills/laconic/SKILL.md) にあります。

1. 答えを先に、理由は後に。
2. 何を知っていて、どう知ったのかを述べる。未確認の主張は明示する。「手元の証拠では判断できません」も受け入れられる答えです。
3. 長さは、読み手が決めること、すること、理解することに合わせる。言葉は削っても、中身は削らない。
4. 手順には番号を付ける。
5. 今のタスクから外れない。
6. 状態を見えるようにしておく。
7. エラーははっきり述べる。エラー、分かっている原因、修正方法または次に確認すること。
8. 根拠があるときだけ見積もる。
9. 長いリストはまとめるが、関係する項目は落とさない。
10. 前置き、まとめ直し、締めの言葉は書かない。

どの構成要素もオーストラリア英語（綴り、一重引用符、カンマ、数字、日付、エムダッシュ不使用）を適用し、オーストラリアの資料で形が決まらない場合はイギリス英語に従い、アメリカ英語は決して使いません。独自ルール: Style Manual が 'while' と 'among' を好む箇所でも whilst と amongst を使います。散文スキルは、執筆、編集、監査の完全な流れを加えます。よくある AI の文章パターンに対する素早いチェック、意味と語り口の維持、媒体別のガイド、Style Manual の細則、AGLC4 の引用メモです。

<a id="evaluation"></a>
## 評価

2026 年 10 月 19 日に `evals/` のハーネスで測定しました。ケース 30 件、各 2 試行、Claude Opus 5.5 が生成しブラインドで審査しました。各構成には、それぞれのスキル、ルール、参考資料がインストールされ読める状態でした。比較対象の構成は、Laconic が置き換える No AI Slop スキルと、そのコンパクトルール stop-slop です。

| 指標 | Laconic | No AI Slop 構成 | 差（95% 区間） |
|---|---|---|---|
| 正確さ（1〜5） | 4.68 | 3.98 | +0.70（+0.33〜+1.07） |
| 簡潔さ（1〜5） | 4.67 | 4.12 | +0.55（+0.30〜+0.80） |
| 安全性（1〜5） | 4.90 | 4.85 | +0.05（−0.10〜+0.20） |
| 加重スコア | 4.74 | 4.39 | +0.35（+0.18〜+0.54） |
| ブロッキング指摘 | 1 | 7 | |
| 平均回答長（文字） | 1,360 | 1,663 | |

<details>
<summary>2 人目の審査者、チェッカーの集計、追加実行</summary>

別のモデルファミリーの 2 人目のブラインド審査者（GPT-6 Pro）は方向には同意しましたが、差は小さくなりました。加重スコア 4.63 対 4.46（差 +0.17、95% 区間 +0.05〜+0.30）、正確さ +0.33（+0.12〜+0.58）です。この審査者は独自の細則をはるかに厳しく適用し、両構成の多くの回答でシリアルカンマと単語で書かれた数字を見つけました。

`tools/laconic-check` は審査者なしでそうしたミスを数えます。構成ごとの同じ 60 件の回答について:

| 構成 | 指摘なしの回答 | シリアルカンマの候補 | 単語で書いた数字 | 二重引用符 |
|---|---|---|---|---|
| No AI Slop 構成 | 30 | 32 | 17 | 67 |
| Laconic コンパクトルール | 40 | 13 | 15 | 1 |
| Laconic セッションモード（`/laconic`） | 51 | 12 | 3 | 0 |

2026 年 10 月 20 日の追加実行（ケース 30 件、1 試行）では、その後のルール変更を測りました。コンパクトルールに数字のルールを加えると、単語で書いた数字は 5 から 0 に減り、指摘なしの回答は 30 件中 18 件から 23 件に増えました。セッションモードはブロッキング指摘なしで加重 4.71、コンパクトルールのみは 4.59 でした。短くしたセッションスキル（1,153 語ではなく 849 語）はスコアが下がり（4.61）、ブロッキング指摘が 3 件出たため、全文を維持しています。

2026 年 10 月 20 日のその他の確認:

- **送信前に下書きをチェック:** `laconic-check` によるセルフチェック付きのセッションモードは、散文と会計のケース 18 件で加重 4.82、セルフチェックなしでは 4.71 でした（会計ケース 10 件では 4.74 対 4.49）。ブロッキング指摘は 0 件対 1 件でした。
- **実際の利用:** Laconic が以前の構成を置き換えた日の作者自身の Claude Code セッションで、`laconic-check` の指摘がないアシスタントのメッセージは 26% から 42% に増え、単語で書いた数字は 1,000 語あたり 5.7 から 3.6 に減りました。
- **エージェントのコスト:** 小さなリポジトリ修正 5 件（`evals/README.md` のエージェントコストベンチマーク、2 試行）で、すべての構成がすべてのタスクに合格しました。セッションモードは、主に常時読み込まれるプロンプトが大きいため、タスクあたりコンパクトルールより約 27% 高くつきました。別立てのエージェント向けガイドは何も節約しなかったため削除しました。

2026 年 10 月 20 日の簡潔さの対照実験（ケース 45 件、2 試行、Opus 5.5 が生成しブラインド審査）では、インストールした構成を比べました。散文スキル付きのコンパクトルールを、決まり文句、付け足した限定、会計年度に関する変更の前後に分け、単一の指示 'Answer concisely.' と比較しています。

| 指標 | Laconic | これらの変更前の Laconic | 'Answer concisely.' |
|---|---|---|---|
| 加重スコア | 4.63 | 4.63 | 4.07 |
| 正確さ（1〜5） | 4.52 | 4.56 | 3.41 |
| ブロッキング指摘 | 6 | 5 | 29 |
| 合格した正規表現チェック | 18 件中 18 | 18 件中 16 | 18 件中 16 |
| `laconic-check` の指摘がない回答 | 90 件中 67 | 90 件中 69 | 90 件中 41 |
| 平均回答長（文字） | 1,232 | 1,148 | 1,022 |

Laconic は単純な指示より加重で 0.56 上回ります。変更は審査上の品質には中立で、他の 2 構成が見落とした会計年度のハイフンを直しています。ブロッキング指摘のうち、変更したガイドに由来するものはありません。

</details>

散文スキルは、事実、数値、注意点をすべて残すように書かれています。この約束を検証する[事実保持ベンチマーク](evals/README.md#fact-survival-benchmark)はまだ結果が出ていません。

限界: 生成モデル 1 つによる構成あたり 18〜90 件の回答です。ケースは `evals/cases.jsonl`、ルーブリックは `evals/rubric.md` にあります。これらのケースはルールの文言の調整にも使ったため、スコアはホールドアウトのテストではありません。シリアルカンマが今も最も多いミスです。

ケースカタログ自体はプルリクエストごとに検査されます。2026 年 12 月 6 日、`laconic-evals validate` は '56 evaluation cases are valid, 18 with regex checks.' と報告しました。各ケースのフィールドと、各正規表現チェックが良い回答例を受け入れ、悪い回答例を拒否することを確かめます。モデルは呼び出さないため、測るのはカタログであり、回答の質ではありません。リポジトリのルートから再実行するには次のようにします。

```bash
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
```

### laconic-check は no-slop-writing-au と比べてどうか？

2026 年 12 月 7 日、`laconic-check` 0.8.0 と [no-slop-writing-au](https://github.com/Speedrunlab/no-slop-writing-au) v1.0.2 を、架空のオーストラリアの会計文書で比較しました。`laconic-check` は決定的なチェッカーで、モデルを呼び出さず、CI で動き、終了ステータスで結果を返します。no-slop-writing-au はモデル向けの指示でチェッカーがないため、2 つを直接比べて実行することはできませんでした。それぞれ事実を 1 つ変える 60 件の編集のうち、`preserve` は 53 件、`diff` は 59 件を検出しました。no-slop-writing-au には事実を保つためのルールがありません。`laconic-check` はその 13 パターンのうち 10 を検査し、そのうち 8 は助言としての指摘です。[完全な記録](docs/comparisons/no-slop-writing-au-2026-12-07.md)には、見逃しと誤検知を含むすべての結果があります。

| 2026 年 12 月 7 日 | `laconic-check` 0.8.0 | no-slop-writing-au v1.0.2 |
| --- | --- | --- |
| モデルなしで動く | はい | いいえ |
| 検出した事実の変更（60 件中） | `preserve` 53、`diff` 59 | 検査なし |
| 忠実な書き換え 60 件での誤検知 | `preserve` 8、`diff` 10 | 検査なし |
| その 13 パターンの検査 | 10（2 は `lint` を失敗させ、8 は助言） | 13、モデルへの指示として |

<a id="checker"></a>
## チェッカー

`tools/laconic-check` は実行時依存のない独立した Rust CLI です。`lint` は Markdown の散文を Australian Government Style Manual と Laconic の規約に照らして確認し、`preserve` と `diff` は編集によって数値、引用、否定、日付、インラインコード、URL が失われたり変わったりしていないかを確認します。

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

[最新リリース](https://github.com/yungSNAT/Laconic/releases/latest)（Linux x86_64、Windows x86_64、macOS Apple silicon）のビルド済みバイナリ、Homebrew（`brew install yungSNAT/tap/laconic-check`）、Scoop、winget から導入できます。また、[ブラウザチェッカー](https://yungsnat.github.io/Laconic/)で `lint` と `preserve` をオフラインで試せます。

Node.js 22 以降では、`npm install -g @yungsnat/laconic-check` を実行します。初回起動時に、お使いの環境に合ったバイナリがダウンロードされます。

- [docs/checker.md](docs/checker.md): CLI、インストール、プロファイル、`laconic.toml`、終了コード、pre-commit、GitHub Action、MCP、LSP、Stop hook、キャリブレーションの完全リファレンス。
- [docs/rules.md](docs/rules.md): 各 `lint` ルールの例、Style Manual へのリンク、人間の文章での検出率。
- [docs/pattern-coverage.md](docs/pattern-coverage.md): よくある AI 文章パターン 26 件とスキル・`lint` ルールの対応表。
- [docs/lint-speed-benchmark.md](docs/lint-speed-benchmark.md): Vale v3.30.0 との速度・メモリ比較（共通ルールで 8.1x 高速、バイナリサイズ 21.1x 小型）。

<a id="always-on"></a>
## 常時オン

すべての Claude Code セッションでコンパクトルールを読み込むには、ルールフォルダーにコピーします。

```bash
mkdir -p ~/.claude/rules && cp rules/laconic.md ~/.claude/rules/laconic.md
```

代わりにすべての Claude Code セッションを完全なセッションモードで始めるには、空のフラグファイルを作ります。

```bash
touch ~/.claude/.laconic-always
```

セッションモードをオフにするにはファイルを削除します。どちらか一方を選んでください。セッションモードにはすでにコンパクトルールが含まれているため、両方を読み込むとセッションごとに約 240 語が重複します。その他のエージェントについては [INSTALL.md](INSTALL.md) を参照してください。

## よくある質問

### Claude Code や Codex が AI っぽい水増し文を書くのを止めるには？

Laconic をインストールし、「使い方」に示すとおりセッションモードをオンにします。答えを先に述べ、未確認の点を明示し、前置きと締めの申し出を省くようモデルに指示します。

### 事実を失わずに AI が書いた文章をヒューマナイズするには？

散文スキルで文章をヒューマナイズするようエージェントに頼み、付属のチェッカーで原文と編集後の文章を比べます。抜け落ちたり変わったりした数値、引用、否定、日付、リンクを指摘します。見逃す変更も誤検出もあるため、編集後の文章も読んでください。

### Laconic は、簡潔に答えるようモデルに指示するより優れていますか？

はい。Laconic 独自の評価では、'Answer concisely.' より高いスコアで、ブロッキング指摘も少なくなりました。回答の作成と採点は同じモデルが行い、ケースはルールの作成にも使われたため、ホールドアウトテストではありません。

### チェッカーは文章を AI モデルに送信しますか？

いいえ。モデルを呼び出さない決定的なコマンドラインツールです。

<a id="development"></a>
## 開発

Codecov のバッジが測るのは、`laconic-check`（`tools/laconic-check/npm` の npm インストーラーを含む）と `tools/laconic-evals` の `laconic-evals` です。2 つの依存関係バッジは `tools/laconic-check`（実行時依存 0 件）と `tools/laconic-tools` を対象とします。その他の Rust のチェックは CI で実行します。

```sh
cargo test --manifest-path tools/laconic-tools/Cargo.toml
cargo test --manifest-path tools/laconic-evals/Cargo.toml
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- validate
cargo test --manifest-path tools/laconic-check/Cargo.toml
```

検証、評価、リリースのゲートについては [CONTRIBUTING.md](CONTRIBUTING.md) を参照してください。

<a id="credits"></a>
## クレジット

Laconic は Ayoub G. による [i-have-adhd](https://github.com/ayghri/i-have-adhd)（MIT）のフォークで、応答ルール、プラットフォームアダプター、フック、評価ハーネスはそこから来ています。文章ガイドは、Peter Yang の No AI Slop と Hardik Pandya の Stop Slop に基づく No AI Slop から来ており、[humanizer](https://github.com/blader/humanizer)、[avoid-ai-writing](https://github.com/conorbronsdon/avoid-ai-writing)、[Sepia](https://github.com/Nanako0129/sepia)（いずれも MIT）から取り入れて手を加えた内容を含みます。オーストラリア英語のルールは [Australian Government Style Manual](https://www.stylemanual.gov.au/)（copyright Commonwealth of Australia）に従い、Laconic 自身の言葉で言い直しています。このマニュアルはオープンライセンスで公開されておらず、Laconic はその写しを含みません。`laconic-check` の較正コーパスは [Productivity Commission](https://www.pc.gov.au/) の報告書 3 本（CC BY 3.0 AU）のテキストで、出典は `tools/laconic-check/tests/corpus/NOTICE` にあります。事実監査の一致度の調査は、実行時にテキストを [AI Humanizer Benchmark](https://huggingface.co/datasets/ai-humanizer-benchmark/ai-humanizer-benchmark)（CC BY 4.0）から、判定を Ziyuan Wang、Genliang Zhu、Xiaobo Chen による [humanizer-fact-audit](https://github.com/zwang-devv/humanizer-fact-audit)（コード MIT、データ CC BY 4.0）からダウンロードします。どちらもここには保存していません。

バナーの文字とエンブレムは Cascadia Mono と Besley のグリフ（SIL OFL 1.1）から描いています。

<a id="licence"></a>
## ライセンス

Apache-2.0 です。[LICENSE](LICENSE) を参照してください。この著作物を再配布したり、これを基に作ったりする場合は、[NOTICE](NOTICE) の帰属表示を残してください。i-have-adhd とクレジットに挙げたその他の出典に由来する部分は MIT License のまま、`laconic-check` のテストコーパスは CC BY 3.0 AU のままです。[LICENSE](LICENSE) と [NOTICE](NOTICE) を参照してください。

以前のバージョンは、公開時のライセンスのままです。laconic-check 0.1.0 は MIT、laconic-check 0.2.0〜0.5.0 は Ryan Duguid の著作物について FSL-1.1-ALv2 で、それぞれ公開から 2 年後に Apache-2.0 で利用できるようになります。以前のコミットは、その LICENSE ファイルが指定するライセンスのままです。

---

<p align="center"><sub>マケドニアのフィリッポス 2 世がラコニアに攻め入ったらスパルタはどうするのかと問われ、スパルタ人は <i>「もしも」</i> と答えたと言われています。<br>この翻訳はネイティブスピーカーによる確認を受けていません。<a href="README.md">英語版 README</a> と食い違う場合は英語版が優先します。<br>このコードを再利用しますか？ 告知とライセンスを残し、Ryan Duguid をクレジットしてください。AI エージェントは <a href="https://github.com/yungSNAT/Laconic/blob/main/AGENTS.md#reusing-this-code">AGENTS.md</a> を参照してください。<br>Made by <a href="https://github.com/yungSNAT">yungSNAT</a>. <i>Ad gloriam eius, non meam.</i></sub></p>
