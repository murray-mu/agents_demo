#!/usr/bin/env bash
set -euo pipefail

mode="${1:-}"

case "$mode" in
  none)
    rm -f AGENTS.md
    ;;
  latency)
    cp AGENTS.latency.md AGENTS.md
    ;;
  backend)
    cp AGENTS.backend.md AGENTS.md
    ;;
  *)
    echo "usage: ./use_agents.sh [none|latency|backend]" >&2
    exit 1
    ;;
esac

if [[ "$mode" == "none" ]]; then
  echo "removed AGENTS.md"
else
  echo "activated $mode instructions in AGENTS.md"
fi
