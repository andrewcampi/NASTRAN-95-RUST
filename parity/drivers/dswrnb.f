      PROGRAM DSWRNBDR
C     Fixed-input driver for DSWRNB.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSWRNB ( mds/dswrnb.f ) has no dummy arguments:
C
C       IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
C       CALL DBMMGR( 4 )
C       NBLOCK  = FCB( 4, IFILEX )
C       INDCLR  = INDBAS + 5
C       IBASE( INDBAS+3 ) = NBLOCK
C       INDCBP  = INDCLR
C
C     DBMMGR is the only external call.  It is stubbed below with the
C     observable effect of the real OPCODE 4 (WRITE) path: the stub
C     records the opcode it was handed and then performs the same
C     "7000" tail the real DBMMGR does, INDBAS = FCB(2,IFILEX).  That
C     is exactly the state DSWRNB reads after the call, so the golden
C     pins both the opcode and the fact that INDBAS is re-read.
C
C     Two cases: one where DBMMGR moves INDBAS to a different buffer,
C     and one where FCB(2,IFILEX) already equals INDBAS.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dswrnb_drv parity/drivers/dswrnb.f \
C         vendor/nastran95/mds/dswrnb.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER I, J, K
      INTEGER NEWBAS( 2 )
      INTEGER OPSEEN
      COMMON / DRVOP / OPSEEN
      EXTERNAL DSWRNB
C
C     ---- fixed input ---------------------------------------------------
      DO 5 J = 1, 700000
         IBASE( J ) = 0
    5 CONTINUE
C     Sentinels at the words DSWRNB must not touch, so a wrong offset
C     shows up in the golden.
      IBASE( 13 ) = '11111111'X
      IBASE( 15 ) = '22222222'X
      IBASE( 22 ) = '33333333'X
      IBASE( 24 ) = '44444444'X
      IFILEX = 1
      FCB( 4,1 ) = 77
      NEWBAS( 1 ) = 20
      NEWBAS( 2 ) = 10
C
C     ---- two calls under test ------------------------------------------
      DO 20 K = 1, 2
         INDBAS = 10
         INDCLR = 15
         INDCBP = -999
         NBLOCK = -999
         FCB( 2,1 ) = NEWBAS( K )
         OPSEEN = -999
         CALL DSWRNB
         WRITE(6,900) K, OPSEEN, INDBAS, NBLOCK, INDCLR, INDCBP
         WRITE(6,901) IBASE( 14 ), IBASE( 23 )
         WRITE(6,902) IBASE( 13 ), IBASE( 15 ), IBASE( 22 ), IBASE( 24 )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' OP=',I3,' INDBAS=',I4,' NBLOCK=',I4,
     *       ' INDCLR=',I4,' INDCBP=',I4)
  901 FORMAT('WROTE',2I8)
  902 FORMAT('KEPT ',4(1X,Z8.8))
      END
C
C     ---- stub for DBMMGR -----------------------------------------------
C     Records the opcode and performs the real DBMMGR "7000" tail,
C     INDBAS = FCB(2,IFILEX), which is the only state DSWRNB reads back.
      SUBROUTINE DBMMGR ( OPCODE )
      INCLUDE 'DSIOF.COM'
      INTEGER OPCODE, OPSEEN
      COMMON / DRVOP / OPSEEN
      OPSEEN = OPCODE
      INDBAS = FCB( 2, IFILEX )
      RETURN
      END
