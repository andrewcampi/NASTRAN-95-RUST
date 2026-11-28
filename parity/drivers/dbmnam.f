      PROGRAM DBMNAMDR
C     Fixed-input driver for DBMNAM.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMNAM ( mds/dbmnam.f ) has three dummy arguments:
C
C       IGNAME  (input )  GINO file name
C       NAME    (output)  (2A4) DMAP file name
C       IFILEX  (input )  GINO file index
C
C     and reads COMMON /XFIST/ FIST(100) and /XFIAT/ FIAT(100).  The
C     driver seeds a three-entry FIST/FIAT table and then exercises
C     every branch: a hit in the middle of the table, a hit on the
C     first and last entry, a miss, both range boundaries (100 and
C     400), and the IFILEX=22 POOL special case.
C
C     NAME is printed both as two Z8.8 words (the exact bit pattern)
C     and as text with non-printable bytes folded to '.', so the golden
C     stays pure ASCII.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -o /tmp/dbmnam_drv parity/drivers/dbmnam.f \
C         vendor/nastran95/mds/dbmnam.f
      INTEGER FIST(100), FIAT(100), NAME(2)
      COMMON / XFIST / FIST
      COMMON / XFIAT / FIAT
      CHARACTER*8 CH, TX
      EQUIVALENCE ( NAME, CH )
      INTEGER IG, IFX, K, J, IC
      INTEGER GIN(9), FIX(9)
      DATA GIN / 101, 201, 301, 150, 100, 400, 22, 22, 99 /
      DATA FIX /   1,   1,   1,   1,   1,   1,  22, 1,  1 /
      EXTERNAL DBMNAM
C
C     ---- fixed input ---------------------------------------------------
      DO 5 K = 1, 100
         FIST( K ) = 0
         FIAT( K ) = 0
    5 CONTINUE
C     Three (igname, index) pairs starting at FIST(3).
      FIST( 2 ) = 3
      FIST( 3 ) = 101
      FIST( 4 ) = 1
      FIST( 5 ) = 201
      FIST( 6 ) = 2
      FIST( 7 ) = 301
      FIST( 8 ) = 3
C     FIAT( index+2 ), FIAT( index+3 ) hold the two name words.
      FIAT( 3 ) = Z'43415345'
      FIAT( 4 ) = Z'20202020'
      FIAT( 5 ) = Z'58594344'
      FIAT( 6 ) = Z'20202020'
      FIAT( 7 ) = Z'50434442'
      FIAT( 8 ) = Z'20202020'
C
C     ---- calls under test ----------------------------------------------
      DO 20 K = 1, 9
         IG  = GIN( K )
         IFX = FIX( K )
         NAME( 1 ) = -999
         NAME( 2 ) = -999
         CH = '????????'
         CALL DBMNAM( IG, NAME, IFX )
         DO 10 J = 1, 8
            IC = ICHAR( CH( J:J ) )
            IF ( IC .LT. 32 .OR. IC .GT. 126 ) THEN
               TX( J:J ) = '.'
            ELSE
               TX( J:J ) = CH( J:J )
            END IF
   10    CONTINUE
         WRITE(6,900) K, IG, IFX, NAME( 1 ), NAME( 2 )
         WRITE(6,901) TX
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' IGNAME=',I4,' IFILEX=',I3,
     *       ' NAME=',Z8.8,1X,Z8.8)
  901 FORMAT('  TEXT=[',A8,']')
      END
