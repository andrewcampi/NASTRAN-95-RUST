      PROGRAM BCKRECDR
C     Fixed-input driver for BCKREC ( mds/bckrec.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     BCKREC ( mds/bckrec.f ) has one dummy argument:
C
C       SUBROUTINE BCKREC ( FILE )
C       INCLUDE 'DSIOF.COM'
C       INTEGER FILE
C       NAME = FILE
C       CALL DSGEFL
C       CALL DSBRC1
C       CALL DSSDCB
C       RETURN
C
C     DSGEFL, DSBRC1 and DSSDCB are separate modules and are not part of
C     this ticket, so each is stubbed below as a separate program unit.  The
C     stubs record the call order and the NAME they were handed, which is
C     exactly what BCKREC is responsible for: it must set NAME from FILE
C     before the first call and then run the three routines in source order.
C
C     NAME is seeded with a sentinel before each call so a missing
C     NAME = FILE assignment shows up in the golden.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/bckrec_drv parity/drivers/bckrec.f \
C         vendor/nastran95/mds/bckrec.f
      INCLUDE 'DSIOF.COM'
      INTEGER FILE, K, TRACE(3), NAMESEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      EXTERNAL BCKREC
C
      DO 10 K = 1, 3
         NTRACE      = 0
         TRACE(1)    = 0
         TRACE(2)    = 0
         TRACE(3)    = 0
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAMESEEN(3) = 0
         NAME  = -1
         FILE  = 100 + K
         CALL BCKREC( FILE )
         WRITE(6,900) K, FILE, NAME, NTRACE,
     1                TRACE(1), TRACE(2), TRACE(3),
     2                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3)
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I12,1X,I1,3(1X,I1),3(1X,I12))
      STOP
      END
C
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 1
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
C
      SUBROUTINE DSBRC1
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
C
      SUBROUTINE DSSDCB
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 3
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
