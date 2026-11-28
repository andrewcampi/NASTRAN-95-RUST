      PROGRAM DSUPKCDR
C     Fixed-input driver for DSUPKC.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSUPKC ( mds/dsupkc.f ) converts a packed word between the four
C     data base word types:
C        1 = real*4      2 = real*8      3 = complex*8   4 = complex*16
C     An ITOUT above 64 means "same type, negated".
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/dsupkc_drv \
C         parity/drivers/dsupkc.f vendor/nastran95/mds/dsupkc.f
      REAL               A(4), B(4)
      INTEGER            ITIN, ITOUT, K, J
      DOUBLE PRECISION   AD( 2 )
      EQUIVALENCE        ( AD( 1 ), A( 1 ) )
      INTEGER            ITINS(20), ITOUTS(20)
      DATA ITINS  / 1, 1, 1, 1, 2, 2, 2, 2, 3, 3,
     &              3, 3, 4, 4, 4, 4, 1, 2, 3, 4 /
      DATA ITOUTS / 1, 2, 3, 4, 1, 2, 3, 4, 1, 2,
     &              3, 4, 1, 2, 3, 4, 65, 66, 67, 68 /
C
      DO 300 J = 1, 2
C        ---- group 1: A laid out as four REAL*4 words -------------------
C        ---- group 2: A laid out as two  DOUBLE PRECISION words ---------
         IF ( J .EQ. 1 ) THEN
            A( 1 ) = 1.5
            A( 2 ) = 2.5
            A( 3 ) = 3.5
            A( 4 ) = 4.5
         ELSE
            AD( 1 ) = 1.5D0
            AD( 2 ) = 2.5D0
         END IF
C
         DO 200 K = 1, 20
            ITIN  = ITINS( K )
            ITOUT = ITOUTS( K )
            DO 10 I = 1, 4
               B( I ) = 0.0
   10       CONTINUE
            WRITE(6,900) J, K, ITIN, ITOUT
            CALL DSUPKC( ITIN, ITOUT, A, B )
            WRITE(6,901) ( A( I ), I = 1, 4 )
            WRITE(6,902) ( B( I ), I = 1, 4 )
  200    CONTINUE
  300 CONTINUE
      STOP
  900 FORMAT('GROUP ',I1,' CASE ',I2,' ITIN=',I2,' ITOUT=',I3)
  901 FORMAT('  A=',4(1X,Z8.8))
  902 FORMAT('  B=',4(1X,Z8.8))
      END
