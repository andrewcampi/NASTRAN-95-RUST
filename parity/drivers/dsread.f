      PROGRAM DSREADDR
C     Fixed-input driver for DSREAD ( mds/dsread.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSREAD ( mds/dsread.f ) has four dummy arguments:
C
C       SUBROUTINE DSREAD ( IUNIT, BUFF, LEN, IREC )
C       INTEGER           BUFF( LEN )
C       COMMON / SYSTEM / SYSBUF, IWR
C       INCLUDE          'DSIOF.COM'
C       IF ( IREC  .LT. 0 ) GO TO 701
C       ISTAT=0
C       READ ( IUNIT, REC=IREC, ERR=702, IOSTAT=ISTAT ) BUFF
C       IF ( ISTAT .EQ. 0 ) GO TO 777
C       IOERR = ISTAT
C       CALL DSMSG  ( 101 )
C       CALL MESAGE ( -61, 0, 0 )
C   701 WRITE ( IWR, 901 ) IUNIT, IREC, MDSNAM( IUNIT )
C       ICCERR = 0
C       CALL DSMSG  ( 101 )
C       CALL MESAGE ( -61, 0, 0 )
C       GO TO 777
C   702 WRITE( IWR, 902 ) IUNIT, IREC, ISTAT, MDSNAM( IUNIT )
C       ICCERR = ISTAT
C       CALL DSMSG( 101 )
C       CALL MESAGE( -61, 0, 0 )
C       GO TO 777
C   777 CONTINUE
C       NUMREA = NUMREA + 1
C       RETURN
C       END
C
C     Quirks the golden pins:
C
C       * The 701 arm DOES have a `GO TO 777`, unlike DSWRIT's, so a bad
C         record number emits only the 901 message.
C       * The `ISTAT .NE. 0` arm has no `GO TO` before 701, so it falls
C         through and emits the 901 message as well.
C       * `MDSNAM( IUNIT )` is indexed by the unit number.
C       * `ICCERR` is a local, not a /DSIO/ word and not a dummy argument,
C         so it is unobservable and dead. The driver reports `IOERR`
C         (which is in /DSIO/) instead.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsread_drv \
C         parity/drivers/dsread.f vendor/nastran95/mds/dsread.f
      INCLUDE 'DSIOF.COM'
      INTEGER SYSBUF, IWR
      COMMON / SYSTEM / SYSBUF, IWR
      INTEGER K, I, ISTAT, IREC, LEN, BUFF(125)
      CHARACTER*80 NAMTMP
      EXTERNAL DSREAD
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      SYSBUF = 0
      NUMREA = 0
      NUMWRI = 0
      NUMOPN = 0
      NUMCLS = 0
      IOERR  = 0
C     NB: NAME is a /DBM/ word, so the scratch string is NAMTMP.
      DO 5 I = 1, MAXFCB
         WRITE ( NAMTMP, 950 ) I
         MDSNAM( I ) = NAMTMP
    5 CONTINUE
      LEN = 125
C
C     Seed a three-record direct-access file.
      OPEN ( UNIT=72, FILE='dsread.dat', RECL=500, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='UNKNOWN' )
      DO 10 I = 1, 3
         DO 8 K = 1, LEN
            BUFF( K ) = 1000 * I + K
    8    CONTINUE
         WRITE ( 72, REC=I ) BUFF
   10 CONTINUE
C
      DO 20 K = 1, 4
         IF (K .EQ. 1) IREC = 1
         IF (K .EQ. 2) IREC = 3
         IF (K .EQ. 3) IREC = -1
         IF (K .EQ. 4) IREC = 99
         DO 12 I = 1, LEN
            BUFF( I ) = -1
   12    CONTINUE
         IOERR = -777
         CALL DSREAD ( 72, BUFF, LEN, IREC )
         WRITE(6,900) K, IREC, IOERR, NUMREA, BUFF(1), BUFF(125)
   20 CONTINUE
C
      CLOSE ( UNIT=72, STATUS='DELETE', IOSTAT=ISTAT )
      STOP
  900 FORMAT('CASE ',I1,' IREC=',I3,' IOERR=',I6,' NUMREA=',I2,
     1       ' B1=',I6,' B125=',I6)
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
