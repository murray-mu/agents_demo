#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "usage: ./watch_demo.sh WORKTREE [status|diff|parser|files]" >&2
  exit 1
fi

worktree="$1"
mode="${2:-status}"

if [[ ! -d "$worktree" ]]; then
  echo "worktree does not exist: $worktree" >&2
  exit 1
fi

case "$mode" in
  status)
    exec watch -n 1 "git -C '$worktree' status --short"
    ;;
  diff)
    exec watch -n 1 "git -C '$worktree' diff --stat"
    ;;
  parser)
    exec watch -n 1 "sed -n '1,240p' '$worktree/src/parser.rs'"
    ;;
  files)
    exec watch -n 1 "find '$worktree' -type f -not -path '*/.git/*' -printf '%TY-%Tm-%Td %TT %p\n' | sort | tail -20"
    ;;
  *)
    echo "invalid mode: $mode" >&2
    echo "usage: ./watch_demo.sh WORKTREE [status|diff|parser|files]" >&2
    exit 1
    ;;
esac
