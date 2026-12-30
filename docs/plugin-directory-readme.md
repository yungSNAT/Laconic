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

Nothing. The plugin is plain text: 2 sets of writing instructions and their reference pages. It has no program to run, does not use the network, collects no data and sends none. The mode you turn on lasts for that session only.

## Help

- **A command is not found:** type its full form, `/laconic-prose:laconic` or `/laconic-prose:laconic-prose`. If that fails, close Claude Code and open it again.
- **You want the mode off:** say 'stop laconic' or 'normal mode', or start a new session.
- **An edit or audit has nothing to work on:** paste the draft into your message or attach it.
- **Something else is wrong:** open an issue on the [issues page](https://github.com/yungSNAT/Laconic/issues). Report security problems as [SECURITY.md](https://github.com/yungSNAT/Laconic/blob/main/SECURITY.md) describes, not in an issue.

## Sources

[Ryan Duguid](https://github.com/ryanduguid) maintains [Laconic](https://github.com/yungSNAT/laconic). The writing guidance draws on [i-have-adhd](https://github.com/ayghri/i-have-adhd), [humanizer](https://github.com/blader/humanizer) and its forks, [avoid-ai-writing](https://github.com/conorbronsdon/avoid-ai-writing), [Sepia](https://github.com/Nanako0129/sepia) and [antislop](https://github.com/miqdadbadjuber/anti-slop). The notices credit each contributor.

The Australian English rules restate the [Australian Government Style Manual](https://www.stylemanual.gov.au/) in Laconic's own words. [Melbourne Law School](https://law.unimelb.edu.au/) provides the Australian Guide to Legal Citation. The release notes guide uses [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) as an example of a conventional structure.

## Licence

The [Apache licence](LICENSE) covers Ryan Duguid's work in both skills. The third-party portions listed in [the notices](NOTICE.txt) remain under the MIT License. Each skill retains its own `NOTICE.txt`.
