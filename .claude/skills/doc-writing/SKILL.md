---
name: doc-writing
description: How to write documentation a human can read easily - doc comments, READMEs, guides, design notes and change summaries. Use before writing, editing or reviewing any documentation.
---

# Writing Documentation

Documentation is read by someone who was not there when the code was written and cannot ask you what you meant. These rules cover readability. The comment format for each language is in the "Documentation" section of its `*-conventions` skill.

## Before Writing
1. **Name the reader** and what they need to do after reading: call this function, set up the project, decide whether to approve a change. If you cannot name one, write for a competent developer who is new to this codebase.
2. **Find the one thing they need most** and put it first. Background comes after it or not at all.

## Rules
- **Say what the code cannot say.** The signature already gives names and types. Add what it does not: why it exists, when to use it, when it fails, units, limits, side effects.
  - Weak: `/// Returns the user.`
  - Better: `/// Returns the cached user, refetching if the entry is older than 5 minutes. Fails with NotFound if the account was deleted.`
- **Be specific.** Give the exact command, value, unit or error name.
  - Weak: "Configure the port appropriately before starting the server."
  - Better: "Set `PORT` to change the port (default 8080)."
- **Cut padding.** No opening line that restates the heading, no closing summary, no hedging, and no praise words such as "powerful", "seamless", "robust", "simply" or "easily".
  - Weak: "This section provides a comprehensive overview of how installation works."
  - Better: start with the first installation step.
- **Write for a reader arriving cold.** Do not use names you coined while working, and do not refer to the conversation or to how the code used to be ("the new approach", "as discussed", "no longer uses"). Describe what the code does now. History belongs in the commit message.
- **Use formatting only where the content has that shape.** Numbered lists for steps, bullets for parallel items, tables for comparisons, prose for explanation and reasoning. Do not bold whole sentences or put a heading on every paragraph.
- **Show an example when usage is not obvious,** and make sure it runs. An example that does not compile is worse than none.
- **Match the length to the need.** One accurate line is a complete doc comment for a simple function. Do not document what a reader would never wonder about.

## Before Finishing
Reread the text as the reader you named:
- Could they act on it without asking a question?
- Is any term used before it is explained?
- Which sentences would they skip? Delete those.

## When Reviewing
Report readability problems as minor suggestions. Quote the passage and name the rule it breaks.
