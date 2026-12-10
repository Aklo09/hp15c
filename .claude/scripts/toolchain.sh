#!/usr/bin/env bash
# Add or remove a toolchain conventions skill, and keep every file that names
# it in step.
#
#   toolchain.sh list
#   toolchain.sh add <toolchain> [command ...]
#   toolchain.sh remove <toolchain> [command ...]
#
# <toolchain> is a short lowercase name such as `python`; the skill is then
# `python-conventions`. Each [command] is the start of a shell command that the
# crew may run without a permission prompt, such as `pytest` or "python -m".
#
# add     creates .claude/skills/<toolchain>-conventions/SKILL.md from a
#         template, lists the skill in the coder's and the reviewer's agent
#         files, updates the list in CLAUDE.md, and pre-approves the commands
#         in .claude/settings.json.
# remove  undoes all of that and deletes the skill's directory. Give the same
#         commands to withdraw their pre-approval, for example
#         `toolchain.sh remove swift swift`.
#
# Needs bash, awk and the usual file tools. It edits files in place and keeps
# their line endings. Commit your work first, so that `git diff` shows exactly
# what it changed.

set -eu

usage() {
  sed -n '2,23p' "$0" | sed 's/^# \{0,1\}//'
  exit "${1:-0}"
}

die() {
  echo "error: $*" >&2
  exit 1
}

say() { echo "  $*"; }
warn() { echo "  warning: $*" >&2; }

# The script lives in .claude/scripts/, so the project root is two levels up.
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"

SKILLS_DIR=.claude/skills
AGENT_FILES=".claude/agents/sonnet-coder.md .claude/agents/code-reviewer.md"
SETTINGS=.claude/settings.json
LEAD_RULES=CLAUDE.md

# Replace a file with the text on stdin, and say whether it changed.
replace_file() {
  target=$1
  tmp="$target.tmp.$$"
  cat >"$tmp"
  if cmp -s "$tmp" "$target"; then
    rm -f "$tmp"
    say "unchanged  $target"
  else
    mv "$tmp" "$target"
    say "updated    $target"
  fi
}

# List a skill in, or drop it from, the `skills:` list in an agent file's
# frontmatter. A new skill goes before `doc-writing`, which stays last.
wire_agent() {
  file=$1 skill=$2 mode=$3
  if [ ! -f "$file" ]; then
    warn "$file not found; skipped"
    return 0
  fi
  if grep -Eq '^skills:[[:space:]]*[^[:space:]]' "$file"; then
    warn "$file writes its skills on one line; edit its skills: list by hand"
    return 0
  fi
  awk -v BINMODE=3 -v skill="$skill" -v mode="$mode" '
    function out(s) { printf "%s%s\n", s, eol }
    function emit_skills(   i, kept, has, at) {
      if (mode == "add") {
        has = 0
        for (i = 1; i <= n; i++) if (name[i] == skill) has = 1
        if (!has) {
          at = n + 1
          for (i = 1; i <= n; i++) if (name[i] == "doc-writing") { at = i; break }
          for (i = n; i >= at; i--) { item[i + 1] = item[i]; name[i + 1] = name[i] }
          item[at] = indent "- " skill; name[at] = skill; n++
        }
      } else {
        kept = 0
        for (i = 1; i <= n; i++) if (name[i] != skill) { kept++; item[kept] = item[i]; name[kept] = name[i] }
        n = kept
      }
      if (n > 0) { out("skills:"); for (i = 1; i <= n; i++) out(item[i]) }
      in_skills = 0
    }
    NR == 1 { eol = ($0 ~ /\r$/) ? "\r" : "" }
    { sub(/\r$/, "") }
    NR == 1 && $0 == "---" { in_front = 1; out($0); next }
    in_front && in_skills {
      if ($0 ~ /^[[:space:]]+-[[:space:]]+/) {
        n++; item[n] = $0
        t = $0; sub(/^[[:space:]]+-[[:space:]]+/, "", t); sub(/[[:space:]]+$/, "", t); name[n] = t
        if (n == 1) { indent = $0; sub(/-.*$/, "", indent) }
        next
      }
      emit_skills()
    }
    in_front && /^skills:[[:space:]]*$/ { in_skills = 1; found = 1; n = 0; indent = "  "; next }
    in_front && $0 == "---" {
      if (!found && mode == "add") { out("skills:"); out("  - " skill) }
      in_front = 0; out($0); next
    }
    { out($0) }
  ' "$file" | replace_file "$file"
}

# The conventions skills that exist on disk, one name per line.
skills_on_disk() {
  for d in "$SKILLS_DIR"/*-conventions; do
    [ -f "$d/SKILL.md" ] && basename "$d"
  done
  return 0
}

# Rewrite the "Currently: ..." list in CLAUDE.md from what is on disk.
update_lead_rules() {
  if [ ! -f "$LEAD_RULES" ]; then
    warn "$LEAD_RULES not found; skipped"
    return 0
  fi
  if ! grep -q 'Currently: ' "$LEAD_RULES"; then
    warn "$LEAD_RULES has no \"Currently: ...\" list of conventions skills; update it by hand"
    return 0
  fi
  phrase=$(skills_on_disk | awk '
    { name[NR] = "`" $0 "`" }
    END {
      if (NR == 0) { print "none."; exit }
      s = name[1]
      for (i = 2; i < NR; i++) s = s ", " name[i]
      if (NR > 1) s = s " and " name[NR]
      print s "."
    }')
  PHRASE=$phrase awk -v BINMODE=3 '
    NR == 1 { eol = ($0 ~ /\r$/) ? "\r" : "" }
    { sub(/\r$/, "") }
    !done && /Currently: / { sub(/Currently: .*$/, ""); $0 = $0 "Currently: " ENVIRON["PHRASE"]; done = 1 }
    { printf "%s%s\n", $0, eol }
  ' "$LEAD_RULES" | replace_file "$LEAD_RULES"
}

# Add or remove `Bash(<command> *)` rules in permissions.allow. The commands
# are passed one per line in $2.
update_settings() {
  mode=$1 commands=$2
  [ -n "$commands" ] || return 0
  if [ ! -f "$SETTINGS" ]; then
    warn "$SETTINGS not found; add or remove the Bash(...) rules by hand"
    return 0
  fi
  if ! grep -Eq '"allow"[[:space:]]*:[[:space:]]*\[[[:space:]]*$' "$SETTINGS"; then
    warn "$SETTINGS does not list permissions.allow one rule per line; edit it by hand"
    return 0
  fi
  MODE=$mode COMMANDS=$commands awk -v BINMODE=3 '
    function out(s) { printf "%s%s\n", s, eol }
    function flush(   i, j, keep, c, kept, seen) {
      nc = split(ENVIRON["COMMANDS"], cmd, "\n")
      kept = 0
      for (i = 1; i <= n; i++) {
        keep = 1
        if (ENVIRON["MODE"] == "remove")
          for (j = 1; j <= nc; j++)
            if (cmd[j] != "" && (index(rule[i], "\"Bash(" cmd[j] " ") == 1 || rule[i] == "\"Bash(" cmd[j] ")\"")) keep = 0
        if (keep) { kept++; rule[kept] = rule[i] }
      }
      n = kept
      if (ENVIRON["MODE"] == "add")
        for (j = 1; j <= nc; j++) {
          if (cmd[j] == "") continue
          c = "\"Bash(" cmd[j] " *)\""
          seen = 0
          for (i = 1; i <= n; i++) if (rule[i] == c) seen = 1
          if (!seen) { n++; rule[n] = c }
        }
      for (i = 1; i <= n; i++) out(indent rule[i] (i < n ? "," : ""))
    }
    NR == 1 { eol = ($0 ~ /\r$/) ? "\r" : "" }
    { sub(/\r$/, "") }
    !in_allow && /"allow"[[:space:]]*:[[:space:]]*\[[[:space:]]*$/ { in_allow = 1; n = 0; indent = "      "; out($0); next }
    in_allow && /^[[:space:]]*\]/ { flush(); in_allow = 0; out($0); next }
    in_allow {
      if ($0 ~ /^[[:space:]]*$/) next
      if (n == 0) { indent = $0; sub(/[^[:space:]].*$/, "", indent) }
      r = $0; sub(/^[[:space:]]+/, "", r); sub(/[[:space:]]*,?[[:space:]]*$/, "", r)
      n++; rule[n] = r
      next
    }
    { out($0) }
  ' "$SETTINGS" | replace_file "$SETTINGS"
  settings_edited=1
}

# Write the template for a new conventions skill.
write_template() {
  toolchain=$1 skill=$2
  title=$(printf '%s' "$toolchain" | awk '{ print toupper(substr($0, 1, 1)) substr($0, 2) }')
  mkdir -p "$SKILLS_DIR/$skill"
  cat >"$SKILLS_DIR/$skill/SKILL.md" <<EOF
---
name: $skill
description: $title conventions, default verification command and review hazards for this workflow. Use when writing, changing or reviewing $title code.
---

# $title Conventions

This skill is a template that has not been filled in yet. Until it is, follow the patterns already in the code and say in your report that the $title conventions are not written.

These rules apply to any $title work in this workflow. The coder follows "Writing Code", "Documentation" and "Verification"; the reviewer checks changes against "Writing Code" and "Review Hazards", reports departures from "Documentation" as minor suggestions, and sets up probes as "Probes" describes.

## Writing Code
TODO: the rules the coder must follow, one per line. The reviewer treats a violation as blocking, so list only rules you mean to enforce. For example: how errors are reported, which constructs are forbidden outside tests, and the formatter to run before verification.

## Documentation
The \`doc-writing\` skill covers readability. This is the $title format:

TODO: the doc comment syntax, and which parts are required (parameters, errors, examples).

## Verification
Use the verification command from the brief when it gives one. If the brief gives none, or says to use the toolchain default, run this from the project root and fix any failures before reporting completion:

\`\`\`
TODO: one command line that checks formatting, lints and runs the tests
\`\`\`

## Review Hazards
When reviewing $title changes, check for:

TODO: a numbered list of mistakes that are specific to $title and that the general review checklist would miss.

## Probes
A probe is a throwaway program the reviewer writes to see what the code does at runtime. For $title:

TODO: how to create a small program outside the repository that imports the code under review by absolute path, and the command that runs it.
EOF
  say "created    $SKILLS_DIR/$skill/SKILL.md"
}

# ---------------------------------------------------------------- main

[ $# -ge 1 ] || usage 1
action=$1
shift

case "$action" in
  -h | --help | help) usage 0 ;;
  list)
    echo "Conventions skills in $SKILLS_DIR:"
    found=0
    for skill in $(skills_on_disk); do
      found=1
      where=""
      for f in $AGENT_FILES; do
        if grep -Eq "^[[:space:]]+-[[:space:]]+$skill[[:space:]]*\$" "$f" 2>/dev/null; then
          where="$where $(basename "$f" .md)"
        fi
      done
      say "$skill  (loaded by:${where:- nobody})"
    done
    [ "$found" = 1 ] || say "none"
    exit 0
    ;;
  add | remove) ;;
  *) echo "error: unknown action '$action'" >&2; usage 1 ;;
esac

[ $# -ge 1 ] || die "$action needs a toolchain name, for example: $(basename "$0") $action python"
toolchain=${1%-conventions}
shift
printf '%s' "$toolchain" | grep -Eq '^[a-z][a-z0-9-]*$' ||
  die "toolchain name '$toolchain' must be lowercase letters, digits and hyphens, starting with a letter"
skill="$toolchain-conventions"

# The remaining arguments are command prefixes, one per line from here on.
settings_edited=0
commands=""
for c in "$@"; do
  case "$c" in
    *\"* | *\\* | "") die "command '$c' must not be empty or contain quotes or backslashes" ;;
  esac
  commands="$commands$c
"
done

if [ "$action" = add ]; then
  [ ! -e "$SKILLS_DIR/$skill" ] || die "$SKILLS_DIR/$skill already exists; remove it first or edit it directly"
  echo "Adding $skill:"
  write_template "$toolchain" "$skill"
  for f in $AGENT_FILES; do wire_agent "$f" "$skill" add; done
  update_lead_rules
  update_settings add "$commands"
  echo
  echo "Next:"
  echo "  1. Replace every TODO in $SKILLS_DIR/$skill/SKILL.md and delete its 'template' paragraph."
  if [ "$settings_edited" = 1 ]; then
    echo "  2. Check the new Bash(...) rules in $SETTINGS."
  else
    echo "  2. Pre-approve the toolchain's commands: add rules such as \"Bash(<command> *)\" to permissions.allow in $SETTINGS."
  fi
  echo "  3. Start a new Claude Code session, then ask an agent which conventions skills it has loaded."
else
  wired=0
  for f in $AGENT_FILES; do
    if grep -Eq "^[[:space:]]+-[[:space:]]+$skill[[:space:]]*\$" "$f" 2>/dev/null; then wired=1; fi
  done
  [ -e "$SKILLS_DIR/$skill" ] || [ "$wired" = 1 ] ||
    die "no skill named $skill: it is not in $SKILLS_DIR and no agent file lists it"
  echo "Removing $skill:"
  if [ -d "$SKILLS_DIR/$skill" ]; then
    rm -r -- "$SKILLS_DIR/$skill"
    say "deleted    $SKILLS_DIR/$skill/"
  fi
  for f in $AGENT_FILES; do wire_agent "$f" "$skill" remove; done
  update_lead_rules
  update_settings remove "$commands"
  if [ -z "$commands" ]; then
    echo
    echo "The Bash(...) rules for this toolchain in $SETTINGS were left alone. To withdraw them,"
    echo "name the commands, for example: $(basename "$0") remove $toolchain <command> ..."
  fi
  echo
  echo "Start a new Claude Code session for the change to take effect."
fi
