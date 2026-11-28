      PROGRAM DBMALBDR
C     Fixed-input driver for DBMALB.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMALB ( mds/dbmalb.f ) carves a block of LENREQ words out of the
C     /DBM/ free chain and returns its offset in INDEX (or -1).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/dbmalb_drv \
C         parity/drivers/dbmalb.f vendor/nastran95/mds/dbmalb.f
      INCLUDE 'DSIOF.COM'
C     The oracle's ZZZZZZ.COM declares MEM(10); the driver needs room for
C     the whole free chain, so it declares the same common block larger.
      COMMON / ZZZZZZ / MEM( 200 )
      INTEGER LENREQ, INDEX, I, K
      INTEGER LENS( 12 )
      DATA LENS / 6, 10, 4, 20, 5, 3, 2, 1, 100, 0, 2, 8 /
C
      DO 400 K = 1, 12
         DO 5 I = 1, 200
            MEM( I ) = 0
    5    CONTINUE
         IF ( K .EQ. 10 ) THEN
C           ---- empty free chain -------------------------------------
            IDBFRE = 0
         ELSE IF ( K .GE. 11 ) THEN
C           ---- a single free block at 1, 8 words long --------------
            IDBFRE = 1
            MEM( 1 ) = 0
            MEM( 2 ) = 0
            MEM( 3 ) = 8
         ELSE
C           ---- four free blocks: 1/10, 20/6, 40/20, 70/4 -----------
            IDBFRE = 1
            MEM(  1 ) =  0
            MEM(  2 ) = 20
            MEM(  3 ) = 10
            MEM( 20 ) =  1
            MEM( 21 ) = 40
            MEM( 22 ) =  6
            MEM( 40 ) = 20
            MEM( 41 ) = 70
            MEM( 42 ) = 20
            MEM( 70 ) = 40
            MEM( 71 ) =  0
            MEM( 72 ) =  4
         END IF
C
         LENREQ = LENS( K )
         INDEX  = -99
         WRITE(6,900) K, LENREQ, IDBFRE
         CALL DBMALB( LENREQ, INDEX )
         WRITE(6,901) INDEX, IDBFRE
         WRITE(6,902) ( MEM( I ), I = 1, 80 )
  400 CONTINUE
      STOP
  900 FORMAT('CASE ',I2,' LENREQ=',I4,' IDBFRE=',I3)
  901 FORMAT('  OUT INDEX=',I4,' IDBFRE=',I3)
  902 FORMAT('  MEM=',20I4)
      END
