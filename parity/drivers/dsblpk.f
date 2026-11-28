      PROGRAM DSBLPKDR
C     Fixed-input driver for DSBLPK.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSBLPK ( BLOCK ) ( mds/dsblpk.f ):
C
C       BLOCK( 1 ) = NAME
C       BLOCK( 2 ) = ITYPO
C       IF ( ITRAIL .EQ. -1 ) GO TO 10
C       BLOCK( 3 ) = 0
C       GO TO 20
C  10   BLOCK( 3 ) = 1
C  20   CONTINUE
C       BLOCK( 4 ) = 0
C       BLOCK( 7 ) = 0
C       BLOCK( 8 ) = -1
C       BLOCK(10 ) = 0
C       BLOCK(12 ) = BLOCK( 12 )  + 1
C       BLOCK(13 ) = ITYPI
C       CALL PUTSTR( BLOCK )
C       IFLAG =  FCB( 8, IFILEX )
C       IF ( IFLAG .NE. 0 ) GO TO 700
C       BLOCK( 12 ) = 1
C       FCB( 8, IFILEX ) = 1
C       IBASE( INDCLR + 2 ) = 1
C       GO TO 700
C  700  RETURN
C
C     PUTSTR is stubbed below as a separate program unit so the linker
C     resolves the external reference from dsblpk.f to it.  The stub
C     records the whole BLOCK it was handed, which is the only way to
C     see the state at the call (BLOCK(12) has already been bumped).
C
C     Three cases: ITRAIL = -1 with FCB(8,IFILEX) = 0 (the full
C     initialisation path), ITRAIL = 0 with FCB(8,IFILEX) = 0, and
C     ITRAIL = -1 with FCB(8,IFILEX) = 5 (the early-out path).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dsblpk_drv parity/drivers/dsblpk.f \
C         vendor/nastran95/mds/dsblpk.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER BLOCK( 15 )
      INTEGER I, J, K
      INTEGER TRAIL( 3 ), F8( 3 )
      INTEGER PUTB( 15 )
      COMMON / DRVPUT / PUTB
      EXTERNAL DSBLPK
C
C     ---- fixed input ---------------------------------------------------
      DO 5 J = 1, 700000
         IBASE( J ) = 0
    5 CONTINUE
C     Sentinels at the words DSBLPK must not touch.
      IBASE( 11 ) = '11111111'X
      IBASE( 13 ) = '22222222'X
      IFILEX = 1
      NAME   = 101
      ITYPI  = 3
      ITYPO  = 2
      INDCLR = 10
      TRAIL( 1 ) = -1
      F8( 1 )    = 0
      TRAIL( 2 ) = 0
      F8( 2 )    = 0
      TRAIL( 3 ) = -1
      F8( 3 )    = 5
C
C     ---- three calls under test ----------------------------------------
      DO 20 K = 1, 3
         DO 6 I = 1, 15
            BLOCK( I ) = -999
            PUTB( I )  = -999
    6    CONTINUE
         BLOCK( 12 ) = 3
C        IBASE(INDCLR+2) IS RESET PER CASE SO THE EARLY-OUT PATH SHOWS
         IBASE( 12 ) = -777
         ITRAIL = TRAIL( K )
         FCB( 8,1 ) = F8( K )
         CALL DSBLPK( BLOCK )
         WRITE(6,900) K, ITRAIL, F8( K )
         WRITE(6,901) ( PUTB( I ), I = 1, 13 )
         WRITE(6,902) BLOCK( 12 ), FCB( 8,1 ), IBASE( 12 )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' ITRAIL=',I3,' FCB8=',I3)
  901 FORMAT('PUT ',13I6)
  902 FORMAT('AFT ',3I8)
      END
C
C     ---- stub for PUTSTR -----------------------------------------------
      SUBROUTINE PUTSTR ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER PUTB( 15 )
      COMMON / DRVPUT / PUTB
      INTEGER I
      DO 10 I = 1, 15
         PUTB( I ) = BLOCK( I )
   10 CONTINUE
      RETURN
      END
