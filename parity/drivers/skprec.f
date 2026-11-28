      PROGRAM SKPRECDR
C     Fixed-input driver for SKPREC ( mis/skprec.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     SKPREC ( mis/skprec.f ) has two dummy arguments:
C
C       SUBROUTINE SKPREC(IFILE,K)
C       INTEGER NAME(2)
C       DATA NAME /4HSKPR,2HEC /
C       IF( K ) 10,30,20
C    10 M=IABS(K)
C       DO 15 I=1,M
C       CALL BCKREC(IFILE)
C    15 CONTINUE
C       GO TO 30
C    20 DO 25 I=1,K
C       CALL FWDREC(*40,IFILE)
C    25 CONTINUE
C    30 RETURN
C    40 CALL MESAGE(-2,IFILE,NAME)
C       GO TO 30
C
C     BCKREC ( mds/bckrec.f ), FWDREC ( mds/fwdrec.f ) and MESAGE
C     ( mis/mesage.f ) are separate modules and are not part of this ticket,
C     so each is stubbed below as a separate program unit.  The stubs record
C     the call order and the file number they were handed; the FWDREC stub
C     takes its alternate return for file 804.
C
C     Cases:
C
C       CASE 1: K = -3 -> three BCKREC calls, no FWDREC
C       CASE 2: K =  0 -> no calls at all
C       CASE 3: K =  2 -> two FWDREC calls, both normal
C       CASE 4: K =  2 -> the first FWDREC takes alternate return 1, so
C               SKPREC calls MESAGE(-2, IFILE, 'SKPR' 'EC  ') and returns
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -o /tmp/skprec_drv parity/drivers/skprec.f vendor/nastran95/mis/skprec.f
      INTEGER IFILE, K, TRACE(4), NAMESEEN(4), NTRACE, KCASE(4)
      INTEGER MESNO, MESPARM, MESNAM(2)
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVMES / MESNO, MESPARM, MESNAM
      EXTERNAL SKPREC
C
      KCASE(1) = -3
      KCASE(2) =  0
      KCASE(3) =  2
      KCASE(4) =  2
C
      DO 10 K = 1, 4
         NTRACE      = 0
         TRACE(1)    = 0
         TRACE(2)    = 0
         TRACE(3)    = 0
         TRACE(4)    = 0
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAMESEEN(3) = 0
         NAMESEEN(4) = 0
         MESNO       = 0
         MESPARM     = 0
         MESNAM(1)   = 0
         MESNAM(2)   = 0
         IFILE       = 800 + K
         CALL SKPREC( IFILE, KCASE(K) )
         WRITE(6,900) K, IFILE, KCASE(K), NTRACE,
     1                TRACE(1), TRACE(2), TRACE(3), TRACE(4),
     2                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3), NAMESEEN(4)
         IF (MESNO .NE. 0) THEN
            WRITE(6,901) MESNO, MESPARM, MESNAM(1), MESNAM(2)
         END IF
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I3,1X,I1,4(1X,I1),4(1X,I4))
  901 FORMAT('MESAGE ',I4,1X,I6,1X,2A4)
      STOP
      END
C
      SUBROUTINE BCKREC ( FILE )
C     Test double for mds/bckrec.f.
      INTEGER FILE
      INTEGER TRACE(4), NAMESEEN(4), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 1
      NAMESEEN(NTRACE) = FILE
      RETURN
      END
C
      SUBROUTINE FWDREC ( *, FILE )
C     Test double for mds/fwdrec.f.  File 804 takes the alternate return.
      INTEGER FILE
      INTEGER TRACE(4), NAMESEEN(4), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = FILE
      IF (FILE .EQ. 804) RETURN 1
      RETURN
      END
C
      SUBROUTINE MESAGE (NO, PARM, NAME)
C     Test double for mis/mesage.f.  Records the queued message instead of
C     aborting, so the alternate-return arm is reachable in one run.
      INTEGER NO, PARM, NAME(2)
      INTEGER TRACE(4), NAMESEEN(4), NTRACE
      INTEGER MESNO, MESPARM, MESNAM(2)
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVMES / MESNO, MESPARM, MESNAM
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 3
      NAMESEEN(NTRACE) = PARM
      MESNO            = NO
      MESPARM          = PARM
      MESNAM(1)        = NAME(1)
      MESNAM(2)        = NAME(2)
      RETURN
      END
