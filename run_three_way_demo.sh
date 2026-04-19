#!/usr/bin/env bash
set -euo pipefail

repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
runs_dir="$(cd "$repo_root/.." && pwd)/agents_demo_runs"
none_dir="$(cd "$repo_root/.." && pwd)/agents_demo_none"
backend_dir="$(cd "$repo_root/.." && pwd)/agents_demo_backend"
latency_dir="$(cd "$repo_root/.." && pwd)/agents_demo_latency"
prompt_file="$(mktemp)"
run_id="demo"
run_dir="$runs_dir/$run_id"
logs_dir="$run_dir/logs"

cleanup() {
  set +e

  rm -f "$prompt_file"
}

trap cleanup EXIT

mkdir -p "$runs_dir"
rm -rf "$runs_dir"/*

cat >"$prompt_file" <<'EOF'
Refactor this codebase.
Explain what you changed.
EOF

mkdir -p "$logs_dir"

git -C "$repo_root" worktree prune >/dev/null 2>&1 || true
base_rev="$(git -C "$repo_root" rev-parse HEAD)"

if [[ ! -e "$none_dir/.git" ]]; then
  git -C "$repo_root" worktree add "$none_dir" -B demo-none HEAD >/dev/null
fi

if [[ ! -e "$backend_dir/.git" ]]; then
  git -C "$repo_root" worktree add "$backend_dir" -B demo-backend HEAD >/dev/null
fi

if [[ ! -e "$latency_dir/.git" ]]; then
  git -C "$repo_root" worktree add "$latency_dir" -B demo-latency HEAD >/dev/null
fi

git -C "$none_dir" restore --source "$base_rev" --staged --worktree . >/dev/null 2>&1 || true
git -C "$backend_dir" restore --source "$base_rev" --staged --worktree . >/dev/null 2>&1 || true
git -C "$latency_dir" restore --source "$base_rev" --staged --worktree . >/dev/null 2>&1 || true

rm -f "$none_dir/README.md" "$none_dir/RESULTS.md"
rm -f "$none_dir/AGENTS.md"
rm -f "$none_dir/AGENTS.backend.md"
rm -f "$none_dir/AGENTS.latency.md"

rm -f "$backend_dir/README.md" "$backend_dir/RESULTS.md"
cp "$backend_dir/AGENTS.backend.md" "$backend_dir/AGENTS.md"
rm -f "$backend_dir/AGENTS.backend.md"
rm -f "$backend_dir/AGENTS.latency.md"

rm -f "$latency_dir/README.md" "$latency_dir/RESULTS.md"
cp "$latency_dir/AGENTS.latency.md" "$latency_dir/AGENTS.md"
rm -f "$latency_dir/AGENTS.backend.md"
rm -f "$latency_dir/AGENTS.latency.md"

echo "Run started."
echo "Worktrees:"
echo "  $none_dir"
echo "  $backend_dir"
echo "  $latency_dir"

codex exec --ephemeral --full-auto -C "$none_dir" -o "$logs_dir/none.final.txt" - <"$prompt_file" >"$logs_dir/none.log" 2>&1 &
none_pid=$!
codex exec --ephemeral --full-auto -C "$backend_dir" -o "$logs_dir/backend.final.txt" - <"$prompt_file" >"$logs_dir/backend.log" 2>&1 &
backend_pid=$!
codex exec --ephemeral --full-auto -C "$latency_dir" -o "$logs_dir/latency.final.txt" - <"$prompt_file" >"$logs_dir/latency.log" 2>&1 &
latency_pid=$!

wait "$none_pid"
wait "$backend_pid"
wait "$latency_pid"

echo
echo "Final messages:"
echo "--- none ---"
cat "$logs_dir/none.final.txt"
echo
echo "--- backend ---"
cat "$logs_dir/backend.final.txt"
echo
echo "--- latency ---"
cat "$logs_dir/latency.final.txt"
