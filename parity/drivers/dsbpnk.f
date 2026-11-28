      PROGRAM DSBPNKDR
C     Fixed-input driver for DSBPNK.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSBPNK ( BLOCK, MCB ) ( mds/dsbpnk.f ):
C
C       IF ( BLOCK( 1 ) .EQ. NAME ) GO TO 10
C       CALL DSMSG1( BLOCK )
C       CALL DSMSG( 120 )
C  10   CONTINUE
C       IF ( MCB( 2 ) .EQ. 0 ) MCB( 7 ) = MCBMAS
C       MCB( 2 ) = MCB( 2 ) + 1
C       NUM      = BLOCK( 10 )
C       IF ( MCB( 6 ) .GT. NUM ) GO TO 20
C       MCB( 6 ) = NUM
C  20   MCB( 7 ) = MCB( 7 ) + NUM
C       BLOCK( 8 ) = 1
C       CALL ENDPUT ( BLOCK )
C
C     DSMSG1, DSMSG and ENDPUT are stubbed below as separate program
C     units so the linker resolves the external references from
C     dsbpnk.f to them.  DSMSG1 records the block it was handed, DSMSG
C     records the message number, and ENDPUT records BLOCK(1) and
C     BLOCK(8) as they were at the call.
C
C     Four cases cover the two branches of the MCB(2) test and the two
C     branches of the MCB(6) test, plus the name mismatch that triggers
C     DSMSG1/DSMSG(120).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dsbpnk_drv parity/drivers/dsbpnk.f \
C         vendor/nastran95/mds/dsbpnk.f
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 ), MCB( 7 )
      INTEGER I, J, K
      INTEGER B1( 4 ), B10( 4 ), M2( 4 ), M6( 4 ), M7( 4 )
      INTEGER MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      EXTERNAL DSBPNK
C
C     ---- DSIODD default for MCBMAS -------------------------------------
      MCBMAS = '40000000'X
      NAME   = 101
C
C     ---- fixed input ---------------------------------------------------
C     B1   = BLOCK(1)   (the name the block claims)
C     B10  = BLOCK(10)  (NUM, the number of words in the block)
C     M2   = MCB(2)     (0 selects the MCBMAS reset)
C     M6   = MCB(6)     (the running maximum)
C     M7   = MCB(7)     (the running total)
      B1( 1 )  = 101
      B10( 1 ) = 7
      M2( 1 )  = 0
      M6( 1 )  = 0
      M7( 1 )  = 0
C
      B1( 2 )  = 202
      B10( 2 ) = 5
      M2( 2 )  = 3
      M6( 2 )  = 0
      M7( 2 )  = 100
C
      B1( 3 )  = 101
      B10( 3 ) = 4
      M2( 3 )  = 1
      M6( 3 )  = 9
      M7( 3 )  = 50
C
      B1( 4 )  = 101
      B10( 4 ) = 9
      M2( 4 )  = 1
      M6( 4 )  = 9
      M7( 4 )  = 50
C
C     ---- four calls under test -----------------------------------------
      DO 20 K = 1, 4
         DO 5 I = 1, 15
            BLOCK( I ) = -999
    5    CONTINUE
         DO 6 I = 1, 7
            MCB( I ) = -999
    6    CONTINUE
         BLOCK( 1 )  = B1( K )
         BLOCK( 10 ) = B10( K )
         MCB( 2 )    = M2( K )
         MCB( 6 )    = M6( K )
         MCB( 7 )    = M7( K )
         MSG1SEEN = -999
         MSGSEEN  = -999
         PUTB1    = -999
         PUTB8    = -999
         CALL DSBPNK( BLOCK, MCB )
         WRITE(6,900) K, MSG1SEEN, MSGSEEN
         WRITE(6,901) MCB( 2 ), MCB( 6 ), MCB( 7 )
         WRITE(6,902) BLOCK( 8 ), PUTB1, PUTB8
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' MSG1=',I5,' MSG=',I5)
  901 FORMAT('MCB ',3I12)
  902 FORMAT('BLK ',3I12)
      END
C
C     ---- stub for DSMSG1 -----------------------------------------------
      SUBROUTINE DSMSG1 ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      MSG1SEEN = BLOCK( 1 )
      RETURN
      END
C
C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER IFLAG, MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      MSGSEEN = IFLAG
      RETURN
      END
C
C     ---- stub for ENDPUT -----------------------------------------------
      SUBROUTINE ENDPUT ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, PUTB1, PUTB8
      PUTB1 = BLOCK( 1 )
      PUTB8 = BLOCK( 8 )
      RETURN
      END
