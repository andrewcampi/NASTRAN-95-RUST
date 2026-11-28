      PROGRAM DSWRITDR
C     Fixed-input driver for DSWRIT ( mds/dswrit.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSWRIT ( mds/dswrit.f ) has five dummy arguments:
C
C       SUBROUTINE DSWRIT ( IUNIT, BUFF, LEN, IREC, ICCERR )
C       INTEGER           BUFF( LEN )
C       COMMON / SYSTEM / SYSBUF, IWR
C       INCLUDE          'DSIOF.COM'
C       IF ( IREC .LE. 0 ) GO TO 701
C       WRITE ( IUNIT, REC=IREC, IOSTAT=ISTAT, ERR=702 ) BUFF
C       ICCERR = 0
C       GO TO 777
C   701 WRITE( IWR, 901 ) IUNIT, IREC, MDSNAM( IUNIT )
C       ICCERR = ISTAT
C       CALL DSMSG  ( 101 )
C       CALL MESAGE ( -61, 0, 0 )
C   702 WRITE ( IWR, 902 ) IUNIT, IREC, ISTAT, MDSNAM( IUNIT )
C       ICCERR = ISTAT
C       CALL DSMSG  ( 101 )
C       CALL MESAGE ( -61, 0, 0 )
C   777 CONTINUE
C       NUMWRI = NUMWRI + 1
C       RETURN
C       END
C
C     Quirks the golden pins:
C
C       * The 701 arm has no `GO TO 777`, so a bad record number falls
C         through into 702 and emits BOTH messages.
C       * `MDSNAM( IUNIT )` is indexed by the unit number, not by a dataset
C         number.
C       * On the 701 arm `ICCERR = ISTAT` reads ISTAT before it is assigned.
C         The driver makes that deterministic by doing a successful write
C         first: with -fno-automatic the local ISTAT is static and still
C         holds the 0 the previous call's IOSTAT left there.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dswrit_drv \
C         parity/drivers/dswrit.f vendor/nastran95/mds/dswrit.f
      INCLUDE 'DSIOF.COM'
      INTEGER SYSBUF, IWR
      COMMON / SYSTEM / SYSBUF, IWR
      INTEGER K, I, ISTAT, ICCERR, IREC, LEN, BUFF(125)
C     NB: NAME is a /DBM/ word, so the scratch string must not be called
C     NAME -- a CHARACTER*80 NAME would retype a common variable.
      CHARACTER*80 NAMTMP
      EXTERNAL DSWRIT
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      SYSBUF = 0
      NUMWRI = 0
      NUMREA = 0
      NUMOPN = 0
      NUMCLS = 0
C     Character assignment blank-pads, so the A72 edits below are clean.
      DO 5 I = 1, MAXFCB
         WRITE ( NAMTMP, 950 ) I
         MDSNAM( I ) = NAMTMP
    5 CONTINUE
      LEN = 125
      DO 6 I = 1, LEN
         BUFF( I ) = I
    6 CONTINUE
C
      OPEN ( UNIT=71, FILE='dswrit.dat', RECL=500, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='UNKNOWN' )
C
C     CASE 1 and 2 are good writes; they leave ISTAT=0 for CASE 3 and 4.
      DO 20 K = 1, 4
         IF (K .EQ. 1) IREC = 1
         IF (K .EQ. 2) IREC = 2
         IF (K .EQ. 3) IREC = 0
         IF (K .EQ. 4) IREC = -5
         ICCERR = -777
         CALL DSWRIT ( 71, BUFF, LEN, IREC, ICCERR )
         WRITE(6,900) K, IREC, ICCERR, NUMWRI
   20 CONTINUE
C
      CLOSE ( UNIT=71, STATUS='DELETE', IOSTAT=ISTAT )
      STOP
  900 FORMAT('CASE ',I1,' IREC=',I3,' ICCERR=',I6,' NUMWRI=',I2)
  950 FORMAT('DSNAME_',I2.2)
      END
C
      SUBROUTINE DSMSG ( IMSG )
C     Test double for mds/dsmsg.f.
      INTEGER IMSG
      WRITE(6,900) IMSG
  900 FORMAT('  DSMSG ',I4)
      RETURN
      END
C
      SUBROUTINE MESAGE ( NO, PARM, NAME )
C     Test double for mis/mesage.f.
      INTEGER NO, PARM, NAME(2)
      WRITE(6,900) NO
  900 FORMAT('  MESAGE ',I4)
      RETURN
      END
