#!/bin/bash
# Rebuild parity/golden/pexit.txt from the pinned Fortran baseline and diff it.
#
# PEXIT needs two things the other unit drivers do not:
#
#   1. The pinned baseline applies patches/nastran95.patch, whose only
#      pexit.f hunk renames the gfortran intrinsic LINK to NASLNK. The
#      driver is built against that same reviewed source, so the patch hunk
#      is applied to a scratch copy here.
#   2. The oracle ends with CALL EXIT(0), which gfortran resolves to its
#      intrinsic and which terminates the process. The driver therefore runs
#      one case per invocation, selected by a list-directed read of the case
#      number from stdin, and the golden is the concatenation of the six runs.
#
# The Fortran is the oracle; the golden is never regenerated from Rust.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

OUT="$(mktemp -d)"
trap 'rm -rf "$OUT"' EXIT

mkdir -p "$OUT/src/mis"
cp vendor/nastran95/mis/pexit.f "$OUT/src/mis/pexit.f"
perl -pi -e 's/\r$//' "$OUT/src/mis/pexit.f"
# The reviewed patch hunk from patches/nastran95.patch.
sed -i 's/CALL LINK (-1,NOSBE,1)/CALL NASLNK (-1,NOSBE,1)/' "$OUT/src/mis/pexit.f"

gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
  -ffixed-line-length-none -o "$OUT/pexit_drv" \
  parity/drivers/pexit.f "$OUT/src/mis/pexit.f"

for k in 1 2 3 4 5 6; do
  echo "$k" | "$OUT/pexit_drv"
done > "$OUT/pexit.out" 2>&1

diff -u parity/golden/pexit.txt "$OUT/pexit.out"
echo "PEXIT parity OK (empty diff vs parity/golden/pexit.txt)"
