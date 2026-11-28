      PROGRAM DSMSG1DR
C     Fixed-input driver for DSMSG1.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSMSG1 ( mds/dsmsg1.f ) has one dummy argument, BLOCK(15), and
C     dumps the four PAK/UNPAK common blocks plus the string control
C     block to IWR.  Every value it prints is seeded below, so the
C     golden pins the exact FORMAT(10(5(1X,Z8),/)) layout: five values
C     per line, one leading blank per value, upper-case blank-padded
C     hexadecimal.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -o /tmp/dsmsg1_drv parity/drivers/dsmsg1.f \
C         vendor/nastran95/mds/dsmsg1.f
      COMMON / ZBLPKX / A1(4), IROW1
      COMMON / ZNTPKX / A2(4), IROW2, IEOL2, IEOR2
      COMMON / PACKX  / ITIN3, ITOUT3, IROW3, NROW3, INCR3
      COMMON / UNPAKX / ITOUT4, IROW4, NROW4, INCR4
      COMMON / SYSTEM / NONE, IWR
      INTEGER BLOCK(15)
      INTEGER I
      EXTERNAL DSMSG1
C
C     ---- fixed input ---------------------------------------------------
      IWR = 6
      NONE = 0
C     BLOCK: 15 distinct words, including a negative and a large value.
      DO 5 I = 1, 15
         BLOCK( I ) = I * 17 - 100
    5 CONTINUE
      BLOCK( 15 ) = -1
C     /ZBLPKX/: four REAL words plus IROW1.  The bit patterns are the
C     ones the golden records, so they are chosen to be exact.
      A1( 1 ) = 1.0
      A1( 2 ) = -2.0
      A1( 3 ) = 0.5
      A1( 4 ) = 0.0
      IROW1   = 7
C     /ZNTPKX/: four REAL words plus three integers.
      A2( 1 ) = 3.0
      A2( 2 ) = 0.0
      A2( 3 ) = -0.25
      A2( 4 ) = 1024.0
      IROW2   = 11
      IEOL2   = 1
      IEOR2   = 0
C     /PACKX/ and /UNPAKX/: five and four integers.
      ITIN3  = 1
      ITOUT3 = 2
      IROW3  = 3
      NROW3  = 4
      INCR3  = 5
      ITOUT4 = 6
      IROW4  = 7
      NROW4  = 8
      INCR4  = 9
C
C     ---- call under test -----------------------------------------------
      CALL DSMSG1( BLOCK )
      STOP
      END
