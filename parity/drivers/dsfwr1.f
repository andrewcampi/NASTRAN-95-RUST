      PROGRAM DSFWR1DR
C     Fixed-input driver for DSFWR1.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSFWR1 ( mds/dsfwr1.f ) has no dummy arguments:
C
C       CALL DSSKRC
C       ID     = IAND( IBASE( INDCLR-1 ), MASKQ1 )
C       IF ( ID .EQ. IDSEF ) GO TO 10
C       IRETRN = 0
C       GO TO 7000
C  10   IRETRN = 1
C  7000 RETURN
C
C     DSSKRC is the only external call.  It is stubbed below: the stub
C     records that it ran and sets INDCLR to the value the driver asks
C     for, which is exactly the state DSFWR1 then reads.  The stub is a
C     separate program unit in this file so the linker resolves the
C     external reference from dsfwr1.f to it.
C
C     MASKQ1 and IDSEF are set to the DSIODD defaults ('FF000000'X and
C     'EF000000'X).  IBASE(INDCLR-1) is seeded per case so the golden
C     pins the mask-then-compare order:
C
C       CASE 1: 'EF000000'X -> ID = IDSEF -> IRETRN = 1
C       CASE 2: 'EB000000'X -> ID = IDSEB -> IRETRN = 0
C       CASE 3: 'EF123456'X -> masked to IDSEF -> IRETRN = 1
C       CASE 4: '00EF0000'X -> masked to 0     -> IRETRN = 0
C       CASE 5: '00000000'X -> masked to 0     -> IRETRN = 0
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dsfwr1_drv parity/drivers/dsfwr1.f \
C         vendor/nastran95/mds/dsfwr1.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER I, J, K
      INTEGER SEED( 5 )
      INTEGER SKRCLR
      COMMON / DRVSKR / SKRCLR
      EXTERNAL DSFWR1
C
C     ---- DSIODD defaults for the state DSFWR1 reads --------------------
      MASKQ1 = 'FF000000'X
      IDSEF  = 'EF000000'X
C
C     ---- fixed input ---------------------------------------------------
      DO 5 J = 1, 700000
         IBASE( J ) = 0
    5 CONTINUE
C     IBASE(INDCLR) and IBASE(INDCLR+1) are seeded with distinct
C     sentinels so an off-by-one in the 1-based INDCLR-1 subscript shows.
      IBASE( 5 ) = '11111111'X
      IBASE( 6 ) = '22222222'X
      SEED( 1 ) = 'EF000000'X
      SEED( 2 ) = 'EB000000'X
      SEED( 3 ) = 'EF123456'X
      SEED( 4 ) = '00EF0000'X
      SEED( 5 ) = '00000000'X
C
C     ---- five calls under test -----------------------------------------
C     INDCLR = 5, so DSFWR1 reads IBASE(4).
      DO 20 K = 1, 5
         IBASE( 4 ) = SEED( K )
         SKRCLR = 5
         IRETRN = -999
         CALL DSFWR1
         WRITE(6,900) K, IBASE( 4 ), INDCLR, IRETRN
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,1X,Z8.8,1X,I3,1X,I3)
      END
C
C     ---- stub for DSSKRC -----------------------------------------------
C     The real DSSKRC walks the open-core buffer to find the next clear
C     word.  DSFWR1 only depends on the INDCLR it leaves behind, so the
C     stub sets INDCLR to the value the driver asks for and records that
C     it ran by bumping INDCBP.
      SUBROUTINE DSSKRC
      INCLUDE 'DSIOF.COM'
      INTEGER SKRCLR
      COMMON / DRVSKR / SKRCLR
      INDCLR = SKRCLR
      INDCBP = SKRCLR
      RETURN
      END
