#!/bin/bash
# Compile parity/drivers/wrttrl.f against the pinned Fortran baseline, run it,
# and diff its stdout against parity/golden/wrttrl.txt. The Fortran is the
# oracle; the golden is never regenerated from Rust.
#
# WRTTRL is not a leaf: it calls FNAME, LSHIFT, RSHIFT, ANDF and ORF, so the
# pinned sources for those are linked in as well. MESAGE and SSWTCH are
# replaced by the fixed-output stubs at the end of the driver.
#
# -fallow-invalid-boz matches scripts/build-baseline.sh: the driver seeds the
# FIAT name words with Z'...' literals in assignment statements.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

OUT="$(mktemp -d)"
trap 'rm -rf "$OUT"' EXIT

gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
  -fallow-invalid-boz -ffixed-line-length-none -o "$OUT/wrttrl_drv" \
  parity/drivers/wrttrl.f \
  vendor/nastran95/mis/wrttrl.f \
  vendor/nastran95/mis/fname.f \
  vendor/nastran95/mds/mapfns.f

"$OUT/wrttrl_drv" > "$OUT/wrttrl.out"

diff -u parity/golden/wrttrl.txt "$OUT/wrttrl.out"
echo "WRTTRL parity OK (empty diff vs parity/golden/wrttrl.txt)"
