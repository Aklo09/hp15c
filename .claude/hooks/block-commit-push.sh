#!/usr/bin/env bash
# PreToolUse hook for the subagents: blocks a Bash command that calls
# `git commit` or `git push`.
#
# The agent files run this on every Bash command, with no `if:` rule. An
# `if: "Bash(git commit *)"` rule fires for any command it cannot analyse,
# such as one with a `for` loop, brace expansion or `$(...)`, whether or not
# git is involved, and it may not fire for `git -C <dir> commit`. So this
# script alone decides, from the command text.
#
# It reads the hook input (JSON) on stdin. Exit 2 blocks the command and shows
# stderr to the agent; exit 0 lets it run.
#
# Limit: it looks for the literal call. A command that hides it, such as
# `g=git; $g push`, is not caught. The hook guards against a lapse, not
# against a deliberate workaround.

input=$(cat)

# The command arrives as a JSON string, so a newline inside it is the two
# characters `\n`. Take the value of the "command" field; if that fails, fall
# back to checking the whole input.
cmd=$(printf '%s' "$input" |
  sed -nE 's/.*"command"[[:space:]]*:[[:space:]]*"((\\.|[^"\\])*)".*/\1/p')
[ -n "$cmd" ] || cmd=$input

# A separator is whitespace or an escaped newline, return or tab.
sep='([[:space:]]|\\[nrt])+'
# `git` must start a word: not part of `legit`, `.git` or `my-git`.
start='(^|[^[:alnum:]_.-]|\\[nrt])'
# The value of an option: a double-quoted string (its quotes arrive escaped
# as `\"`), a single-quoted string, or a bare word.
arg='(\\"[^"\\]*\\"|'"'"'[^'"'"']*'"'"'|[^[:space:]\\]+)'
# Global options between `git` and the subcommand: one that takes its value as
# the next word, such as `-C <dir>` or `--git-dir <path>`, or any other one.
opts='('"$sep"'((-[Cc]|--(git-dir|work-tree|namespace|config-env))'"$sep"''"$arg"'|-[^[:space:]\\]+))*'
# The subcommand must be the whole word: not `commit-tree` or `pushed`.
end='([^[:alnum:]_-]|$)'

if printf '%s' "$cmd" | grep -Eq "${start}git${opts}${sep}(commit|push)${end}"; then
  echo "Blocked: subagents must not run git commit or git push. Report back to the lead instead." >&2
  exit 2
fi
exit 0
