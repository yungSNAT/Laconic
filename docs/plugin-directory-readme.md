# Laconic

Concise, answer-first output in correct Australian English for Claude. Laconic makes the model lead with the answer, mark what it has not verified and stop when the answer is complete, whilst keeping every fact, step and caveat the reader needs.

The source is on [GitHub](https://github.com/yungSNAT/Laconic). The plugin holds 2 skills and nothing else:

- `/laconic-prose:laconic` turns on the concise answer-first mode for the session. Say 'stop laconic' to turn it off.
- `laconic-prose` writes, edits, humanises and audits prose. Claude uses it when you ask for that work, or you can invoke it with `/laconic-prose:laconic-prose`.

The short forms `/laconic` and `/laconic-prose` also work, unless another command already uses the name.

## Examples

Turn on the mode and ask a question. The answer opens with a recommendation and then gives the reason:

```text
/laconic-prose:laconic Should I compare 3 phone plans in a list or a table?
```

Edit a draft. You get the edited text, with its day and time kept, and a short note of what changed:

```text
/laconic-prose:laconic-prose Edit this: 'We are thrilled to announce that the library will stay open until 8 pm on Thursdays, marking a pivotal moment for our community.'
```

Audit a draft. You get each weak phrase quoted, with the reason and a suggested fix, and the draft stays as it is:

```text
/laconic-prose:laconic-prose Audit this and do not change it: 'Experts agree that our new booking form is a game changer.'
```

## What it runs

Nothing runs, nothing is fetched and nothing is installed. The skills are plain text instructions: the plugin has no hooks, scripts, MCP server or network access, collects no data and sends none. The mode you turn on lasts for that session only.

## Help

- **A command is not found:** type its full form, `/laconic-prose:laconic` or `/laconic-prose:laconic-prose`. If that fails, run `/reload-plugins` or restart Claude Code.
- **You want the mode off:** say 'stop laconic' or 'normal mode', or start a new session.
- **An edit or audit has nothing to work on:** paste the draft into your message or attach it.
- **Something else is wrong:** open an issue on the [issues page](https://github.com/yungSNAT/Laconic/issues). Report security problems as [SECURITY.md](https://github.com/yungSNAT/Laconic/blob/main/SECURITY.md) describes, not in an issue.

## Licence

Ryan Duguid's work is licensed under Apache-2.0; see `LICENSE`. Portions derive from i-have-adhd and the other MIT-licensed projects listed in `NOTICE.txt`, and remain under the MIT License. Each skill folder carries its own `LICENSE` and `NOTICE.txt`.
