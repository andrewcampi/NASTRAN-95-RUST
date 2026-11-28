      PROGRAM BLDPKNDR
C     Fixed-input driver for BLDPKN ( mds/bldpkn.f ).
C
C       SUBROUTINE BLDPKN ( FILE, BLOCK, MCB )
C       NAME = FILE
C       IF ( BLOCK( 1 ) .EQ. 0 ) GO TO 10
C       CALL DSBPNK ( BLOCK, MCB )
C       GO TO 20
C  10   CALL DSBPNK ( IBLKA, MCB )
C  20   CONTINUE
C       RETURN
C
C     BLDPKN only chooses which string control block to hand to DSBPNK:
C     the caller's BLOCK when BLOCK(1) is non-zero, otherwise the internal
C     IBLKA from COMMON /PAKBLK/.  DSBPNK is stubbed below so the driver can
C     observe which block arrived and that MCB was passed through unchanged.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).
C
C     CASE 1: BLOCK(1) = 7  -> DSBPNK sees BLOCK.
C     CASE 2: BLOCK(1) = 0  -> DSBPNK sees IBLKA.
C     CASE 3: BLOCK(1) = -3 -> DSBPNK sees BLOCK (non-zero).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/bldpkn_drv parity/drivers/bldpkn.f \
C         vendor/nastran95/mds/bldpkn.f
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'DSIOF.COM'
      INTEGER FILE, BLOCK( 15 ), MCB( 7 )
      INTEGER I, K
      INTEGER B1( 3 )
      INTEGER SEEN1, SEEN8, SEENM2, SEENM7
      COMMON / DRVOP / SEEN1, SEEN8, SEENM2, SEENM7
      EXTERNAL BLDPKN
C
C     ---- fixed input ---------------------------------------------------
C     B1 = BLOCK(1) on entry; 0 selects the internal IBLKA.
      B1( 1 ) = 7
      B1( 2 ) = 0
      B1( 3 ) = -3
C
      DO 20 K = 1, 3
         DO 5 I = 1, 15
            BLOCK( I ) = -999
            IBLKA( I ) = -777
    5    CONTINUE
         DO 6 I = 1, 7
            MCB( I ) = -999
    6    CONTINUE
         BLOCK( 1 ) = B1( K )
         BLOCK( 8 ) = 11
         IBLKA( 1 ) = 55
         IBLKA( 8 ) = 22
         MCB( 2 ) = 3
         MCB( 7 ) = 40
         SEEN1  = -999
         SEEN8  = -999
         SEENM2 = -999
         SEENM7 = -999
         FILE = 101
         CALL BLDPKN( FILE, BLOCK, MCB )
         WRITE(6,900) K, SEEN1, SEEN8, SEENM2, SEENM7
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' B1=',I5,' B8=',I5,' M2=',I5,' M7=',I5)
      END
C
C     ---- stub for DSBPNK -----------------------------------------------
      SUBROUTINE DSBPNK ( BLOCK, MCB )
      INTEGER BLOCK( 15 ), MCB( 7 )
      INTEGER SEEN1, SEEN8, SEENM2, SEENM7
      COMMON / DRVOP / SEEN1, SEEN8, SEENM2, SEENM7
      SEEN1  = BLOCK( 1 )
      SEEN8  = BLOCK( 8 )
      SEENM2 = MCB( 2 )
      SEENM7 = MCB( 7 )
      RETURN
      END
