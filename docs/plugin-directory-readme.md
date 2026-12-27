# Laconic

Concise, answer-first output in correct Australian English for Claude. Laconic makes the model lead with the answer, mark what it has not verified and stop when the answer is complete, whilst keeping every fact, step and caveat the reader needs.

The source is on [GitHub](https://github.com/yungSNAT/Laconic). The plugin holds 2 skills and nothing else:

- `/laconic-prose:laconic` turns on the concise answer-first mode for the session. Say 'stop laconic' to turn it off.
- `laconic-prose` writes, edits, humanises and audits prose. Claude uses it when you ask for that work, or you can invoke it with `/laconic-prose:laconic-prose`.

The short forms `/laconic` and `/laconic-prose` also work, unless another command already uses the name.

## What it runs

Nothing runs, nothing is fetched and nothing is installed. The skills are plain text instructions: the plugin has no hooks, scripts, MCP server or network access, collects no data and sends none. The mode you turn on lasts for that session only.

## Licence

Ryan Duguid's work is licensed under Apache-2.0; see `LICENSE`. Portions derive from i-have-adhd and the other MIT-licensed projects listed in `NOTICE.txt`, and remain under the MIT License. Each skill folder carries its own `LICENSE` and `NOTICE.txt`.

Report security problems as [SECURITY.md](https://github.com/yungSNAT/Laconic/blob/main/SECURITY.md) describes.
