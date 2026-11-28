      PROGRAM DSOPENDR
C     Fixed-input driver for DSOPEN ( mds/dsopen.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSOPEN ( mds/dsopen.f ) has three dummy arguments:
C
C       SUBROUTINE DSOPEN ( DSNAME, IUNIT, IOP )
C       CHARACTER*72      DSNAME
C       INCLUDE          'DSIOF.COM'
C       IF ( IOP .NE. 1 ) CALL DSOPFF ( DSNAME, IUNIT, ICCER )
C       IF ( IOP .EQ. 1 ) CALL DSOCFF ( DSNAME, IUNIT, ICCER )
C       NUMOPN = NUMOPN + 1
C    700  RETURN
C       END
C
C     Exactly one of DSOPFF (open an existing dataset for reading) and
C     DSOCFF (delete and recreate a dataset) runs, and NUMOPN is bumped
C     either way.  The driver distinguishes the two by seeding a record in
C     the file first: DSOPFF leaves it in place, DSOCFF wipes it.
C
C     Cases:
C
C       CASE 1: IOP=0 -> DSOPFF on a seeded file, ICCER=0, record 1 present
C       CASE 2: IOP=1 -> DSOCFF on a fresh name, ICCER=0, record 1 absent
C       CASE 3: IOP=2 -> DSOPFF (IOP .NE. 1) on the seeded file, record 1
C                        present
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsopen_drv \
C         parity/drivers/dsopen.f vendor/nastran95/mds/dsopen.f \
C         vendor/nastran95/mds/dsopff.f vendor/nastran95/mds/dsocff.f
      INCLUDE 'DSIOF.COM'
      INTEGER SYSBUF, IWR
      COMMON / SYSTEM / SYSBUF, IWR
      INTEGER MAC(3), LQRO
      COMMON / MACHIN / MAC, LQRO
      INTEGER K, IUNIT, IOP, ISTAT, IPROBE, B(125), I
      CHARACTER*72 DSNAME
      EXTERNAL DSOPEN
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      SYSBUF = 0
      MAC(1) = 0
      MAC(2) = 0
      MAC(3) = 0
      LQRO   = 50
      NBUFF  = 100
      NUMOPN = 0
      NUMCLS = 0
      NUMWRI = 0
      NUMREA = 0
      ICCER  = -777
C     NBUFF4 = 100 * ( MOD(50,100) / 10 ) = 500, so a record is 125 words.
      DO 5 I = 1, 125
         B( I ) = I
    5 CONTINUE
C
C     Seed dsopen_a.dat with one full record so DSOPFF and DSOCFF differ.
C     gfortran requires the record length to match the file's, so the seed
C     has to be a whole 500-byte record.
      OPEN ( UNIT=81, FILE='dsopen_a.dat', RECL=500, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='UNKNOWN' )
      WRITE ( 81, REC=1 ) B
      CLOSE ( UNIT=81 )
C
      DO 20 K = 1, 3
         IUNIT  = 80 + K
         IOP    = K - 1
         DSNAME = 'dsopen_a.dat'
         IF (K .EQ. 2) DSNAME = 'dsopen_b.dat'
         CALL DSOPEN ( DSNAME, IUNIT, IOP )
C        Probe record 1: present after DSOPFF, absent after DSOCFF.
         IPROBE = -1
         READ ( IUNIT, REC=1, IOSTAT=IPROBE ) B
         WRITE(6,900) K, IUNIT, IOP, ICCER, NUMOPN, IPROBE
C        Close without deleting so CASE 3 still sees the seeded record.
         CLOSE ( UNIT=IUNIT, IOSTAT=ISTAT )
   20 CONTINUE
C
C     Leave no files behind.
      OPEN ( UNIT=81, FILE='dsopen_a.dat', RECL=500, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='OLD', IOSTAT=ISTAT )
      CLOSE ( UNIT=81, STATUS='DELETE', IOSTAT=ISTAT )
      OPEN ( UNIT=82, FILE='dsopen_b.dat', RECL=500, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='OLD', IOSTAT=ISTAT )
      CLOSE ( UNIT=82, STATUS='DELETE', IOSTAT=ISTAT )
      STOP
  900 FORMAT('CASE ',I1,' UNIT=',I3,' IOP=',I1,' ICCER=',I6,
     1       ' NUMOPN=',I2,' PROBE=',I6)
      END
C
      SUBROUTINE DSMSG ( IMSG )
C     Test double for mds/dsmsg.f.  DSOPEN's callees only reach it on their
C     error arms, which the fixed input above never triggers.
      INTEGER IMSG
      RETURN
      END
C
      SUBROUTINE MESAGE ( NO, PARM, NAME )
C     Test double for mis/mesage.f.
      INTEGER NO, PARM, NAME(2)
      RETURN
      END
