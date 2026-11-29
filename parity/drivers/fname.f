      PROGRAM FNAMEDR
C     Fixed-input driver for FNAME.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     FNAME ( mis/fname.f ) has two dummy arguments:
C
C       FILE  (input )  GINO file number
C       NAME  (output)  (2A4) BCD descriptor
C
C     and reads COMMON /XFIST/ FIST(2) and /XFIAT/ FIAT(1).  The driver
C     seeds a three-entry FIST/FIAT table and then exercises every
C     branch: a hit with a positive FIAT index, a hit with a zero index,
C     a hit with a negative index, and a miss.  It also checks that the
C     search stops at FIST(2)*2+2, so an entry parked at FIST(9) is
C     never seen.
C
C     NAME is printed both as two Z8.8 words (the exact bit pattern)
C     and as text with non-printable bytes folded to '.', so the golden
C     stays pure ASCII.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -o /tmp/fname_drv parity/drivers/fname.f \
C         vendor/nastran95/mis/fname.f
      INTEGER FIST(100), FIAT(100), NAME(2)
      COMMON / XFIST / FIST
      COMMON / XFIAT / FIAT
      CHARACTER*8 CH, TX
      EQUIVALENCE ( NAME, CH )
      INTEGER FIN(7), K, J, IC
      DATA FIN / 101, 201, 301, 150, 22, 0, 999 /
      EXTERNAL FNAME
C
C     ---- fixed input ---------------------------------------------------
      DO 5 K = 1, 100
         FIST( K ) = 0
         FIAT( K ) = 0
    5 CONTINUE
C     Three (file, index) pairs starting at FIST(3).
      FIST( 2 ) = 3
      FIST( 3 ) = 101
      FIST( 4 ) = 1
      FIST( 5 ) = 201
      FIST( 6 ) = 0
      FIST( 7 ) = 301
      FIST( 8 ) = -2
C     An entry past the loop bound: FNAME must never reach it.
      FIST( 9 ) = 999
      FIST(10 ) = 1
C     FIAT( index+2 ), FIAT( index+3 ) hold the two name words.
      FIAT( 3 ) = Z'43415345'
      FIAT( 4 ) = Z'20202020'
C
C     ---- calls under test ----------------------------------------------
      DO 20 K = 1, 7
         NAME( 1 ) = 0
         NAME( 2 ) = 0
         CALL FNAME ( FIN( K ), NAME )
         WRITE ( 6, 900 ) K, FIN( K ), NAME( 1 ), NAME( 2 )
         DO 10 J = 1, 8
            IC = ICHAR( CH(J:J) )
            IF ( IC .LT. 32 .OR. IC .GT. 126 ) CH(J:J) = '.'
   10    CONTINUE
         TX = CH
         WRITE ( 6, 910 ) TX
   20 CONTINUE
      STOP
  900 FORMAT ( 'CASE ', I1, ' FILE=', I4, ' NAME=', Z8.8, 1X, Z8.8 )
  910 FORMAT ( '  TEXT=[', A8, ']' )
      END
