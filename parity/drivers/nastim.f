      PROGRAM NASTIMDR
C     Fixed-input driver for NASTIM ( mds/nastim.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     NASTIM ( mds/nastim.f ) has four dummy arguments:
C
C       SUBROUTINE NASTIM (IHR, IMN, ISC, CPUSEC)
C       REAL ARRAY(2), T
C       CALL ETIME(ARRAY,T)
C       SECS   = ARRAY(2)
C       IHR    = SECS / 3600.
C       IMN    = ( SECS - 3600.*IHR ) / 60.
C       ISC    = SECS - ( 3600.*IHR ) - ( 60.*IMN )
C       CPUSEC = SECS
C
C     ETIME is the machine dependent clock, so the driver replaces it with a
C     fixed clock at compile time:
C
C       -cpp -DETIME=DRVETIME
C
C     DRVETIME keeps the ETIME contract the baseline relies on: ARRAY(1) is
C     the user time, ARRAY(2) the system time, T the total.  NASTIM reads
C     ARRAY(2), so the golden pins NASTIM's arithmetic on a known SECS
C     instead of the wall clock.
C
C     Build (from the repository root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -cpp -DETIME=DRVETIME \
C         -o /tmp/nastim_drv parity/drivers/nastim.f \
C         build/nastran95/mds/nastim.f
C
C     build/nastran95/mds/nastim.f is the pinned baseline source produced by
C     scripts/build-baseline.sh (vendor/nastran95/mds/nastim.f plus the
C     reviewed patches/nastran95.patch).  The unpatched vendor text does not
C     compile with gfortran 12: `CALL ETIME(ARRAY)` has the wrong arity for
C     the standard ETIME(TIME,RESULT) intrinsic.
      INTEGER IHR, IMN, ISC, K
      REAL CPUSEC, SECS
      COMMON / DRVCLK / SECS
      EXTERNAL NASTIM
      REAL CASES(7)
      DATA CASES / 0.0, 0.5, 59.99, 3600.0, 3725.75, 12345.678,
     1             86399.5 /
C
      DO 10 K = 1, 7
         SECS   = CASES(K)
         IHR    = -1
         IMN    = -1
         ISC    = -1
         CPUSEC = -1.0
         CALL NASTIM(IHR, IMN, ISC, CPUSEC)
         WRITE(6,900) K, IHR, IMN, ISC, CPUSEC
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I6,1X,I3,1X,I3,1X,ES24.16E3)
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
