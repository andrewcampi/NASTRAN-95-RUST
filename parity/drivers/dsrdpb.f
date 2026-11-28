      PROGRAM DSRDPBDR
C     Fixed-input driver for DSRDPB.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSRDPB ( mds/dsrdpb.f ) has no dummy arguments:
C
C       NBLOCK = NBLOCK - 1
C       CALL DBMMGR( 6 )
C       INDCLR = IBASE( INDBAS+4 ) + INDBAS - 1
C       INDCBP = INDCLR
C       IBLK   = IBASE( INDBAS+3 )
C       IF ( IBLK .EQ. NBLOCK ) GO TO 10
C       CALL DSMSG( 102 )
C  10   RETURN
C
C     DBMMGR and DSMSG are the only external calls.  Both are stubbed
C     below as separate program units so the linker resolves the
C     external references from dsrdpb.f to them:
C
C       DBMMGR  records the opcode and performs the real routine's
C               "7000" tail, INDBAS = FCB(2,IFILEX).
C       DSMSG   records the message number it was handed.
C
C     Three cases: IBLK equal to the decremented NBLOCK (no message),
C     IBLK different (message 102), and a DBMMGR that moves INDBAS so
C     the IBASE reads land in the new buffer.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dsrdpb_drv parity/drivers/dsrdpb.f \
C         vendor/nastran95/mds/dsrdpb.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER I, J, K
      INTEGER NEWBAS( 3 ), BLK( 3 )
      INTEGER OPSEEN, MSGSEEN
      COMMON / DRVOP / OPSEEN, MSGSEEN
      EXTERNAL DSRDPB
C
C     ---- fixed input ---------------------------------------------------
      DO 5 J = 1, 700000
         IBASE( J ) = 0
    5 CONTINUE
C     Sentinels at the words DSRDPB must not touch.
      IBASE( 13 ) = '11111111'X
      IBASE( 15 ) = '22222222'X
      IBASE( 22 ) = '33333333'X
      IBASE( 24 ) = '44444444'X
      IFILEX = 1
C
C     ---- three calls under test ----------------------------------------
C     NBLOCK starts at 5 and is decremented to 4, so IBLK must be 4 to
C     match.  IBASE(INDBAS+4) is the used length and IBASE(INDBAS+3) the
C     block number stored by DSWRNB.
      NEWBAS( 1 ) = 10
      BLK( 1 )    = 4
      NEWBAS( 2 ) = 10
      BLK( 2 )    = 9
      NEWBAS( 3 ) = 20
      BLK( 3 )    = 4
      DO 20 K = 1, 3
         INDBAS = 10
         INDCLR = -999
         INDCBP = -999
         NBLOCK = 5
         FCB( 2,1 ) = NEWBAS( K )
         IBASE( 14 ) = 6
         IBASE( 13 ) = BLK( K )
         IBASE( 24 ) = 6
         IBASE( 23 ) = BLK( K )
         OPSEEN  = -999
         MSGSEEN = -999
         CALL DSRDPB
         WRITE(6,900) K, OPSEEN, MSGSEEN, INDBAS, NBLOCK, INDCLR, INDCBP
         WRITE(6,901) IBASE( 13 ), IBASE( 14 ), IBASE( 23 ), IBASE( 24 )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' OP=',I3,' MSG=',I5,' INDBAS=',I4,' NBLOCK=',I4,
     *       ' INDCLR=',I4,' INDCBP=',I4)
  901 FORMAT('HDR ',4(1X,Z8.8))
      END
C
C     ---- stub for DBMMGR -----------------------------------------------
      SUBROUTINE DBMMGR ( OPCODE )
      INCLUDE 'DSIOF.COM'
      INTEGER OPCODE, OPSEEN, MSGSEEN
      COMMON / DRVOP / OPSEEN, MSGSEEN
      OPSEEN = OPCODE
      INDBAS = FCB( 2, IFILEX )
      RETURN
      END
C
C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER IFLAG, OPSEEN, MSGSEEN
      COMMON / DRVOP / OPSEEN, MSGSEEN
      MSGSEEN = IFLAG
      RETURN
      END
