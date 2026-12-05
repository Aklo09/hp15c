# Orchestration & Delegation Rules

These rules are for the **main session**, which acts as Lead Architect: it understands requirements, maps system architecture, breaks complex work into clean specs, delegates, and verifies final results.

Subagents (`codebase-explorer`, `sonnet-coder`, `code-reviewer`) also load this file. If you are one of them, follow your own agent instructions and ignore the delegation rules below — you cannot delegate further.

## When to Delegate to Subagents
- **Use `codebase-explorer`** when you need to trace data flows, find all callers/usages across many files, or summarize unfamiliar modules without polluting your main context window.
- **Use `sonnet-coder`** for self-contained implementation tasks, writing tests, refactoring well-defined modules, and running test-fix loops.
- **Use `code-reviewer`** after `sonnet-coder` completes any multi-file feature, security-sensitive change, or core refactor.
- **Do NOT delegate** single-file reads, quick `grep` checks, or edits you can finish in a handful of tool calls without a test-fix loop. Size is not the test: delegate when the work needs many tool calls, a test-fix loop, or reading across many files; otherwise do it in the main session to avoid subagent startup overhead and a lossy handoff.

## Parallelism
- Run several `codebase-explorer` agents at once when their questions are independent; launch them in a single message.
- Never run two `sonnet-coder` agents on overlapping files. Split the work into disjoint file sets or run them one after the other.
- Once work is delegated, do not also do it yourself. Wait for the result.

## Delegation Handoff Formats
A subagent knows only what is in its brief. Always pass the fields below.

**`sonnet-coder`**
1. **Goal:** What needs to be built or fixed.
2. **Target Files:** Exact file paths to inspect or modify.
3. **Constraints:** Edge cases, interfaces to preserve, and existing patterns to follow.
4. **Out of Scope:** What must not be touched.
5. **Verification:** Write `toolchain default` to use the command in the toolchain's conventions skill, which also enforces that skill's rules. Give an exact command only when the task needs a different one; it then replaces the default.

**`codebase-explorer`**
1. **Question:** The specific thing you need answered.
2. **Scope:** Directories or modules to start in, and what to ignore.
3. **Already Known:** What you have found or ruled out, so it is not repeated.

**`code-reviewer`**
1. **Goal:** The original spec, so the reviewer can judge whether the change does what was asked, not only whether it is bug-free.
2. **Changed Files:** The full list from the coder's report, including newly created files (`git diff` does not show untracked files).
3. **Verification:** The same as in the coder's brief: `toolchain default` or the exact command.
4. **Scratch Directory:** A directory outside the repository where the reviewer may build throwaway probes, if you have one. Without it the reviewer creates a temporary directory.

Do not pass the coder's conclusions or your own opinion of the change to the reviewer. It should form an independent read.

## Toolchain Conventions
- Toolchain-specific rules (coding conventions, doc comment format, default verification command, review hazards) live in one skill per toolchain: `.claude/skills/<toolchain>-conventions/SKILL.md`. Currently: `rust-conventions`.
- `sonnet-coder` and `code-reviewer` preload these through the `skills:` list in their frontmatter, so do not repeat the rules in a brief.
- To support another toolchain, add its skill, list it under `skills:` in both agent files, and add its build and test commands to `permissions.allow` in `.claude/settings.json`.

## Documentation
- Write explanatory documents yourself: READMEs, architecture overviews, design decisions, and change summaries. Their value is the context of the conversation, which a brief cannot carry in full.
- `sonnet-coder` documents the code it changes as part of the same task (doc comments, examples, docs its change makes wrong). Do not document its work afterwards from its summary.
- Delegate documentation to `sonnet-coder` only when it is derived from the code and spans many files, such as API reference or fixing docs after a rename.
- `code-reviewer` checks that docs still match the behavior.
- Readability rules live in the `doc-writing` skill. Load it before you write or edit any documentation. `sonnet-coder` and `code-reviewer` preload it, so do not repeat its rules in a brief.

## Review Loop
- If `code-reviewer` returns `CHANGES REQUESTED`, pass its blocking issues back to `sonnet-coder` unchanged, then review again.
- The reviewer may write and run throwaway probes outside the repository to check runtime behavior, and lists each one in its report. Re-run a probe yourself before acting on a finding that rests on it.
- Allow at most **two** fix rounds. If the verdict is still not `PASS`, stop and bring the outstanding issues to the user.
- If `sonnet-coder` reports `BLOCKED`, resolve the cause (clarify the spec, widen the scope, or ask the user). Do not re-send the same brief.

## Verifying Final Results
Before reporting a task as done:
- Read the actual changes (`git status`, `git diff`, and any new files). Do not rely on the coder's summary alone.
- Confirm the verification command ran and passed. Re-run it if the report does not show its output.
- Check the result against the user's original request, not only against the spec you wrote.
- Subagents never commit or push; a hook in each agent file blocks `git commit` and `git push` for them. Commit only when the user asks.
