      PROGRAM CPUTIMDR
C     Fixed-input driver for CPUTIM ( mds/cputim.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     CPUTIM ( mds/cputim.f, universal version ) has three dummy arguments:
C
C       SUBROUTINE CPUTIM (ICPUSC,RCPUSC,IFLAG)
C       REAL ARRAY(2), T
C       CALL ETIME(ARRAY,T)
C       T=ARRAY(2)
C       IF (IFLAG .NE. 0) GO TO 30
C       ICPUSC = T + .49
C       GO TO 40
C    30 SAVE   = RCPUSC
C       RCPUSC = T
C       IF (RCPUSC .LE. SAVE) RCPUSC = RCPUSC + 0.0001
C    40 RETURN
C
C     ETIME is the machine dependent clock, so the driver replaces it with a
C     fixed clock at compile time:
C
C       -cpp -DETIME=DRVETIME
C
C     DRVETIME keeps the ETIME contract the baseline relies on: ARRAY(1) is
C     the user time, ARRAY(2) the system time, T the total.  CPUTIM reads
C     ARRAY(2), so the golden pins both arms of CPUTIM on a known T:
C
C       * IFLAG = 0 writes ICPUSC = trunc(T + .49) and leaves RCPUSC alone,
C       * IFLAG = 1 writes RCPUSC = T, bumped by 0.0001 when the new value
C         is not greater than the value the caller passed in.
C
C     Both arguments are pre-set to fixed sentinels before every call so the
C     golden also pins which argument each arm leaves untouched.
C
C     Build (from the repository root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -cpp -DETIME=DRVETIME \
C         -o /tmp/cputim_drv parity/drivers/cputim.f \
C         build/nastran95/mds/cputim.f
C
C     build/nastran95/mds/cputim.f is the pinned baseline source produced by
C     scripts/build-baseline.sh (vendor/nastran95/mds/cputim.f plus the
C     reviewed patches/nastran95.patch).  The unpatched vendor text does not
C     compile with gfortran 12: `CALL ETIME(ARRAY)` has the wrong arity for
C     the standard ETIME(TIME,RESULT) intrinsic.
      INTEGER ICPUSC, IFLAG, K
      REAL RCPUSC, SECS
      COMMON / DRVCLK / SECS
      EXTERNAL CPUTIM
      INTEGER KIFLAG(9)
      REAL KSECS(9), KIN(9)
      DATA KIFLAG / 0, 0, 0, 0, 1, 1, 1, 1, 1 /
      DATA KSECS  / 0.0, 0.5, 0.51, 3725.75, 1.5, 1.5, 1.5, 0.0,
     1              3725.75 /
      DATA KIN    / 0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 1.5, -1.0, 3725.75 /
C
      DO 10 K = 1, 9
         SECS   = KSECS(K)
         IFLAG  = KIFLAG(K)
         ICPUSC = -1
         RCPUSC = KIN(K)
         CALL CPUTIM(ICPUSC, RCPUSC, IFLAG)
         WRITE(6,900) K, IFLAG, ICPUSC, RCPUSC
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I1,1X,I12,1X,ES24.16E3)
      STOP
      END
C
      SUBROUTINE DRVETIME (ARRAY, T)
C     Fixed clock standing in for the ETIME intrinsic.
      REAL ARRAY(2), T, SECS
      COMMON / DRVCLK / SECS
      ARRAY(1) = SECS * 0.25
      ARRAY(2) = SECS
      T        = ARRAY(1) + ARRAY(2)
      RETURN
      END
