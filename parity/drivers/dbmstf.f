      PROGRAM DBMSTFDR
C     Fixed-input driver for DBMSTF.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMSTF ( mds/dbmstf.f ) has no dummy arguments; it prints the
C     in-memory data base / disk I/O statistics report:
C
C       IBLKSZ = ISYSBF - 4
C       IF ( MAXBLK .NE. 0 )  PERC1 = MAXBLK*1.0 / MAXALC
C       IPERC1 = PERC1 * 100.
C       IMEMNU = ( MAXALC - MAXBLK ) * LENALC
C       WRITE( LOUT, 901 ) LENOPC, IDBLEN, MAXBLK, MAXALC, IPERC1,
C      &                   MAXDSK, IBLKSZ, NUMOPN, NUMCLS, NUMWRI, NUMREA
C       IF ( IDBDIR .NE. 0 ) WRITE( LOUT, 902 ) IMEMNU
C
C     PERC1 is a local (it is not in /DSIO/), so it is only defined when
C     MAXBLK is non-zero.  Every case below uses MAXBLK .NE. 0 so the
C     report never prints an uninitialized value.
C
C     Three cases:
C
C       CASE 1: IDBDIR .NE. 0 -> both the 901 and the 902 record
C       CASE 2: IDBDIR .EQ. 0 -> only the 901 record
C       CASE 3: IDBDIR .NE. 0, different numbers, MAXBLK = MAXALC
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dbmstf_drv parity/drivers/dbmstf.f \
C         vendor/nastran95/mds/dbmstf.f
C
      INCLUDE 'DSIOF.COM'
      COMMON / SYSTEM / ISYSBF, IWR
      COMMON / LOGOUT / LOUT
      INTEGER CASE, K
      INTEGER ALENOP(3), AIDBLN(3), AMXBLK(3), AMXALC(3), AMXDSK(3)
      INTEGER ANUMOP(3), ANUMCL(3), ANUMWR(3), ANUMRE(3), AIDBDR(3)
      INTEGER ALENAL(3)
C
      LOUT = 6
      ISYSBF = 1000
      IWR = 6
C
      ALENOP( 1 ) = 500
      AIDBLN( 1 ) = 12
      AMXBLK( 1 ) = 3
      AMXALC( 1 ) = 8
      AMXDSK( 1 ) = 40
      ANUMOP( 1 ) = 2
      ANUMCL( 1 ) = 1
      ANUMWR( 1 ) = 17
      ANUMRE( 1 ) = 23
      AIDBDR( 1 ) = 1
      ALENAL( 1 ) = 100
C
      ALENOP( 2 ) = 0
      AIDBLN( 2 ) = 0
      AMXBLK( 2 ) = 1
      AMXALC( 2 ) = 1
      AMXDSK( 2 ) = 0
      ANUMOP( 2 ) = 0
      ANUMCL( 2 ) = 0
      ANUMWR( 2 ) = 0
      ANUMRE( 2 ) = 0
      AIDBDR( 2 ) = 0
      ALENAL( 2 ) = 0
C
      ALENOP( 3 ) = 123456
      AIDBLN( 3 ) = 7
      AMXBLK( 3 ) = 5
      AMXALC( 3 ) = 5
      AMXDSK( 3 ) = 999
      ANUMOP( 3 ) = 11
      ANUMCL( 3 ) = 10
      ANUMWR( 3 ) = 1234
      ANUMRE( 3 ) = 4321
      AIDBDR( 3 ) = 2
      ALENAL( 3 ) = 64
C
      DO 100 CASE = 1, 3
         LENOPC = ALENOP( CASE )
         IDBLEN = AIDBLN( CASE )
         MAXBLK = AMXBLK( CASE )
         MAXALC = AMXALC( CASE )
         MAXDSK = AMXDSK( CASE )
         NUMOPN = ANUMOP( CASE )
         NUMCLS = ANUMCL( CASE )
         NUMWRI = ANUMWR( CASE )
         NUMREA = ANUMRE( CASE )
         IDBDIR = AIDBDR( CASE )
         LENALC = ALENAL( CASE )
         WRITE(6,900) CASE
         CALL DBMSTF
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2)
      END
