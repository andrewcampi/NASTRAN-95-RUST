      PROGRAM DBMFDPDR
C     Fixed-input driver for DBMFDP.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMFDP ( mds/dbmfdp.f ) has no dummy arguments.  It dumps the
C     directory chain of FCB(.,IFILEX) and calls LOCFX( MEM ) to get the
C     base address of the in-memory data base.  LOCFX is not part of the
C     reference corpus, so the driver supplies it and returns a fixed
C     base of 1000 -- that keeps the printed addresses deterministic.
C
C     Two cases:
C       1  a three-block chain 1 -> 9 -> 17
C       2  FCB(9,IFILEX) = 0, the "no block allocated" path
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dbmfdp_drv parity/drivers/dbmfdp.f \
C         vendor/nastran95/mds/dbmfdp.f
      INCLUDE 'DSIOF.COM'
C     MEM is declared larger than ZZZZZZ.COM's MEM(10) so the driver
C     can lay out a three-block chain; the named common block takes
C     the largest declaration, so DBMFDP still sees MEM(1..10).
      COMMON / ZZZZZZ / MEM(40)
      COMMON / SYSTEM / ISYSBF, IWR
      INTEGER J, K
      INTEGER F9(2)
      DATA F9 / 1, 0 /
      EXTERNAL DBMFDP
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      ISYSBF = 1004
      IFILEX = 1
C
      DO 20 K = 1, 2
         DO 5 J = 1, 40
            MEM( J ) = 0
    5    CONTINUE
C        Block 1 at MEM(1..8), block 9 at MEM(9..16), block 17 at
C        MEM(17..24).  MEM(NEXT) is the previous block, MEM(NEXT+1) the
C        next block, MEM(NEXT+2) the length, MEM(NEXT+3) the in-memory
C        block number and MEM(NEXT+7) the buffer block number.
         MEM(  1 ) = 0
         MEM(  2 ) = 9
         MEM(  3 ) = 100
         MEM(  4 ) = 11
         MEM(  8 ) = 77
         MEM(  9 ) = 1
         MEM( 10 ) = 17
         MEM( 11 ) = 200
         MEM( 12 ) = 12
         MEM( 16 ) = 88
         MEM( 17 ) = 9
         MEM( 18 ) = 0
         MEM( 19 ) = 300
         MEM( 20 ) = 13
         MEM( 24 ) = 99
         DO 6 J = 1, 17
            FCB( J, 1 ) = 0
    6    CONTINUE
         FCB(  9, 1 ) = F9( K )
         FCB( 10, 1 ) = 1
         FCB( 11, 1 ) = 21
         FCB( 12, 1 ) = 3
         WRITE(6,900) K
         CALL DBMFDP
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1)
      END
C
C     ---- fixed base address for the in-memory data base ---------------
      INTEGER FUNCTION LOCFX ( MEM )
      INTEGER MEM(*)
      LOCFX = 1000
      RETURN
      END
