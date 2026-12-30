# Venues

Read this when drafting. Each venue has a reader with a different next step. For PR and issue replies, review comments, release notes and changelogs, read [github-prose.md](github-prose.md) instead.

Before drafting for a repository or a recurring venue, read 2 or 3 recent examples (merged PR bodies, earlier release notes, the writer's last email to that recipient, when supplied) and match their length, format and register. Repository templates and the user's required sections win over this guide.

## Client email

- First sentence: what happened or what the client must do, with the date and amount.
- One topic per paragraph, in the order the client acts on them. An action with a deadline goes in its own short paragraph.
- Courtesy in one line at most. No empathy boilerplate, no 'Rest assured', no offer of more help.
- Name the document or item the client must supply, and what happens if they do or do not.
- End on the action and deadline, then the sign-off. No headings, bold or bullets unless the client must tick off 3 or more items.
- Explain a cause in the client's terms: what their report counts and what the ledger counts, then the timing or rule that separates them. No jargon the client did not use.

## Report or file note

- Finding first, then the evidence, then what remains open.
- Each finding names its source document, period and amount.
- State a limit once, where it applies, in plain words ('The July pays are not checked yet').
- Use headings only when the note runs past a screen. No closing summary that repeats the findings.

## Structured documents (README, brief, guide, repository docs)

For briefs, setup or contributor guides, READMEs, `CONTRIBUTING.md`, `SECURITY.md` and status documents, read [structured-documents.md](structured-documents.md). It owns source authority, evidence-over-convention checks, prerequisites versus compatibility, length-range gates and per-document patterns.

## Chat answer

- The answer is the first sentence. Length follows the question.
- Prose unless the content is steps or parallel items. No headings or bold labels on a short answer.
- Give the cause the facts support and the fix, in the order the user acts.
- No restated question, no closing summary, no offer of more help.

## Product copy

- Say who can do what and under which conditions. Check each promise against the evidence for that particular action. A preview does not establish that a report can be sent.
- Distinguish a customer's words from an endorsement and a trial result from a typical outcome. Keep the speaker, scope and date attached. Never turn a paraphrase into a quotation or sample figures into results. Flag missing support in an edit or audit. Use labelled examples when the brief calls for them.

## Code comments

- Read the surrounding code. Explain a constraint, a surprising choice or what would break if it changed. Drop narration, repeated signatures and change history that explains no current behaviour. Keep enough detail to make a workaround safe to maintain.
- A vague TODO needs a known task or an open question. Flag a missing detail instead of inventing a reason, issue number or deadline.
- Preserve directives, licences, public documentation, doctests and warnings. A comment edit leaves executable code and unrelated comments alone. Report a mismatch between the code and the comment if the intended behaviour is unclear.

## Social post

- First line: the news, result or point itself, with its figure or date. No one-line hook that withholds it ('I almost quit.').
- State credentials once, and only when the claim depends on them.
- Sentences, or a list of real items when there are 3 or more. No emoji-led bullets and no bullet per sentence.
- End on the point or the requested call to action. No moral, lesson or aphorism ('Consistency beats talent.').
- Keep the writer's voice and any hashtags or links they supplied. Invent no anecdote to open the post.

## End-of-task report to the user

- First sentence: what is done, in their terms.
- Then the evidence (command and result), checks not run, and anything needing their decision.
- Mention other files or behaviour only when they changed, or when they asked.
- Full sentences. No arrow chains, invented labels or names from your own reasoning.

## Handoff note

- Full sentences, no arrows, private labels or shorthand from the session.
- Done, not done, evidence, blockers and the next step, in that order.
- Name every check not run. A handoff is read cold, so define anything a new agent would not know.
- Record each scope decision the next agent might otherwise reopen, in one line with its reason.
- Vary sentence length. A run of 6-word sentences reads as a log; join facts that belong together.
