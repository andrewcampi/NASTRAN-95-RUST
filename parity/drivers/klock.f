      PROGRAM KLOCKDR
C     Fixed-input driver for KLOCK ( mds/klock.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     KLOCK ( mds/klock.f ) has one dummy argument:
C
C       SUBROUTINE KLOCK (ICPUSC)
C       CALL CPUTIM (ICPUSC, ICPUSC, 0)
C       RETURN
C
C     CPUTIM is machine dependent (ETIME on the pinned baseline) and is
C     stubbed below as a separate program unit so the linker resolves the
C     external reference from klock.f to it.  The stub records IFLAG and the
C     number of calls and stores a fixed value in ICPUSC, so the golden pins
C     the call contract KLOCK is responsible for:
C
C       * CPUTIM is called exactly once,
C       * with IFLAG = 0 (the integer form),
C       * and the value CPUTIM leaves in ICPUSC is what KLOCK returns.
C
C     The same variable is passed as both ICPUSC and RCPUSC, exactly as the
C     oracle does; with IFLAG = 0 CPUTIM only writes ICPUSC, so the aliasing
C     is harmless and the stub never touches RCPUSC on that path.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/klock_drv parity/drivers/klock.f \
C         vendor/nastran95/mds/klock.f
      INTEGER ICPUSC, K, IFLAG, NCALL
      COMMON / DRVCPU / IFLAG, NCALL
      EXTERNAL KLOCK
C
      DO 10 K = 1, 3
         IFLAG  = -99
         NCALL  = 0
         ICPUSC = -1
         CALL KLOCK( ICPUSC )
         WRITE(6,900) K, ICPUSC, IFLAG, NCALL
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I12,1X,I3,1X,I3)
      STOP
      END
C
      SUBROUTINE CPUTIM (ICPUSC, RCPUSC, IFLAG)
C     Test double for the machine-dependent clock.  IFLAG = 0 is the only
C     path KLOCK uses; the real routine would store the CPU seconds here.
      INTEGER ICPUSC, IFLAG
      REAL    RCPUSC
      INTEGER IFLAGSV, NCALL
      COMMON / DRVCPU / IFLAGSV, NCALL
      NCALL   = NCALL + 1
      IFLAGSV = IFLAG
      IF (IFLAG .EQ. 0) THEN
         ICPUSC = 100*NCALL + 7
      ELSE
         RCPUSC = 1.5
      END IF
      RETURN
      END
