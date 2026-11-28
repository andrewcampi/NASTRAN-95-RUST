#!/bin/bash
# Compile parity/drivers/dbmmgr.f against the pinned Fortran baseline, run it,
# and diff its stdout against parity/golden/dbmmgr.txt. The Fortran is the
# oracle; the golden is never regenerated from Rust.
#
# DBMMGR is not a leaf: it calls DBMALB, DBMREL, DBMRLB, DBMMOV and LOCFX, so
# those pinned sources are linked in as well. The four routines that touch the
# outside world (DBMIO, DBMFDP, DSMSG, MESAGE) plus DBMDMP are replaced by the
# fixed-output stubs at the end of the driver.
#
# -fno-automatic matches scripts/build-baseline.sh: DBMMGR keeps NBUFF3 in a
# local that is only assigned on the first call, so the pinned baseline relies
# on static locals for it to survive between calls.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"

OUT="$(mktemp -d)"
trap 'rm -rf "$OUT"' EXIT

gfortran -O0 -ffp-contract=off -fno-fast-math -fno-automatic -std=legacy -fdec \
  -ffixed-line-length-none -Ivendor/nastran95/mds -o "$OUT/dbmmgr_drv" \
  parity/drivers/dbmmgr.f \
  vendor/nastran95/mds/dbmmgr.f \
  vendor/nastran95/mds/dbmalb.f \
  vendor/nastran95/mds/dbmrel.f \
  vendor/nastran95/mds/dbmrlb.f \
  vendor/nastran95/mds/dbmmov.f \
  vendor/nastran95/mds/mapfns.f

"$OUT/dbmmgr_drv" > "$OUT/dbmmgr.out"

diff -u parity/golden/dbmmgr.txt "$OUT/dbmmgr.out"
echo "DBMMGR parity OK (empty diff vs parity/golden/dbmmgr.txt)"
