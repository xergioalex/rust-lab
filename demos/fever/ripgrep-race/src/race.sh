#!/usr/bin/env bash
# Races three tools and says how long each one took, in milliseconds.
# Every command runs two times before the clock starts, so the files are
# already in memory, and then twelve times. The answer is the median.
#
# The output goes to a pipe on purpose: when grep sees that nobody reads it
# (/dev/null), it stops at the first match, and that is not the same work.
set -euo pipefail
export LC_ALL=C.UTF-8
code="$(rustc +nightly-2026-12-18 --print sysroot)/lib/rustlib/src/rust"
rustc --edition 2024 -O src/mini.rs -o /tmp/mini

case "$1" in
  word)      # A word in all the source code of the standard library.
    where="$code"
    a=(grep -rnF Mutex); b=(rg -n --no-heading -F Mutex); c=(/tmp/mini Mutex) ;;
  fair)      # The same, but ripgrep with one thread and without skipping files.
    where="$code"
    a=(grep -rnF Mutex); b=(rg -uuu -j1 -n --no-heading -F Mutex); c=(/tmp/mini Mutex) ;;
  pattern)   # Not a word: a shape, with letters of any alphabet.
    where="$code"
    a=(grep -rnE '\w{8}Error\b'); b=(rg -n --no-heading '\w{8}Error\b'); c=() ;;
  one-file)  # Everything in a single large file, one thread each.
    where=/tmp/large.txt
    find "$code" -name '*.rs' -print0 | sort -z | xargs -0 cat >/tmp/once.txt
    cat /tmp/once.txt /tmp/once.txt /tmp/once.txt >"$where"
    a=(grep -nF Mutex); b=(rg -j1 -n -F Mutex); c=(/tmp/mini Mutex) ;;
  small)     # A single small file, as in a script.
    where="$code/library/std/src/lib.rs"
    a=(grep -nF Mutex); b=(rg -n -F Mutex); c=(/tmp/mini Mutex) ;;
esac

echo "searched $(du -sLm "$where" | cut -f1) MB in $(find "$where" -type f | wc -l) files"
commands=("${a[*]@Q} $where" "${b[*]@Q} $where")
[ ${#c[@]} -gt 0 ] && commands+=("${c[*]@Q} $where")
hyperfine -N --output pipe --warmup 2 --runs 12 --style none --export-csv /tmp/times.csv "${commands[@]}" >/dev/null
names=(grep ripgrep mini)
for i in "${!commands[@]}"; do
  lines="$(eval "${commands[$i]}" | wc -l)"
  # The columns of hyperfine: command, mean, deviation, median, user, system, min, max.
  tail -n "+$((i + 2))" /tmp/times.csv | head -1 | awk -F, -v name="${names[$i]}" -v lines="$lines" \
    '{ printf "%s %.1f ms, from %.1f to %.1f, %d lines found\n", name, $(NF-4)*1000, $(NF-1)*1000, $NF*1000, lines }'
done
