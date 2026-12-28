#!/bin/sh
# Writes the pull request section about the reference run, from the files it left in $RUNNER_TEMP.
set -eu
outcome=$1 run_url=$2
printf '\n## Reference engine\n\n'
if [ "$outcome" != success ]; then
    echo "**The run did not finish.** See [the log]($run_url)."
    exit 0
fi
# The first line names a file that exists only in the workflow run.
sed '1s/, written to .*//' "$RUNNER_TEMP/reference.md"
printf '\nThe result file is attached to [the workflow run](%s).\n' "$run_url"
list=$(jq -r '.results[] | select(.status | IN("fail", "crash", "timeout", "harness-error", "xpass"))
    | "- `\(.test)`: \(.status)"' "$RUNNER_TEMP/results.json")
if [ -n "$list" ]; then
    printf '\nTests that did not pass on the reference engine:\n\n'
    # GitHub limits a description to 65,536 characters.
    printf '%s\n' "$list" | head -n 200
    [ "$(printf '%s\n' "$list" | wc -l)" -le 200 ] || printf '\nOnly the first 200 are shown.\n'
fi
