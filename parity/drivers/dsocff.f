      PROGRAM DSOCFFDR
C     Fixed-input driver for DSOCFF ( mds/dsocff.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSOCFF ( mds/dsocff.f ) has three dummy arguments.  The source, with
C     the trailing blanks stripped, is:
C
C       SUBROUTINE DSOCFF ( DSNAME, IUNIT, ISTATUS )
C       CHARACTER*72      DSNAME
C       COMMON / SYSTEM / SYSBUF, IWR
C       COMMON / MACHIN / MAC(3), LQRO
C       INCLUDE  'DSIOF.COM'
C       OPEN  ( UNIT=IUNIT, FILE=DSNAME    , IOSTAT=ISTATUS, ERR=100
C      &,       STATUS='UNKNOWN' )
C   100 CLOSE ( UNIT=IUNIT, STATUS='DELETE', IOSTAT=ISTATUS, ERR=701 )
C       nbuff4 = nbuff * ( MOD(LQRO,100) / 10 )
C       OPEN  ( UNIT=IUNIT, FILE=DSNAME, RECL=NBUFF4, STATUS='NEW'
C      &,       access='direct', form='unformatted',IOSTAT=ISTATUS
C      &,       ERR=702 )
C       GO TO 777
C   701 WRITE ( IWR, 901 ) IUNIT, ISTATUS, DSNAME
C   901 FORMAT(//,' FATAL ERROR IN DSOCFF, UNABLE TO CLOSE UNIT=',I4
C      &,         ' STATUS='I4
C      &,       /,' FILE NAME=',A72 )
C       ICCERR = ISTATUS
C       CALL DSMSG  ( 101 )
C       CALL MESAGE ( -61, 0, 0 )
C   702 WRITE ( IWR, 902 ) IUNIT, ISTATUS, DSNAME
C   902 FORMAT(//,' FATAL ERROR IN DSOCFF, UNABLE TO OPEN UNIT=',I4
C      &,         ' STATUS=',I4
C      &,       /,' FILE NAME=',A72 )
C       ICCERR = ISTATUS
C       CALL DSMSG  ( 101 )
C       CALL MESAGE ( -61, 0, 0 )
C   777 RETURN
C
C     Three details are load-bearing and are pinned by the cases below:
C
C     * 100 is a labelled statement, not a branch target that skips ahead:
C       after the CLOSE the code falls through into the second OPEN.  So a
C       failed first OPEN still attempts the STATUS='NEW' open.
C     * The CLOSE writes ISTATUS, so it overwrites the first OPEN's status
C       before the second OPEN runs.
C     * 701 has no GO TO 777, so a failing CLOSE prints both messages and
C       calls DSMSG/MESAGE twice.
C
C     DSMSG ( mds/dsmsg.f ) and MESAGE ( mis/mesage.f ) are separate modules
C     and are not part of this ticket, so each is stubbed below as a
C     separate program unit.  The stubs record the arguments DSOCFF handed
C     them instead of aborting, so the error arms fit in one deterministic
C     run.
C
C     Cases:
C
C       CASE 1: NBUFF=100, LQRO=50 -> NBUFF4=500, both opens succeed,
C                                    ISTATUS=0, no message
C       CASE 2: DSNAME in a missing directory -> the first OPEN fails with
C                                    ISTATUS=2, the CLOSE of the unopened
C                                    unit reports 0, the STATUS='NEW' open
C                                    fails with ISTATUS=2, so 702 reports 2
C       CASE 3: NBUFF=0 -> NBUFF4=0, the first OPEN and the CLOSE succeed,
C                                    the second OPEN rejects RECL=0 with
C                                    ISTATUS=5002 and 702 reports 5002
C
C     The 701 arm (a failing CLOSE) is not reachable deterministically: the
C     baseline reports IOSTAT=0 for CLOSE of a unit that was never opened and
C     for CLOSE STATUS='DELETE' of a file in a read-only directory, and
C     CLOSE(UNIT=6,STATUS='DELETE') terminates the process.  It is covered by
C     a Rust unit test with a host that reports a close failure.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsocff_drv \
C         parity/drivers/dsocff.f vendor/nastran95/mds/dsocff.f
      INCLUDE 'DSIOF.COM'
      INTEGER SYSBUF, IWR
      COMMON / SYSTEM / SYSBUF, IWR
      INTEGER MAC(3), LQRO
      COMMON / MACHIN / MAC, LQRO
      INTEGER K, IUNIT, ISTATUS, NTRACE
      INTEGER TRCKND(4), TRCARG(4)
      COMMON / DRVTRC / TRCKND, TRCARG, NTRACE
      CHARACTER*72 DSNAME
      EXTERNAL DSOCFF
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      SYSBUF = 0
      MAC(1) = 0
      MAC(2) = 0
      MAC(3) = 0
C
      DO 20 K = 1, 3
         NTRACE = 0
         DO 10 I = 1, 4
            TRCKND( I ) = 0
            TRCARG( I ) = 0
   10    CONTINUE
         IUNIT   = 50 + K
         ISTATUS = -777
         NBUFF   = 100
         LQRO    = 50
         DSNAME  = 'dsocff_drv.dat'
         IF (K .EQ. 2) DSNAME = '/nonexistent-dir-gag50/dsocff.dat'
         IF (K .EQ. 3) NBUFF  = 0
         CALL DSOCFF ( DSNAME, IUNIT, ISTATUS )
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
