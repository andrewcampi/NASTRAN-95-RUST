      PROGRAM DSGNRDDR
C     Fixed-input driver for DSGNRD ( mds/dsgnrd.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSGNRD ( mds/dsgnrd.f ) has no dummy arguments:
C
C       SUBROUTINE DSGNRD
C       INCLUDE 'XNSTRN.COM'
C       INCLUDE 'DSIOF.COM'
C       INCLUDE 'GINOX.COM'
C       CHARACTER*4     CBUFF(2)
C       EQUIVALENCE     (CBUFF,IBASE)
C       IDSN   =  MDSFCB( 2, IFILEX )
C       IDSNR  = IDSN
C    10 ISTRB  = FCB( 5, IDSNR )
C       IF ( NBLOCK .GE. ISTRB ) GO TO 20
C       IDSNR  = MDSFCB( 3, IDSNR ) / MULQ2
C       GO TO 30
C    20 IEND   = FCB( 6, IDSNR )
C       IF ( NBLOCK .LE. IEND ) GO TO 40
C       IDSNR  = IAND( MDSFCB( 3, IDSNR  ), MASKH2 )
C    30 IF ( IDSNR .GE. 1 .AND. IDSNR .LE. MAXDSN ) GO TO 10
C       CALL DSMSG( 121 )
C    40 IF ( IDSN .EQ. IDSNR ) GO TO 50
C       CALL DSCLOS( IDSN )
C       MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
C       IDSN   = IDSNR
C       MDSFCB( 1, IDSN )   = IOR ( MDSFCB( 1,IDSN ), MASKH2 )
C       MDSFCB( 2, IFILEX ) = IDSN
C       ISAVE = IOP
C       IOP = 0
C       CALL DSOPEN( MDSNAM(IDSN), IDSN, IOP )
C       IOP = ISAVE
C       CBUFF( INDBAS ) = MDSNAM( IDSN )
C    50 IOBLK  = NBLOCK - ISTRB + 1
C       CALL DSREAD( IDSN, IBASE(INDBAS+3), NBUFF, IOBLK )
C       RETURN
C       END
C
C     Quirks the golden pins:
C
C       * `CBUFF( INDBAS ) = MDSNAM( IDSN )` sits *inside* the dataset
C         switch, so a read that stays on the current dataset leaves the
C         buffer header alone.
C       * `ISTRB` is set at label 10 and read at label 50, so it is the
C         first block of the dataset the walk *landed* on.
C       * `MDSFCB( 3, IDSNR ) / MULQ2` walks backwards, `IAND( ..., MASKH2 )`
C         walks forwards.
C       * The `DSMSG( 121 )` guard leaves `IDSNR` outside `1..MAXDSN`, and
C         label 40 then subscripts `MDSFCB( 1, IDSNR )` with it. That is an
C         out-of-bounds reference in the oracle, so the driver does not
C         exercise it.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsgnrd_drv \
C         parity/drivers/dsgnrd.f vendor/nastran95/mds/dsgnrd.f
      INCLUDE 'XNSTRN.COM'
      INCLUDE 'DSIOF.COM'
      INCLUDE 'GINOX.COM'
      INTEGER SYSBUF, IWR
      COMMON / SYSTEM / SYSBUF, IWR
      CHARACTER*4     CBUFF(2)
      EQUIVALENCE     (CBUFF,IBASE)
      INTEGER K, I, NBLK(5)
      CHARACTER*80 NAMTMP
      EXTERNAL DSGNRD
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      SYSBUF = 0
      NUMREA = 0
      NUMWRI = 0
      NUMOPN = 0
      NUMCLS = 0
      MULQ2  = 65536
      MASKH1 = -65536
      MASKH2 = 65535
      MAXDSN = MAXFCB
      NBUFF  = 125
      INDBAS = 1
      IFILEX = 1
C     NB: NAME is a /DBM/ word, so the scratch string is NAMTMP.
      DO 5 I = 1, MAXFCB
         WRITE ( NAMTMP, 950 ) I
         MDSNAM( I ) = NAMTMP
    5 CONTINUE
C
C     Three datasets: 1 owns blocks 1..10, 2 owns 11..20, 3 owns 21..30.
      DO 6 I = 1, 3
         FCB( 5, I ) = 10 * ( I - 1 ) + 1
         FCB( 6, I ) = 10 * I
    6 CONTINUE
C     MDSFCB(3,n) packs the next dataset in the low half and the previous
C     dataset times MULQ2 in the high half.
      MDSFCB( 3, 1 ) = 2
      MDSFCB( 3, 2 ) = MULQ2 + 3
      MDSFCB( 3, 3 ) = 2 * MULQ2
C     Start on dataset 1.
      MDSFCB( 2, IFILEX ) = 1
      IDSN = 1
C     Seed the buffer header so the "no switch leaves it alone" property
C     is pinned to a known value rather than to uninitialized memory.
      CBUFF( INDBAS ) = 'ZZZZ'
C
      NBLK( 1 ) = 5
      NBLK( 2 ) = 15
      NBLK( 3 ) = 25
      NBLK( 4 ) = 3
      NBLK( 5 ) = 7
C
      DO 20 K = 1, 5
         NBLOCK = NBLK( K )
         IOBLK  = -777
         CALL DSGNRD
         WRITE(6,900) K, NBLOCK, IDSN, IOBLK, CBUFF( INDBAS )
   20 CONTINUE
C
      STOP
  900 FORMAT('CASE ',I1,' NBLOCK=',I3,' IDSN=',I2,' IOBLK=',I4,
     1       ' HDR=',A4)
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
      SUBROUTINE DSCLOS ( IUNIT )
C     Test double for mds/dsclos.f.
      INTEGER IUNIT
      WRITE(6,900) IUNIT
  900 FORMAT('  DSCLOS ',I4)
      RETURN
      END
C
      SUBROUTINE DSOPEN ( DSNAME, IUNIT, IOP )
C     Test double for mds/dsopen.f.
      CHARACTER*80 DSNAME
      INTEGER IUNIT, IOP
      WRITE(6,900) DSNAME(1:10), IUNIT, IOP
  900 FORMAT('  DSOPEN ',A10,I4,I4)
      RETURN
      END
C
      SUBROUTINE DSREAD ( IUNIT, BUFF, LEN, IREC )
C     Test double for mds/dsread.f.
      INTEGER IUNIT, BUFF( LEN ), LEN, IREC
      WRITE(6,900) IUNIT, LEN, IREC
  900 FORMAT('  DSREAD ',I4,I6,I6)
      RETURN
      END
