      PROGRAM GOPENDR
C     Fixed-input driver for GOPEN ( mis/gopen.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     GOPEN ( mis/gopen.f ) has three dummy arguments:
C
C       SUBROUTINE GOPEN (FILE,BUFFER,OPTION)
C       INTEGER FILE,OPTION,ERR,OUTREW,OUTNOR
C       REAL    BUFFER(1),SUBNAM(2),HEADER(2)
C       DATA    SUBNAM / 4H GOP,4HEN  /
C       DATA    OUTREW,INPNOR,OUTNOR  / 1,2,3 /
C       CALL OPEN (*200,FILE,BUFFER,OPTION)
C       IF (OPTION.EQ.INPNOR .OR. OPTION.EQ.OUTNOR) GO TO 150
C       IF (OPTION.EQ.OUTREW)  GO TO 110
C       CALL READ (*201,*202,FILE,HEADER,2,1,ERR)
C       GO TO 150
C     110 CALL FNAME (FILE,HEADER)
C       CALL WRITE (FILE,HEADER,2,1)
C     150 RETURN
C     200 ERR = -1
C       GO TO 210
C     201 ERR = -2
C       GO TO 210
C     202 ERR = -3
C     210 CALL MESAGE (ERR,FILE,SUBNAM)
C       RETURN
C
C     OPEN ( mds/open.f ), READ ( mds/read.f ), WRITE ( mds/write.f ),
C     FNAME ( mis/fname.f ) and MESAGE ( mis/mesage.f ) are separate modules
C     and are not part of this ticket, so each is stubbed below as a separate
C     program unit.  The stubs record the call order and the arguments GOPEN
C     handed them; the OPEN and READ stubs take the alternate return selected
C     by the file number.
C
C     Cases:
C
C       CASE 1: OPTION = 0, OPEN and READ succeed -> READ(FILE,HEADER,2,1,ERR)
C       CASE 2: OPTION = 1                       -> FNAME then WRITE(...,2,1)
C       CASE 3: OPTION = 2                       -> no header I/O at all
C       CASE 4: OPTION = 3                       -> no header I/O at all
C       CASE 5: OPTION = 0, OPEN alternate return -> MESAGE(-1, FILE, ...)
C       CASE 6: OPTION = 0, READ alternate return 1 -> MESAGE(-2, FILE, ...)
C       CASE 7: OPTION = 0, READ alternate return 2 -> MESAGE(-3, FILE, ...)
C
C     The MESAGE stub records the message instead of aborting, so all seven
C     paths fit in one deterministic run.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -o /tmp/gopen_drv parity/drivers/gopen.f vendor/nastran95/mis/gopen.f
      INTEGER FILE, OPTION, K, TRACE(5), NAMESEEN(5), NTRACE
      INTEGER MESNO(5), MESPARM(5), MESNAM(2,5)
      REAL    BUFFER(4)
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVMES / MESNO, MESPARM, MESNAM
      EXTERNAL GOPEN
C
      DO 10 K = 1, 7
         NTRACE      = 0
         TRACE(1)    = 0
         TRACE(2)    = 0
         TRACE(3)    = 0
         TRACE(4)    = 0
         TRACE(5)    = 0
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAMESEEN(3) = 0
         NAMESEEN(4) = 0
         NAMESEEN(5) = 0
         MESNO(1)    = 0
         MESNO(2)    = 0
         MESNO(3)    = 0
         MESNO(4)    = 0
         MESNO(5)    = 0
         MESPARM(1)  = 0
         MESPARM(2)  = 0
         MESPARM(3)  = 0
         MESPARM(4)  = 0
         MESPARM(5)  = 0
         MESNAM(1,1) = 0
         MESNAM(2,1) = 0
         MESNAM(1,2) = 0
         MESNAM(2,2) = 0
         MESNAM(1,3) = 0
         MESNAM(2,3) = 0
         MESNAM(1,4) = 0
         MESNAM(2,4) = 0
         MESNAM(1,5) = 0
         MESNAM(2,5) = 0
         BUFFER(1)   = -1.0
         BUFFER(2)   = -1.0
         BUFFER(3)   = -1.0
         BUFFER(4)   = -1.0
         FILE        = 700 + K
         OPTION      = 0
         IF (K .EQ. 2) OPTION = 1
         IF (K .EQ. 3) OPTION = 2
         IF (K .EQ. 4) OPTION = 3
         CALL GOPEN( FILE, BUFFER, OPTION )
         WRITE(6,900) K, FILE, OPTION, NTRACE,
     1                TRACE(1), TRACE(2), TRACE(3), TRACE(4), TRACE(5),
     2                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3),
     3                NAMESEEN(4), NAMESEEN(5),
     4                MESNO(1), MESNO(2), MESNO(3), MESNO(4), MESNO(5),
     5                MESPARM(1), MESPARM(2), MESPARM(3),
     6                MESPARM(4), MESPARM(5)
         IF (NTRACE .GT. 0) THEN
            IF (TRACE(NTRACE) .EQ. 5) THEN
               WRITE(6,901) MESNO(NTRACE), MESPARM(NTRACE),
     1                       MESNAM(1,NTRACE), MESNAM(2,NTRACE)
            END IF
         END IF
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I2,1X,I1,5(1X,I1),5(1X,I4),
     1       5(1X,I4),5(1X,I4))
  901 FORMAT('MESAGE ',I4,1X,I6,1X,2A4)
      STOP
      END
C
      SUBROUTINE OPEN (*, NAMFIL, BUFF, OP)
C     Test double for mds/open.f.  File 705 takes the alternate return.
      INTEGER NAMFIL, OP
      REAL    BUFF(1)
      INTEGER TRACE(5), NAMESEEN(5), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 1
      NAMESEEN(NTRACE) = NAMFIL
      IF (NAMFIL .EQ. 705) RETURN 1
      RETURN
      END
C
      SUBROUTINE READ (*, *, FILE, IDATA, N, IEORFL, M)
C     Test double for mds/read.f.  File 706 takes alternate return 1 and
C     file 707 takes alternate return 2.
      INTEGER FILE, N, IEORFL, M
      REAL    IDATA(4)
      INTEGER TRACE(5), NAMESEEN(5), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = FILE
      M = 2
      IF (FILE .EQ. 706) RETURN 1
      IF (FILE .EQ. 707) RETURN 2
      IDATA(1) = 11.0
      IDATA(2) = 12.0
      RETURN
      END
C
      SUBROUTINE FNAME (FILE, NAME)
C     Test double for mis/fname.f.
      INTEGER FILE, NAME(2)
      INTEGER TRACE(5), NAMESEEN(5), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 3
      NAMESEEN(NTRACE) = FILE
      NAME(1) = FILE
      NAME(2) = 0
      RETURN
      END
C
      SUBROUTINE WRITE (FILE, IDATA, N, EORFLG)
C     Test double for mds/write.f.
      INTEGER FILE, N, EORFLG
      REAL    IDATA(4)
      INTEGER TRACE(5), NAMESEEN(5), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 4
      NAMESEEN(NTRACE) = FILE
      RETURN
      END
C
      SUBROUTINE MESAGE (NO, PARM, NAME)
C     Test double for mis/mesage.f.  Records the queued message instead of
C     aborting, so every GOPEN error arm is reachable in one run.
      INTEGER NO, PARM, NAME(2)
      INTEGER TRACE(5), NAMESEEN(5), NTRACE
      INTEGER MESNO(5), MESPARM(5), MESNAM(2,5)
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVMES / MESNO, MESPARM, MESNAM
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 5
      NAMESEEN(NTRACE) = 0
      MESNO(NTRACE)    = NO
      MESPARM(NTRACE)  = PARM
      MESNAM(1,NTRACE) = NAME(1)
      MESNAM(2,NTRACE) = NAME(2)
      RETURN
      END
