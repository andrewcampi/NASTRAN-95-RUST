      PROGRAM EOFDR
C     Fixed-input driver for EOF ( mds/eof.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     EOF ( mds/eof.f ) has one dummy argument:
C
C       SUBROUTINE EOF ( FILE )
C       INCLUDE 'DSIOF.COM'
C       INTEGER FILE
C       NAME   = FILE
C       IRETRN = 0
C       CALL DSGEFL
C       CALL DSEFWR
C       CALL DSSDCB
C       RETURN
C
C     DSGEFL, DSEFWR and DSSDCB are separate modules and are not part of
C     this ticket, so each is stubbed below as a separate program unit.  The
C     stubs record the call order, the NAME they were handed and the IRETRN
C     they saw.  The DSGEFL stub also clobbers IRETRN with 7, so the golden
C     proves EOF sets IRETRN = 0 *before* the first call rather than relying
C     on whatever the previous operation left behind.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/eof_drv parity/drivers/eof.f vendor/nastran95/mds/eof.f
      INCLUDE 'DSIOF.COM'
      INTEGER FILE, K, TRACE(3), NAMESEEN(3), IRTSEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, IRTSEEN, NTRACE
      EXTERNAL EOF
C
      DO 10 K = 1, 3
         NTRACE      = 0
         TRACE(1)    = 0
         TRACE(2)    = 0
         TRACE(3)    = 0
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAMESEEN(3) = 0
         IRTSEEN(1)  = 0
         IRTSEEN(2)  = 0
         IRTSEEN(3)  = 0
         NAME   = -1
         IRETRN = 5
         FILE   = 200 + K
         CALL EOF( FILE )
         WRITE(6,900) K, FILE, NAME, IRETRN, NTRACE,
     1                TRACE(1), TRACE(2), TRACE(3),
     2                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3),
     3                IRTSEEN(1), IRTSEEN(2), IRTSEEN(3)
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I12,1X,I3,1X,I1,3(1X,I1),
     1       3(1X,I12),3(1X,I3))
      STOP
      END
C
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), IRTSEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, IRTSEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 1
      NAMESEEN(NTRACE) = NAME
      IRTSEEN(NTRACE)  = IRETRN
      IRETRN = 7
      RETURN
      END
C
      SUBROUTINE DSEFWR
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), IRTSEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, IRTSEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = NAME
      IRTSEEN(NTRACE)  = IRETRN
      RETURN
      END
C
      SUBROUTINE DSSDCB
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), IRTSEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, IRTSEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 3
      NAMESEEN(NTRACE) = NAME
      IRTSEEN(NTRACE)  = IRETRN
      RETURN
      END
