      PROGRAM DSHXDDDR
C     Fixed-input driver for DSHXDD.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSHXDD ( II, IARR, LEN ) copies IARR(1..LEN) into the /DSBUFF/
C     common block and dumps it:
C
C       DO 10 K = 1, LEN
C 10    IIBUFF(K) = IARR(K)
C       WRITE ( 6, 901 ) II,(IIBUFF(I),I=1,LEN )
C 901   FORMAT(I5,200(8(1X,Z8),/))
C
C     The I5 label is written on the same record as the first group of
C     eight hex words, so the first line is "   II" followed by eight
C     (1X,Z8) fields.  A group that is completed exactly leaves an empty
C     pending record, which gfortran flushes as a blank line.
C
C     IIBUFF is pre-seeded with the sentinel -12345 so the golden proves
C     the copy really went through the common block: the words past LEN
C     are printed after the call and must still hold the sentinel.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -o /tmp/dshxdd_drv \
C         parity/drivers/dshxdd.f vendor/nastran95/mds/dshxdd.f
      INTEGER IARR( 10000 )
      INTEGER IIBUFF( 2048 )
      COMMON / DSBUFF / IIBUFF
      INTEGER I, J, LEN, II
      INTEGER LENS( 4 )
      INTEGER IIS( 4 )
      EXTERNAL DSHXDD
C
C     ---- fixed input --------------------------------------------------
      DO 5 I = 1, 10000
         IARR( I ) = 0
    5 CONTINUE
      IARR(  1 ) = '00000000'X
      IARR(  2 ) = '00000001'X
      IARR(  3 ) = '7FFFFFFF'X
      IARR(  4 ) = '80000000'X
      IARR(  5 ) = 'FFFFFFFF'X
      IARR(  6 ) = '1234ABCD'X
      IARR(  7 ) = 'DEADBEEF'X
      IARR(  8 ) = '0000FFFF'X
      IARR(  9 ) = 'FFFF0000'X
      IARR( 10 ) = '00FF00FF'X
      IARR( 11 ) = 'FF00FF00'X
      IARR( 12 ) = '01020304'X
      IARR( 13 ) = 'A5A5A5A5'X
      IARR( 14 ) = '5A5A5A5A'X
      IARR( 15 ) = '0000000A'X
      IARR( 16 ) = '000000FF'X
      IARR( 17 ) = '00000100'X
      IARR( 18 ) = '00001000'X
      IARR( 19 ) = '00010000'X
      IARR( 20 ) = '00100000'X
C
C     ---- four calls under test ----------------------------------------
C     LEN = 20 is two full groups plus a partial third; LEN = 8 ends on a
C     group boundary (blank line); LEN = 1 is a single word; LEN = 0 is
C     the empty list, which still writes the I5 label.
      LENS( 1 ) = 20
      LENS( 2 ) = 8
      LENS( 3 ) = 1
      LENS( 4 ) = 0
      IIS( 1 ) = 7
      IIS( 2 ) = -42
      IIS( 3 ) = 123456
      IIS( 4 ) = 0
      DO 20 J = 1, 4
         LEN = LENS( J )
         II  = IIS( J )
C
C        RESET IIBUFF TO THE FIXED SENTINEL STATE
C
         DO 10 I = 1, 2048
            IIBUFF( I ) = -12345
   10    CONTINUE
         WRITE(6,900) J, II, LEN
         CALL DSHXDD( II, IARR, LEN )
C
C        THE WORDS PAST LEN MUST STILL HOLD THE SENTINEL
C
         WRITE(6,901) IIBUFF( LEN+1 ), IIBUFF( LEN+2 )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' II=',I7,' LEN=',I3)
  901 FORMAT('TAIL',2I8)
      END
