#!/usr/bin/env bash
# Every check CI runs, in parallel. Usage: scripts/check.sh [core|react|qml|rune]...
set -uo pipefail
cd "$(dirname "$0")/.."
logs=$(mktemp -d)
trap 'rm -rf "$logs"' EXIT

core() {
  cargo fmt --all --check && cargo clippy --workspace --all-targets --locked -- -D warnings &&
    cargo test --workspace --locked && cargo run -q --locked -- schema --check && cargo deny check
}
react() {
  (cd adapters/react && bun audit && bun run typecheck) && (cd examples/react && bun audit && bun run typecheck) &&
    bun check --skipLibCheck false schemas/anui-sdk.d.ts && bun lint adapters examples/react &&
    cargo test --locked -p anui --test targets -- --ignored react
}
qml() {
  # Absolute paths: with relative ones qmllint does not see singletons in qmldir.
  qmllint --max-warnings 0 "$PWD"/examples/qml/*.qml "$PWD"/examples/qml/anui/*.qml "$PWD"/examples/qml/fixtures/*.qml &&
    cargo test --locked -p anui --test targets -- --ignored qml
}
rune() {
  (cd examples/rune && cargo fmt --check && cargo build --locked --offline) &&
    cargo test --locked -p anui --test targets -- --ignored rune
}

# The graders of the benchmark, one target at a time: scripts/check.sh bench-react
bench() {
  (cd bench && bun install --ignore-scripts --frozen-lockfile && bun audit && bun run typecheck && bun lint . && bun selftest.ts "$1")
}
bench-react() { bench react; }
bench-qml() { bench qml; }
bench-rune() { bench rune; }

jobs=("$@")
[ ${#jobs[@]} -eq 0 ] && jobs=(core react qml rune)
declare -A pids
for j in "${jobs[@]}"; do "$j" >"$logs/$j" 2>&1 & pids[$j]=$!; done
failed=0
for j in "${jobs[@]}"; do
  if wait "${pids[$j]}"; then echo "pass  $j"; else echo "FAIL  $j"; tail -40 "$logs/$j"; failed=1; fi
done
exit $failed
