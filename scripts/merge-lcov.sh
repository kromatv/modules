#!/usr/bin/env bash
# merge-lcov.sh REPORT...
#
# Prints one lcov report. `cargo llvm-cov` writes one per module, and a file two
# of them measured is listed once here: SonarCloud keeps only the last it reads.
set -euo pipefail

awk '
  /^SF:/ {
    file = substr($0, 4)
    if (!(file in lines)) { lines[file] = ""; files[++count] = file }
  }
  /^DA:/ {
    split(substr($0, 4), at, ",")
    if (!((file, at[1]) in ran)) lines[file] = lines[file] " " at[1]
    ran[file, at[1]] = ran[file, at[1]] || at[2] > 0
  }
  END {
    for (i = 1; i <= count; i++) {
      file = files[i]
      print "SF:" file
      total = split(lines[file], line, " ")
      for (j = 1; j <= total; j++) print "DA:" line[j] "," ran[file, line[j]]
      print "end_of_record"
    }
  }
' "$@"
