      PROGRAM DSHXDPDR
C     Fixed-input driver for DSHXDP.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSHXDP ( IARR, LEN ) is a debug dump:
C
C       WRITE ( 6, 901 ) (IARR(I),I=1,LEN )
C   901 FORMAT(200(8(1X,Z8),/))
C
C     The format is an outer repeat of 200 groups; each group is eight
C     (1X,Z8) edits followed by a slash, so exactly eight words are
C     printed per line, each right-justified in eight hex columns and
C     preceded by one blank.  A trailing partial group still emits its
C     slash, so the last line is terminated.
C
C     IARR is seeded with fixed words that exercise the sign bit, the
C     all-ones word, zero, and a mix of high/low bytes, so the golden
C     pins the two's-complement Z8 rendering.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/dshxdp_drv \
C         parity/drivers/dshxdp.f vendor/nastran95/mds/dshxdp.f
      INTEGER IARR( 10000 )
      INTEGER I, J, LEN
      INTEGER LENS( 5 )
      EXTERNAL DSHXDP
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
C     ---- five calls under test ----------------------------------------
C     LEN = 20 exercises two full groups plus a partial third; LEN = 8
C     and LEN = 16 end exactly on a group boundary (the group's trailing
C     slash leaves an empty pending record, which gfortran flushes as a
C     blank line); LEN = 1 is a single word; LEN = 0 is the empty list.
      LENS( 1 ) = 20
      LENS( 2 ) = 8
      LENS( 3 ) = 1
      LENS( 4 ) = 0
      LENS( 5 ) = 16
      DO 20 J = 1, 5
         LEN = LENS( J )
         WRITE(6,900) J, LEN
         CALL DSHXDP( IARR, LEN )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' LEN=',I3)
      END
