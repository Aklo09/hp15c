#!/usr/bin/env bash
# PreToolUse hook for a subagent with persistent memory: lets the Write and
# Edit tools touch only files inside an agent memory directory.
#
# Turning on `memory:` in an agent file gives that agent the Write and Edit
# tools, and they work anywhere. This hook keeps a read-only agent read-only:
# it may maintain its memory and nothing else.
#
# It reads the hook input (JSON) on stdin. Exit 2 blocks the call and shows
# stderr to the agent; exit 0 lets it run. A call whose path cannot be read is
# blocked.

input=$(cat)

# The path arrives as a JSON string, so a Windows backslash is doubled.
path=$(printf '%s' "$input" |
  sed -nE 's/.*"file_path"[[:space:]]*:[[:space:]]*"((\\.|[^"\\])*)".*/\1/p')
# Turn every backslash into a slash, so one pattern fits both path styles.
path=$(printf '%s' "$path" | tr '\\' '/' | tr -s '/')

case "$path" in
  *..*) ;;                                # no climbing out with ".."
  */.claude/agent-memory/?* | */.claude/agent-memory-local/?*) exit 0 ;;
esac

echo "Blocked: this agent may write only inside its memory directory (.claude/agent-memory/). Report anything else to the lead instead." >&2
exit 2
