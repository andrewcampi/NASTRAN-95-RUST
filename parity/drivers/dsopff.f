      PROGRAM DSOPFFDR
C     Fixed-input driver for DSOPFF ( mds/dsopff.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSOPFF ( mds/dsopff.f ) has three dummy arguments:
C
C       SUBROUTINE DSOPFF ( DSNAME, IUNIT, ISTATUS )
C       CHARACTER*72 DSNAME
C       COMMON / SYSTEM / SYSBUF, IWR
C       COMMON / MACHIN / MAC(3), LQRO
C       INCLUDE 'DSIOF.COM'
C       NBUFF4 = NBUFF * ( MOD(LQRO,100) / 10 )
C       OPEN ( UNIT=IUNIT, FILE=DSNAME, RECL=NBUFF4, FORM='UNFORMATTED',
C      &       ACCESS='DIRECT', IOSTAT=ISTATUS, ERR=701, STATUS='UNKNOWN' )
C       GO TO 777
C   701 WRITE ( IWR, 901 ) IUNIT, ISTATUS, DSNAME
C   901 FORMAT(//,' FATAL ERROR IN DSOPFF, UNABLE TO OPEN UNIT=',I4,
C      & ' IOSTAT=',I5,/,' FILE NAME=',A72 )
C       ICCERR = ISTATUS
C       CALL DSMSG  ( 101 )
C       CALL MESAGE ( -61, 0, 0 )
C   777 RETURN
C
C     DSMSG ( mds/dsmsg.f ) and MESAGE ( mis/mesage.f ) are separate modules
C     and are not part of this ticket, so each is stubbed below as a
C     separate program unit.  The stubs record the arguments DSOPFF handed
C     them instead of aborting, so the error arm fits in one deterministic
C     run.
C
C     NBUFF4 is a local and is not directly observable, but it is the RECL
C     of the OPEN, so the cases below pin it through the IOSTAT the baseline
C     reports:
C
C       CASE 1: NBUFF=100, LQRO=50  -> NBUFF4=500, open succeeds, ISTATUS=0
C       CASE 2: NBUFF=0,   LQRO=50  -> NBUFF4=0,   RECL invalid, ISTATUS=5002
C       CASE 3: NBUFF=100, LQRO=9   -> MOD(9,100)/10 = 0, NBUFF4=0, ISTATUS=5002
C       CASE 4: NBUFF=100, LQRO=50, DSNAME in a missing directory
C                                   -> open fails, ISTATUS=2, error message
C
C     CASE 3 is the one that pins the integer division: 9/10 truncates to 0,
C     so a port that used a real division would compute NBUFF4=90 and open
C     successfully.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsopff_drv \
C         parity/drivers/dsopff.f vendor/nastran95/mds/dsopff.f
      INCLUDE 'DSIOF.COM'
      INTEGER SYSBUF, IWR
      COMMON / SYSTEM / SYSBUF, IWR
      INTEGER MAC(3), LQRO
      COMMON / MACHIN / MAC, LQRO
      INTEGER K, IUNIT, ISTATUS, NTRACE
      INTEGER TRCKND(4), TRCARG(4)
      COMMON / DRVTRC / TRCKND, TRCARG, NTRACE
      CHARACTER*72 DSNAME
      EXTERNAL DSOPFF
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      SYSBUF = 0
      MAC(1) = 0
      MAC(2) = 0
      MAC(3) = 0
C
      DO 20 K = 1, 4
         NTRACE = 0
         DO 10 I = 1, 4
            TRCKND( I ) = 0
            TRCARG( I ) = 0
   10    CONTINUE
         IUNIT   = 40 + K
         ISTATUS = -777
         NBUFF   = 100
         LQRO    = 50
         DSNAME  = 'dsopff_drv.dat'
         IF (K .EQ. 2) NBUFF = 0
         IF (K .EQ. 3) LQRO  = 9
         IF (K .EQ. 4) DSNAME = '/nonexistent-dir-gag50/dsopff.dat'
         CALL DSOPFF ( DSNAME, IUNIT, ISTATUS )
         WRITE(6,900) K, IUNIT, ISTATUS, NTRACE,
     1                TRCKND(1), TRCARG(1), TRCKND(2), TRCARG(2)
         IF (K .EQ. 1) CLOSE ( UNIT=IUNIT, STATUS='DELETE' )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' UNIT=',I3,' ISTATUS=',I6,' NTRACE=',I1,
     1       2(1X,I1,1X,I6))
      END
C
      SUBROUTINE DSMSG ( IMSG )
C     Test double for mds/dsmsg.f.
      INTEGER IMSG
      INTEGER TRCKND(4), TRCARG(4), NTRACE
      COMMON / DRVTRC / TRCKND, TRCARG, NTRACE
      NTRACE = NTRACE + 1
      TRCKND( NTRACE ) = 1
      TRCARG( NTRACE ) = IMSG
      RETURN
      END
C
      SUBROUTINE MESAGE ( NO, PARM, NAME )
C     Test double for mis/mesage.f.
      INTEGER NO, PARM, NAME(2)
      INTEGER TRCKND(4), TRCARG(4), NTRACE
      COMMON / DRVTRC / TRCKND, TRCARG, NTRACE
      NTRACE = NTRACE + 1
      TRCKND( NTRACE ) = 2
      TRCARG( NTRACE ) = NO
      RETURN
      END
