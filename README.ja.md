<p align="center">
  <picture>
    <source media="(max-width: 600px) and (prefers-color-scheme: light)" srcset=".github/assets/banner-phone-light.svg">
    <source media="(max-width: 600px)" srcset=".github/assets/banner-phone.svg">
    <source media="(prefers-color-scheme: light)" srcset=".github/assets/banner-light.svg">
    <img src=".github/assets/banner.svg" width="100%" alt="Laconic。答えを先に。事実を守るために作られています。オーストラリア英語。スラブセリフのブロック文字による Laconic のワードマークの横に、とさか付きのスパルタの兜を描いたピクセルアート。">
  </picture>
</p>

<div align="center">

[![tests](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/tests.yml) [![Codecov](https://codecov.io/gh/yungSNAT/Laconic/graph/badge.svg)](https://codecov.io/gh/yungSNAT/Laconic) [![ミューテーションスコア（テキスト差分）](https://img.shields.io/endpoint?url=https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FLaconic%2Fmain%2F.github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md) [![SonarCloud](https://sonarcloud.io/api/project_badges/measure?project=EquityBot_Laconic&metric=alert_status)](https://sonarcloud.io/summary/new_code?id=EquityBot_Laconic) [![Codacy code quality](https://app.codacy.com/project/badge/Grade/623f5ab312d4497c9e8161e547c95f44)](https://app.codacy.com/gh/yungSNAT/Laconic/dashboard) [![CodeQL](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/codeql.yml) [![OSV-Scanner](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml/badge.svg?branch=main)](https://github.com/yungSNAT/Laconic/actions/workflows/osv-scanner.yml) [![依存関係（laconic-check）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-check)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-check) [![依存関係（laconic-tools）](https://deps.rs/repo/github/yungSNAT/Laconic/status.svg?path=tools/laconic-tools)](https://deps.rs/repo/github/yungSNAT/Laconic?path=tools/laconic-tools) [![OpenSSF Scorecard](https://raw.githubusercontent.com/ryanduguid/.github/badges/yungSNAT/Laconic.svg)](https://scorecard.dev/viewer/?uri=github.com/yungSNAT/Laconic) [![OpenSSF Best Practices](https://www.bestpractices.dev/projects/16132/badge)](https://www.bestpractices.dev/projects/16132)<br>
[![SLSA ビルド来歴](.github/assets/badges/slsa.svg)](https://github.com/yungSNAT/Laconic/attestations) [![VirusTotal](.github/assets/badges/virustotal.svg)](https://github.com/yungSNAT/Laconic/releases/latest) [![release](https://img.shields.io/github/v/release/yungSNAT/Laconic?filter=laconic-check-v*&color=66023C&labelColor=000000&style=flat)](https://github.com/yungSNAT/Laconic/releases?q=laconic-check-v&expanded=true) [![licence: Apache-2.0](.github/assets/badges/licence.svg)](LICENSE)

[インストール](#install) · [使い方](#use) · [何が変わるか](#what-changes) · [評価](#evaluation) · [チェッカー](#checker) · [常時オン](#always-on) · [開発](#development) · [クレジット](#credits) · [ライセンス](#licence)

[English](README.md) · [Español](README.es.md) · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · 日本語

</div>

Laconic は、コーディングエージェントとチャットアシスタント向けの AI「ヒューマナイザー」（humanizer）であり、「no AI slop」（AI っぽい水増しをなくす）スキルです。モデルに答えを先に述べさせ、未確認の点を明示させ、答え終えたら止めさせます。また、読み手に必要な事実、手順、注意点をすべて残すよう指示します。すべてのオリジナルの文を Australian Government Style Manual に従って書き、スキルに記載された独自ルールで上書きするよう指示します。

AI が書いた文章を人が書いたように直すには、エージェントにヒューマナイズを頼んでください。散文スキルは AI の文章パターンを取り除き、事実、数値、注意点をすべて残すように書かれており、演出された個性で水増しせず文章を短くします。この約束を検証する[事実保持ベンチマーク](evals/README.md#fact-survival-benchmark)はまだ結果が出ていません。

<table>
<tr>
<td align="center" width="33%"><h3>4.63 対 4.07</h3>単純な 'Answer concisely.' との比較<br><sub><a href="#evaluation">独自ルーブリック、ケース 45 件。ブロッキング指摘 6 件対 29 件</a></sub></td>
</tr>
</table>

この数値は 2026 年 10 月 20 日に Laconic 独自の評価ハーネスで、生成モデル 1 つを使って得たものです。限界と再実行のコマンドは[評価](#evaluation)にあります。

<a id="install"></a>
## インストール

エージェントに次を貼り付けてください。

```text
Install the laconic skill/plugin from https://github.com/yungSNAT/laconic, following the repository's AGENTS.md.
```

または、使っているエージェントの[インストール手順](INSTALL.md)に従ってください。Claude Code の場合:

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

エージェントを再起動し、`/laconic` と入力します。'stop laconic' と言うまで、そのセッションの間有効です。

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

`tools/laconic-check` は依存関係のない小さな Rust 製 CLI です。`lint` は Markdown の文章から次の候補を指摘します。エムダッシュ、アメリカ式の綴り、接続詞と前置詞としての 'while' と 'among'、二重引用符、シリアルカンマと思われるもの、単語で書いた数字、'5 %' や '$ 27.99' の空白、'21st of September' や年代の '1980's' のような Style Manual 以外の形式の日付と時刻、日付と合わない曜日、ラテン語の略語、チャットボット風の締めの言葉、'Bottom line:' や 'circle back' のような決まり文句、演出された対比（'it's not X, it's Y'、'not just X but Y'）、動詞のない種明かし型の疑問文（'The result? A 40% cut.'）、'since the dawn of time' のような時代を超えた書き出し、'open-source' や 'e-mail' のような不要なハイフンです。コード、URL、引用文はスキップします。また、辞書なしで校正します。'recieve'、'seperate'、'witholding' のようなよくある綴りの誤り、アポストロフィのない短縮形（'dont'）、代名詞の小文字の 'i'、単語の重複（'the the'。Wagga Wagga や 'had had' は対象外）、句読点の前後の余分な空白や欠けた空白です。リストには単語として成立しない形だけを載せているため、固有名は対象になりません。`--only possible-typo` は辞書を使う任意のチェックを加えます。5 文字以上の小文字の単語が一度だけ使われ、抜けた文字を一つ戻すか、入れ替わった 2 文字を元に戻すとオーストラリア英語の単語にちょうど一つだけなるもの（'ledgrs' など）を指摘します。リンク内を含め、ゼロ幅文字、引用マーカー、ChatGPT のトラッキングタグのようなチャットツールの残りかすや、テキストを隠したり並べ替えたりできる見えない文字も指摘します。Unicode のタグ文字の連続（イングランド、スコットランド、ウェールズの旗を除く）と双方向制御文字です。`lint` を失敗させない助言として、2 文以上に節を区切るダッシュ（エムダッシュ、または前後に空白のあるエンダッシュ、ハイフン、二重ハイフン）がある段落（1 つの挿入句を囲む 1 組は 1 回と数える）、'could potentially' や 'may possibly' のような重ねたぼかし表現、太字のラベル（'**Cause:** ...'）で始まる 3 つ以上連続した箇条書きを指摘します。`preserve` は、編集で落ちた数値、大きさと単位（'$47.3 million' から '$47.3 billion'、'150 km' から '150 miles'）、日付付きの月、'Thursday' のような曜日名（0.6.0 から）、インラインコード、URL、引用、'not'、'must'、'will'、'if'、'before'、'likely' のような語、'up to' や 'about 50%' のような範囲表現を報告し、それらで失敗します。`--loose` を付けると、'often'、'some'、'can'、'will'、'because'、'likely' のような頻度、量、能力、予測、原因、ぼかしを表す語が落ちた場合は、代わりに確認用として一覧に載ります。大胆な言い換えでは事実を変えずにそうした語が落ちることがよくあるためです。落ちたぼかし表現は主張を誇張することもあるため、一覧の語は 1 つずつ読んでください（0.6.0 から）。`--facts` は、言い回しを自由に変えてよい書き換え向けです。失敗になるのは数値、量、日付、引用、インラインコード、URL、入れ替わった支払いだけで、落ちたり加わったりした意味を担う語、名前、数量詞は、落ちた 'not' も含めてすべて確認用として一覧に載ります（次のリリースから）。どのモードも各事実を編集後の全体から探すため、'Rent is $500 and power is $300' は数字が入れ替わっても合格します。識別子はバッククォート内のものだけ、リンクは http か https のアドレスだけが対象です。数値は符号、通貨、そして金額や桁区切りのある数値を囲む会計用の括弧を保持するため、'-3%' から '3%'、'(1,200)' から '1,200'、'$500' から '£500' は変更とみなされます。'(62%)' のようなその他の括弧付きの数値は挿入句です。通貨は数字の前の記号（'$'、'£'、'¥'、または '€'、'₹'、'₩' のような Unicode の Currency Symbols ブロックの記号）か、数字の後の 'dollars'、'euros'、'yen' であるため、'$30 billion' と '30 billion dollars' は一致します。数値の後の 'Pounds' は、どちらかのテキストがその数値と一緒に '£' を書いていれば金額、そうでなければ重さです。通貨の語、Currency Symbols ブロックの残り、'pounds' は 0.6.0 からです。'three' と '3'、'1000' と '1,000'、'5 per cent' と '5%' を同じ値と数え、'45 to 60 minutes' や '45-60 minutes' の両端をどちらも分として読み（0.6.0 から）、'didn't' と 'did not' は同じに、'can't' と 'won't' は別に読みます。'5:00 p.m.' と '5pm' は同じ時刻として読みますが、'5:30' のようなコロン付きの数値は、'at' や 'until' のような語の後、'am' や 'pm' の前、または時刻に続く 'to' や 'and' の後でのみ時刻とみなし、それ以外では比率のような 2 つの数値とみなします（0.6.0 から）。太字のものを含め、2 桁までの番号付きリストの記号は無視します。捏造された数値のように編集で加わったものも助言として一覧にし、何も加えてはならない書き換えには `--strict` がそれらでも失敗させます。編集で失われた、または加わった、大文字で始まる 2〜3 語の名前は確認用として一覧に載ります。次のリリースからは、当事者の差し替えは失敗になります。ある文が明確な名前を失い、編集の対応する文が新しい明確な名前を得た場合や、明確な名前 2 つが入れ替わった場合です。名前が明確なのは、'Ms' のような敬称や 'Pty Ltd'、'Trust' のような事業体の語尾があるとき、または文中にある大文字の語の連なりであるときで、文頭、コロンの後、太字、見出し行にあるものは含みません。同じ文の中で 'each'、'every'、'all' を 'most'、'some'、'many' に狭めた場合も失敗になり、`--loose` では確認用として一覧に載ります。逆転の可能性も確認用として一覧に載り、失敗にはなりません。元の文が否定していた内容を、編集後の文が否定なしで述べている場合で、'is not cast' から 'is cast' がその例です。演出された対比の否定された半分を削ると否定語も一緒に消えるため、一覧には載りません。AI Humanizer Benchmark の 2026-10 と 2026-11 サイクルの商用の書き換え 693 件では 4 件を一覧にし、いずれも誤検知でした。2 件は別の言葉で意味を保っており（'So stop guessing'、'Otherwise ...'）、2 件は別の主張をする文と対応付けられていました（0.6.0 から）。最後の行は、空白で区切った語数で両方の長さと、元に対する編集後の割合を示します。意味は読まないため、問題なしという結果はこれらの欠落がないことを示すだけです。指摘は確認する理由であって、欠陥の証明ではありません。

`laconic-check diff <original> <edited>` は編集箇所を行単位で表示し、`preserve` が報告する項目 (数値、引用、否定、固有名、数量詞、コードなど) を削除、変更または追加した箇所の先頭に '!' を付けるため、レビュアーは該当箇所を見つけられます。箇所または項目に印が付くと終了ステータス 1 で終わるので、`preserve` と違って追加でも失敗します。移動した行は削除と挿入として表示され、`preserve` が項目の欠落を見つけた場合にだけ印が付きます。次の例では、編集で料金が消え、拒否が約束に変わっています。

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

`lint` と `preserve` は WebAssembly にコンパイルされ、ブラウザ上の [yungsnat.github.io/Laconic](https://yungsnat.github.io/Laconic/) でも動きます。`main` からビルドされます。ページは、コンテンツセキュリティポリシーがすべてのネットワークリクエストを遮断する単一の HTML ファイルなので、貼り付けたテキストは手元のマシンから出ません。ソースは `web/index.html`、WebAssembly のクレートは `tools/laconic-web` です。ビルド方法:

```bash
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --manifest-path tools/laconic-web/Cargo.toml
cargo run --manifest-path tools/laconic-tools/Cargo.toml -- web-page tools/laconic-web/target/wasm32-unknown-unknown/release/laconic_web.wasm laconic.html
```

Linux（x86_64、静的リンク）、Windows（x86_64）、macOS（Apple silicon）向けのビルド済みバイナリが、SHA-256 チェックサムとともに各 `laconic-check-v*` リリースに添付されています。バイナリを PATH に置いてください。ソースからのビルドに必要なのは Rust だけです。

すでに [Vale](https://vale.sh) を使っているプロジェクト向けに、`vale/Laconic` は `lint` のルール表から生成した Vale のスタイルで、各リリースに `Laconic.zip` パッケージとして添付されます（0.6.0 から）。正規表現で表せるルールを扱います。表せない 16 個と、残りが `lint` とどう違うかは [vale/README.md](vale/README.md) にあります。

0.4.0 以降のリリースには、各アーカイブのビルド来歴の証明と、Scoop、Homebrew、winget、MCP Registry 用のマニフェストも付いています。MCP バンドル `laconic-check.mcpb` は Claude Desktop に 1 ステップでインストールできます。ダウンロードしたアーカイブは `gh attestation verify <archive> --repo yungSNAT/Laconic` で確認してください。Scoop はリリースから直接インストールします。

```bash
scoop install https://github.com/yungSNAT/Laconic/releases/latest/download/laconic-check.json
```

[Homebrew の tap](https://github.com/yungSNAT/homebrew-tap) からインストールするには、`brew install yungSNAT/tap/laconic-check` を実行します。各リリースには winget 用のマニフェストも含まれています。

[docs/rules.md](docs/rules.md) は各ルールを名前ごとに、例、根拠となる Style Manual のページと節（なければその旨）、人が書いた文章をどのくらいの頻度で指摘するかとともに説明し、チェッカーが扱う Style Manual の節も示します。誤検知は [issue フォーム](https://github.com/yungSNAT/Laconic/issues/new?template=false-positive.yml)で報告してください。[docs/pattern-coverage.md](docs/pattern-coverage.md) は、同種のヒューマナイザースキルが挙げる 26 パターンそれぞれを、それを扱うルールと散文スキルの節に対応付けています。スキルは 26 すべてを扱い、`lint` はそのうち 8 つを何らかの形で指摘します。

2026 年 12 月 6 日、`laconic-evals lint-speed` は、このリポジトリで git が追跡していた 61 個の Markdown ファイル (コミット 0df68c9、2090389 バイト) に対する `lint` の時間を、`laconic-check` 0.6.1 のリリースビルドで計測しました。マシンは Linux を実行する 8 コアの AMD Ryzen 7 4800H ノートパソコンで、ほかのジョブと共有していました。連続した 3 回の実行はそれぞれ全ファイルを 5 回検査し、中央値は 0.813 秒、0.727 秒、0.642 秒でした。最も遅い検査は 1.368 秒でした。計測するのはこのチェッカーだけで、ほかのツールとは比較しません。`laconic-check` のリリースビルドを PATH に置き、リポジトリのルートから再実行するには次のようにします。

```bash
cargo run --quiet --locked --manifest-path tools/laconic-evals/Cargo.toml -- lint-speed
```

2026 年 12 月 12 日、`laconic-check` 0.9.0 を Linux x86-64 上で Laconic 生成の `vale/Laconic` ルールパックを実行する Vale v3.30.0 と全 65 個の追跡対象 Markdown ファイル (2,191,083 バイト) で直接比較しました。`laconic-check` はバイナリが 21.1x 小さく (1,499,960 対 31,711,392 バイト)、コールド `--version` が 13.8x 速く (6.612 対 91.510 ms、ピーク RSS 1,672 対 29,284 KiB)、一致ルールでの 65 ファイル検査が 8.1x 速く (1.196 対 9.717 s)、ピーク RSS は 90.0x 少なくなりました (2,976 対 267,952 KiB)。手順、チェックサム、留意点は [docs/lint-speed-benchmark.md](docs/lint-speed-benchmark.md) を参照してください。

`lint` を CI や pre-commit フックのゲートとして使う場合、次のオプションで何を報告し何で失敗するかを決めます。

| オプション | 効果 |
| --- | --- |
| `--format <format>` | 出力形式を選びます: `text`（既定値）、`json`（`--json` と同じ）、`sarif`（`--sarif` と同じ）。 |
| `--json` | `scope`（'Checks house style, prose patterns and substance heuristics; never infers authorship.'）、`findings`（それぞれ `file`、`line`、`column`、`rule`、`advisory`、`severity`、`confidence`、`message`、`url` を持つ）、`failing`、`suppressed` を含む JSON オブジェクトを 1 つ出力します。 |
| `--sarif` | GitHub の code scanning などの SARIF ビューア向けに [SARIF 2.1.0](https://docs.oasis-open.org/sarif/sarif/v2.1.0/sarif-v2.1.0.html) のログを出力します。すべてのルールを説明とリンク付きで含め、各指摘を `warning` レベル（助言なら `note`）の結果として含めます。各結果には `severity` と `confidence` が付き、実行全体には `scope` が付きます。位置は、code scanning がリポジトリのパスに対応付けるファイルの絶対 `file` URI と、SARIF の数え方どおり UTF-16 コード単位の列で示します。`--json` とは併用できません。0.6.0 から。 |
| `--metrics` | 指摘の後に、各ファイルの文章指標と、ファイルが 2 つ以上ならその合計を出力します。`--json` では `files` と `overall` を持つ `metrics` オブジェクトを加えます。`--sarif` とは併用できません。0.6.0 から。 |
| `--statistics` | ルールごとの指摘数を多い順に標準エラー出力へ出力します。`--json` では代わりに `statistics` 配列（各要素は `rule` と `findings`）を加えます。指摘と終了ステータスは変わりません。 |
| `--sample` | 該当したルールのプロファイルを、指摘の多い順に標準エラー出力へ出力します。ルールごとに指摘数、該当ファイル数、1,000 語あたりの指摘数（語数は `--metrics` と同じ数え方）、最大 2 行の例を示します。`--json` では代わりに `sample` オブジェクト（`schema`（1）、`files`、`words`、`rules`。各要素は `rule`、`hits`、`files`、`per_1000_words`（語のないテキストでは null）、`examples`（各要素は `file`、`line`、`text`））を加えます。指摘と終了ステータスは変わりません。 |
| `--profile <name>` | 文章の用途別プリセットを適用します: `email`、`report`、`docs`、`chat`、`essay`。`laconic.toml` または `.laconic-check` の `profile = <name>` 行も同じ働きをし、`--profile` がそれより優先します。0.6.0 から。 |
| `--disable <rules>` | これらのルールの指摘を捨てます。カンマ区切りで、繰り返し指定できます。 |
| `--only <rules>` | これらのルールの指摘だけを残します。`--disable` が優先します。 |
| `--max-findings <n>` | 失敗となる指摘が n 件を超えた場合だけ失敗します（既定値 0）。 |
| `--warn` | 指摘では失敗しません。 |
| `--commit-msg` | 各ファイルを Git のコミットメッセージとして読み、コメント行とはさみ線より下は除きます。 |
| `--config <file>` | `laconic.toml` または `.laconic-check` の代わりにこのファイルから設定を読みます。 |

プロファイルは、どのルールを実行し、どのルールで失敗するかを変えます。指定しなければ `lint` は変わりません。`email`、`report`、`essay` は [`unglossed-term`](docs/rules.md#unglossed-term) を有効にします。これは 'Full Name (ACR)' や 'ACR stands for' のような説明が前にない、大文字 3〜8 字の略語を指摘する助言ルールで、'BHP' のような広く知られた形や強調のための大文字の語は通します。どのプロファイルも、ほかのオプトインのルールをいくつか有効にします。どれかは [docs/rules.md](docs/rules.md) の各ルールに書かれています。`--only unglossed-term` はプロファイルなしでこれを有効にします。この 3 つのプロファイルでは `stacked-hedge` で失敗し、さらに `email` と `essay` では `bold-label`、`essay` では `clause-dashes`、`report` では `hyphen-consistency` と `acronym-before-definition` でも失敗します。`chat` は `stacked-hedge`、`bold-label`、`clause-dashes` で失敗させ、`acronym-before-definition` と `hyphen-consistency` を外します。`docs` は `bold-label` と `acronym-before-definition` を外し、`number-word` を助言にします。プロファイルは 5 つのオプトインの根拠・チャット定型句ルールも有効にします（0.6.0 から、既定ではすべて助言）。`email` は `ai-placeholder`、`report` と `essay` は `unanchored-magnitude`、`unattributed-superlative`、`unnamed-evidence`、`ai-placeholder`、`docs` は `unattributed-superlative` と `ai-placeholder`、`chat` は `ai-placeholder` を有効にし、`chat-filler` で失敗させます。`docs` は [`broken-anchor`](docs/rules.md#broken-anchor) と [`broken-link`](docs/rules.md#broken-link) も有効にし、リンク先のファイル、見出し、参照定義が存在しないリンクで失敗します。`report`、`essay`、`docs` は [`reference-shape`](docs/rules.md#reference-shape) も有効にします。不正な ISBN や arXiv 識別子を指摘する助言ルールです。プロファイルで失敗するようになった指摘は、メッセージから '(advisory)' が消えます。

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

`--metrics` は文章だけを測り、コード、URL、HTML タグ、フロントマター、`> [!NOTE]` のようなアラート以外の引用は除きます。語数、文数、平均語長、長い語（7 文字以上）の割合、名詞化語（3 文字以上の語幹に '-tion'、'-sion'、'-ment'、'-ness'、'-ity'、'-ance'、'-ence' が続く語）の割合、'logs, metrics and traces' のような 3 項目の列挙、文の長さの平均と中央値を報告します。受動態（'was approved'）、'very' や 'really' のような強調語、30 語以上の文も数えます。指摘や終了ステータスは変えないので、下書きと書き直しの比較に使えます。

```text
$ printf 'We reviewed the logs, metrics and traces. The implementation of the measurement is complete.\n' > notes.md
$ laconic-check lint --metrics notes.md
metrics: notes.md: words=14 sentences=2 mean_word_len=5.43 long_words=35.7% nominalisations=14.3% triads=1 passives=0 intensifiers=0 sentence_len=mean 7.0 / median 7.0 long_sentences=0
```

`lint` を実行するディレクトリにある `laconic.toml` または `.laconic-check` ファイル（`laconic.toml` が優先）には、`disable`、`only`、`profile`、`accept`、`max_findings`（`.laconic-check` では `max-findings`）の `key = value` 行と、`#` のコメント行を書きます。`accept` 行は、`us-spelling` が指摘しない英字のみの語を並べ、それぞれ同じ大文字小文字で単語単位で照合します。そのため `accept = color` でも文頭の 'Color' は指摘されます（0.6.0 から）。`[protect]` セクションには、一致した範囲を指摘対象から外す著者のフレーズ（`phrases = [...]` または 1 行に 1 フレーズ）を書きます（0.6.0 から）。コマンドラインのルールはそのリストに追加され、`--max-findings` はその件数を置き換えます。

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

設定の後の `[rules]` セクションには、プロジェクト独自のルールを 1 行に 1 フレーズずつ書きます。`id: phrase = replacement` は置き換えを提案し、`id: phrase =` はそのフレーズを禁止します（0.6.0 から）。各指摘はルールを `project/<id>` と表示し、`disable`、`only`、`--disable`、`--only`、抑制コメントがこれを受け付けます。複数の行が同じ id を共有できます。フレーズは英字と数字からなる 1 語以上で、語の内部にはハイフンやアポストロフィを使えます。文章中で単語単位に、改行をまたいでも照合し、コード、URL、引用の中では照合しません。小文字で書けば大文字小文字を問わず照合し、大文字を含めば書いたとおりにだけ照合します。置き換え後と完全に同じに書かれたテキストは指摘しないため、`github = GitHub` は 'GitHub' をそのままにします。プロジェクトの指摘も Laconic 自身の指摘と同様に `lint` を失敗させます。ルール参照のリンクはなく、`--json` では `url` が `null` になり、SARIF のログは Laconic のルールの後にリンクなしでそれらのルールを並べます。形式の誤った行や未知のセクションがあると、`lint` はその行番号とともに止まります。

```text
[rules]
plain-words: utilise = use
plain-words: leverage = use
plain-words: in order to = to
plain-words: prior to = before
filler: going forward =
names: Javascript = JavaScript
```

指摘を 1 つ抑制するには、その前の独立した行に、ルール名を書いたコメントを置きます。対象は次の空でない行だけで、何も抑制しなかったルール名は、コメントが別のルールを抑制していても、`lint` がそれぞれ `unused-suppression` として報告します。

```markdown
<!-- laconic-check-disable-next-line us-spelling -->
Set the color property of the heading to red.
```

| 終了ステータス | 意味 |
| --- | --- |
| 0 | `lint` が `--max-findings` で許される数を超える失敗指摘を見つけなかった、または `--warn` で実行された。`preserve` が欠落を見つけず、`--strict` では追加も見つけなかった。`mcp` が入力の終わりに達した。`lsp` が `shutdown` の後に `exit` を受け取った。`hook` がイベントに応答した。`--version` または `--help` がテキストを出力した。 |
| 1 | `lint` が許される数を超える失敗指摘を見つけた。`preserve` が欠落した項目、または `--strict` で追加された項目を見つけた。`lsp` が `shutdown` なしで `exit` を受け取った、または入力が終わった。`hook` がイベント、プロジェクトファイル、未コミットの Markdown ファイルを読めなかった、または Git がリポジトリが見つからないこと以外の理由で失敗した。 |
| 2 | 使い方の誤り。`hook` 以外のコマンドでのプロジェクトファイルのエラーや読み取りエラー。または `mcp` や `lsp` での入出力エラー。読み取りエラーの後も、`lint` は他のファイルのチェックを続けます（0.6.0 から）。 |

[pre-commit](https://pre-commit.com) で実行するには、`laconic-check` を PATH に置き、そのフックを追加します。コミットメッセージのフックには `pre-commit install --hook-type commit-msg` も必要で、0.3.0 には `--commit-msg` がないため laconic-check 0.4.0 以降が必要です。

```yaml
repos:
  - repo: https://github.com/yungSNAT/Laconic
    rev: <commit>
    hooks:
      - id: laconic-check
      - id: laconic-check-commit-msg
```

GitHub Actions では、コンポジット Action がランナー（Linux x86_64、Windows x86_64、Apple silicon 上の macOS）向けの laconic-check リリースをダウンロードし、リリースの SHA-256 ファイルと照合してからチェックし、各指摘に注釈を付けます。チェックサムが捉えるのは壊れたダウンロードやすり替えられたダウンロードで、侵害されたリリースではありません。

```yaml
- uses: actions/checkout@v7
- uses: yungSNAT/Laconic@<commit>
  with:
    version: 0.15.0    # the laconic-check release; 0.15.0 by default
    files: README.md   # one path a line; default: every .md and .markdown file Git tracks
    args: --warn       # further lint options
```

代わりに GitHub の code scanning に指摘を一覧表示するには、`laconic-check` 0.6.0 以降を PATH に置き、ジョブに `security-events: write` を与えてログをアップロードします。`--warn` では指摘でステップが失敗しないため、使い方の誤りや読み取りエラーのときだけ失敗し、そのときは不完全なものはアップロードされません。指摘でもジョブを失敗させるには、上の Action か、`--warn` なしの別の `lint` ステップを追加してください。

```yaml
- run: laconic-check lint --sarif --warn README.md docs/*.md > laconic-check.sarif
- uses: github/codeql-action/upload-sarif@v4
  with:
    sarif_file: laconic-check.sarif
```

`lint -` は標準入力を読むため、エージェントは下書きを保存せずにチェックできます。`laconic-check` が PATH にあれば、どちらのスキルも書いた成果物を送る前にそれを実行します。アメリカ式からオーストラリア式への単語リストは、手書きのリストと、[English Speller Database](https://github.com/en-wl/wordlist) から生成し Style Manual と照合して見直した約 2,400 組を合わせたものです（`laconic-tools gen-au-words`）。シード欠陥テストは、きれいな文章にルールごとに既知の欠陥を 1 つ埋め込み、チェッカーがそれぞれをちょうど 1 回捉え、きれいなテキストでは何も指摘しないことを求めます。較正テストは、2018 年と 2021 年に公表された Productivity Commission の報告書 3 本（人が書いた文章約 198,500 語、CC BY 3.0 AU）に `lint` を実行し、2,246 件の指摘、67 件の助言（節を区切るダッシュの段落 41、重ねたぼかし表現 8、定義前に使われた略語 14、続け書きとハイフン付きの両方で書かれた複合語 4）、またはそのうちの決まり文句、演出された対比、不要なハイフン 7 件が増えると失敗します。これにより、人が書いた文章での指摘の純増を防ぎます。2026 年 11 月 5 日の外部の実行では、[jenna-russell/human_detectors](https://github.com/jenna-russell/human_detectors) のコミット `afcf03d` にある人が書いた記事 150 本（主にアメリカのノンフィクション 110,723 語、ここには保存していない）をチェックしました。1,000 語あたり 25.9 件の指摘で、その 97% がハウススタイルの違い（二重引用符、アメリカ式の綴り、エムダッシュ、単語で書いた数字、語の選択、シリアルカンマ）でした。AI の兆候のルールは 18 回発動し（1,000 語あたり 0.16: 演出された対比 8、決まり文句 7、種明かし型の疑問文 2、チャットボット風の締め 1）、まだ正誤の分類はしていません。記事はプレーンテキストなので、この実行では `bold-label` を試していません。

2026 年 11 月 13 日、[AI Humanizer Benchmark](https://huggingface.co/datasets/ai-humanizer-benchmark/ai-humanizer-benchmark) の 2026-10 サイクルにおける商用ヒューマナイザー 11 個による書き換え 363 件に `preserve` を実行し、その結果を論文 [Humanized but Still True?](https://arxiv.org/abs/2611.00359) とともに公開された文書ごとの事実判定と比べました。固定したリビジョンとコマンドは [evals/README.md](evals/README.md#fact-audit-agreement) にあります。

| 論文による文書の分類 | 文書数 | laconic-check 0.4.0 | laconic-check 0.5.0 | `--loose` 付きの `main` | `--facts` 付きの `main` |
| --- | --- | --- | --- | --- | --- |
| 何らかの単位が変わった | 105 | 105 件失敗 | 105 件失敗 | 105 件失敗 | 96 件失敗 |
| 数値が変わった | 47 | 44 件が欠落した数値や量を報告 | 43 | 43 | 43 |
| 3 語以上の引用が変わった | 58 | 58 件が欠落した引用を報告 | 58 | 58 | 58 |
| 名前が変わった | 28 | 20 件が確認用の名前を一覧化 | 20 | 20 | 20 |
| すべての単位を保持 | 258 | 17 件合格、224 件が意味を担う語だけで失敗、0 件が月・インラインコード・URL で失敗、17 件が数値・量・引用で失敗 | 23 件合格; 222; 0; 13 | 64 件合格; 182; 0; 12 | 246 件合格; 0; 0; 12 |

`--facts` の列は 2026 年 12 月 25 日に測定しました。変更があっても合格した 9 件が失ったのは名前か 'first' という語だけで、このモードはそれらで失敗しません。

`laconic-check instructions` は、コーディングエージェントがリポジトリでチェッカーを使うのに必要なこと、つまり `lint` と `preserve` が何を確認するか、指摘の読み方と対応、CI でのゲートのかけ方、`laconic.toml` の設定方法を表示します。`laconic-check instructions config` はプロジェクトファイルのキーを、`laconic-check instructions rules` は各ルールと、それが `lint` を失敗させるか、オプトインかを一覧にします。`laconic-check mcp` は同じ内容をプロンプト `instructions` として提供します。

`laconic-check mcp` は、`lint` と `preserve` を標準入出力で MCP ツールとして提供し、ほかに何もインストールする必要はありません。`preserve` ツールは `--loose` と同じ動作のために `loose: true` を、`--facts` と同じ動作のために `facts: true` を（次のリリースから）受け付け、`lint` ツールは `lint` と同様にサーバーが動くディレクトリの `laconic.toml` または `.laconic-check` ファイルを呼び出しごとに読み直して適用します。ファイルの形式が誤っていれば、呼び出しはその行を示すエラーになります（どちらも 0.6.0 から）。

```bash
claude mcp add --scope user laconic-check -- laconic-check mcp
```

laconic-check 0.3.0 以降に含まれています。

`laconic-check lsp` は標準入出力で動く言語サーバーで、入力中にエディタが `lint` の指摘を表示します（0.6.0 から）。開いている Markdown 文書が変わるたびにチェックし、各指摘を警告として（助言ならヒントとして）ルールへのリンク付きで示します。文書を含むワークスペースフォルダー（入れ子の場合は最も内側）の `laconic.toml` または `.laconic-check` ファイルを適用し、読めないファイルや解析できないファイルは 1 行目にエラーとして表示します。0.6.0 からは、ルールが唯一の置き換えを知っている箇所にクイックフィックスも提示します。米国式の綴り、言葉で書いた数、ラテン語の略語、時刻や日付の書式、二重引用符、見えない文字などです。修正は指摘されたテキストだけを変え、選んだときにだけ適用されます（Neovim では `gra`、Helix では `space a`）。書き直しが必要なルール、たとえば全角ダッシュ、決まり文句、シリアルコンマの候補には修正がありません。修正は文書のバージョンを示すため、テキストが変わった後に届いた修正はエディタが誤った位置に適用せず拒否します。そうした編集を受け付けると表明しないエディタには修正を提示しません。例外は、表明せずに受け付ける Neovim です。Neovim は文書が初めて変更される前に作られた修正を確かめないため、文書が開かれてから一度変更された後にだけ修正を受け取ります。`laconic.toml`、`.laconic-check` または `.git` を含むフォルダーをワークスペースフォルダーとする Neovim 0.11 以降では:

```lua
vim.lsp.config('laconic_check', {
  cmd = { 'laconic-check', 'lsp' },
  filetypes = { 'markdown' },
  root_markers = { 'laconic.toml', '.laconic-check', '.git' },
})
vim.lsp.enable('laconic_check')
```

Helix の `languages.toml` では、このリストが Helix 既定の Markdown サーバーを置き換えるため、使っている他のサーバーも追加してください。

```toml
[language-server.laconic-check]
command = "laconic-check"
args = ["lsp"]

[[language]]
name = "markdown"
language-servers = ["laconic-check"]
```

`laconic-check hook` は Claude Code と Codex 向けの Stop フックで、追加するまでは無効です（0.6.0 から）。エージェントがターンを終えようとすると、セッションのディレクトリを含むリポジトリの未コミットの Markdown（ステージ済み、未ステージ、未追跡）を、リポジトリ最上位の `laconic.toml` または `.laconic-check` ファイルでチェックします。`lint` が失敗する状態なら、まず失敗となる指摘を見るようエージェントに求め、最大 50 件を一覧にします。求めるのはターンごとに 1 回なので、指摘が誤検知でもエージェントは終えられます。エージェントの編集だけでなく、あなた自身の未コミットの編集もチェックします。Claude Code では `.claude/settings.json` または `~/.claude/settings.json` に次を追加してください。Codex は同じブロックを `~/.codex/hooks.json` から読み、新しいフックは `/hooks` で確認するまで信頼されていないものとして表示します。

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
