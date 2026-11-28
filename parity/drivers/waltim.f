      PROGRAM WALTIMDR
C     Fixed-input driver for WALTIM ( mds/waltim.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     WALTIM ( mds/waltim.f ) has one dummy argument:
C
C       SUBROUTINE WALTIM (WALSEC)
C       INTEGER WALSEC, TIME(3)
C       CALL ITIME ( TIME )
C       WALSEC = TIME(1) * 3600 + TIME(2) * 60 + TIME(3)
C
C     ITIME is the machine dependent clock, so the driver replaces it with a
C     fixed clock at compile time:
C
C       -cpp -DITIME=DRVITIME
C
C     DRVITIME keeps the ITIME contract: TIME(1) is the hour, TIME(2) the
C     minute, TIME(3) the second.  The golden therefore pins WALTIM's
C     arithmetic on known clock readings instead of the wall clock.
C
C     Build (from the repository root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -cpp -DITIME=DRVITIME \
C         -o /tmp/waltim_drv parity/drivers/waltim.f \
C         vendor/nastran95/mds/waltim.f
      INTEGER WALSEC, K, IH, IM, IS
      COMMON / DRVCLK / IH, IM, IS
      EXTERNAL WALTIM
      INTEGER CASES(3,6)
      DATA CASES / 0, 0, 0,
     1             1, 2, 3,
     2             23, 59, 59,
     3             12, 0, 0,
     4             0, 0, 1,
     5             10, 30, 45 /
C
      DO 10 K = 1, 6
         IH     = CASES(1,K)
         IM     = CASES(2,K)
         IS     = CASES(3,K)
         WALSEC = -1
         CALL WALTIM(WALSEC)
         WRITE(6,900) K, IH, IM, IS, WALSEC
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I2,1X,I2,1X,I2,1X,I6)
      STOP
      END
C
      SUBROUTINE DRVITIME (TIME)
C     Fixed clock standing in for the ITIME intrinsic.
      INTEGER TIME(3), IH, IM, IS
      COMMON / DRVCLK / IH, IM, IS
      TIME(1) = IH
      TIME(2) = IM
      TIME(3) = IS
      RETURN
      END
