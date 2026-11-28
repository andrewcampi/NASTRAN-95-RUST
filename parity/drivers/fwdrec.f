      PROGRAM FWDRECDR
C     Fixed-input driver for FWDREC ( mds/fwdrec.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     FWDREC ( mds/fwdrec.f ) has one alternate return and one dummy:
C
C       SUBROUTINE FWDREC ( *, FILE )
C       INCLUDE 'DSIOF.COM'
C       INTEGER FILE
C       NAME = FILE
C       CALL DSGEFL
C       CALL DSFWR1
C       CALL DSSDCB
C       IF ( IRETRN .EQ. 1 ) RETURN 1
C       RETURN
C
C     DSGEFL, DSFWR1 and DSSDCB are separate modules and are not part of
C     this ticket, so each is stubbed below as a separate program unit.  The
C     DSFWR1 stub sets IRETRN from a per-case table, which is the only input
C     FWDREC's alternate return depends on.  The stubs also record the call
C     order and the NAME they were handed.
C
C     Cases: IRETRN = 1 (alternate return taken), 0 and 2 (normal return).
C     The last case proves the test is `IRETRN .EQ. 1`, not `IRETRN .NE. 0`.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/fwdrec_drv parity/drivers/fwdrec.f \
C         vendor/nastran95/mds/fwdrec.f
      INCLUDE 'DSIOF.COM'
      INTEGER FILE, K, TRACE(3), NAMESEEN(3), NTRACE, IRETAB(3), ALT
      INTEGER ALTFLG
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVIRT / IRETAB
      EXTERNAL FWDREC
C
      IRETAB(1) = 1
      IRETAB(2) = 0
      IRETAB(3) = 2
C
      DO 10 K = 1, 3
         NTRACE      = 0
         TRACE(1)    = 0
         TRACE(2)    = 0
         TRACE(3)    = 0
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAMESEEN(3) = 0
         NAME   = -1
         IRETRN = -1
         FILE   = 300 + K
         ALTFLG = 0
         CALL FWDREC( *20, FILE )
         WRITE(6,900) K, FILE, NAME, IRETRN, ALTFLG, NTRACE,
     1                TRACE(1), TRACE(2), TRACE(3),
     2                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3)
         GO TO 10
   20    ALTFLG = 1
         WRITE(6,900) K, FILE, NAME, IRETRN, ALTFLG, NTRACE,
     1                TRACE(1), TRACE(2), TRACE(3),
     2                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3)
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I12,1X,I3,1X,I1,1X,I1,3(1X,I1),
     1       3(1X,I12))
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
      SUBROUTINE DSFWR1
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), NTRACE, IRETAB(3)
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVIRT / IRETAB
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = NAME
      IRETRN = IRETAB(NAME - 300)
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
