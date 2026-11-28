C     parity/drivers/write.f -- fixed-input driver for mds/write.f
C
C     Exercises every branch of SUBROUTINE WRITE ( FILE, IDATA, N, EORFLG )
C     with deterministic, fixed-format output only.
C
C     Build (from the repo root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/write_drv parity/drivers/write.f \
C         vendor/nastran95/mds/write.f \
C         vendor/nastran95/mds/dssdcb.f
C
C     DSSDCB is a real module and is linked from the pinned baseline.
C     DSGEFL, DSMSG, DSWRNB and DSWRT1 are separate modules and are
C     stubbed below as separate program units, exactly as the Rust port
C     models them with the WriteCalls trait.  The DSWRNB stub carries the
C     verbatim body of mds/dswrnb.f; DBMMGR (which it calls) is stubbed
C     with the observable effect of its "7000" tail, INDBAS =
C     FCB(2,IFILEX).  The DSWRT1 stub records the call and leaves the
C     state alone, so the golden pins WRITE's own logic around the call.
C
C     Cases:
C       1  N=2, IPRVOP=1, INDCLR=INDCBP, room for both words
C       2  N=2, IPRVOP=0 -> DSMSG(7), then the same as case 1
C       3  N=2, INDCLR<>INDCBP -> IBLOCK from IBASE(INDBAS+NBUFF+2)
C       4  N=2, LWORDS<NWORDS -> DSWRT1, then straight to DSSDCB
C       5  N=0, INDCBP=INDCLR, LWORDS<=0 -> IDSEB + DSWRNB + new header
C       6  N=0, INDCBP=INDCLR, LWORDS>0 -> label 70
C       7  N=0, INDCBP<>INDCLR -> label 70
C       8  N=0, IEOR=1, INDCBP=INDCLR -> header + trailer at label 75
C       9  N=0, IEOR=1, INDCBP<>INDCLR -> trailer only
C      10  N=-1 -> DSMSG(6)
C
      PROGRAM WRVDRV
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / DDIOSV / IFLPOS( 2,80 )
      COMMON / DRVMSG / MSG( 8 ), NMSG
      COMMON / DRVRT1 / NRT1
      INTEGER  IDATA( 2 )
      INTEGER  CASE, I, J, K
      INTEGER  NW, IE, IP
      INTEGER  Z8
      CHARACTER*8 Z8C
      EQUIVALENCE ( Z8, Z8C )

      DO 950 CASE = 1, 10

C       ---- reset the /DBM/ and /ZZZZZZ/ state -------------------------
      DO 5 I = 1, 700000
         IBASE( I ) = 0
5     CONTINUE
      DO 6 I = 1, 17
         DO 6 J = 1, 89
            FCB( I, J ) = 0
6     CONTINUE
      DO 7 I = 1, 2
         DO 7 J = 1, 80
            IFLPOS( I, J ) = 0
7     CONTINUE
      DO 8 I = 1, 8
         MSG( I ) = 0
8     CONTINUE
      NMSG  = 0
      NRT1  = 0

      INDBAS = 100
      INDCLR = 110
      INDCBP = 110
      NBLOCK = 7
      IFILEX = 1
      NBUFF  = 200
      IPRVOP = 1
      IEOR   = 0
      IBLOCK = 0
      LWORDS = 0
      NWORDS = 0
      NAME   = 0
      FCB( 2, 1 ) = 100
      FCB( 3, 1 ) = 11
      FCB( 4, 1 ) = 7
      IBASE( INDBAS + NBUFF + 2 ) = 42

      IDATA( 1 ) = 1001
      IDATA( 2 ) = 1002
      NW = 2
      IE = 0
      IP = 1

      IF ( CASE .EQ. 2 ) IP = 0
      IF ( CASE .EQ. 3 ) INDCBP = 120
      IF ( CASE .EQ. 4 ) NBUFF = 12
      IF ( CASE .EQ. 5 ) NW = 0
      IF ( CASE .EQ. 5 ) NBUFF = 12
      IF ( CASE .EQ. 6 ) NW = 0
      IF ( CASE .EQ. 7 ) NW = 0
      IF ( CASE .EQ. 7 ) INDCBP = 120
      IF ( CASE .EQ. 8 ) NW = 0
      IF ( CASE .EQ. 8 ) IE = 1
      IF ( CASE .EQ. 9 ) NW = 0
      IF ( CASE .EQ. 9 ) IE = 1
      IF ( CASE .EQ. 9 ) INDCBP = 120
      IF ( CASE .EQ. 10 ) NW = -1

      IPRVOP = IP
      IEOR   = IE

      CALL WRITE( 200, IDATA, NW, IE )

      WRITE( 6, 900 ) CASE, NWORDS, IEOR, IPRVOP, INDCLR, INDCBP,
     *                INDBAS, NBUFF, NBLOCK, IBLOCK, LWORDS, NAME
      WRITE( 6, 901 ) IFLPOS( 1, 1 ), IFLPOS( 2, 1 ),
     *                FCB( 3, 1 ), FCB( 4, 1 ), NRT1
      WRITE( 6, 902 ) NMSG, ( MSG( I ), I = 1, NMSG )
      WRITE( 6, 903 ) ( IBASE( I ), I = 100, 130 )

900   FORMAT('CASE',I2,1X,11I6)
901   FORMAT('AUX ',5I6)
902   FORMAT('MSG ',I2,1X,8I6)
903   FORMAT('IB  ',31(1X,Z8.8))

950   CONTINUE
      STOP
      END

C     ---- stub for DSGEFL ------------------------------------------------
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      IFILEX = 1
      RETURN
      END

C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG( IFLAG )
      INCLUDE 'DSIOF.COM'
      COMMON / DRVMSG / MSG( 8 ), NMSG
      IF ( NMSG .LT. 8 ) THEN
         NMSG = NMSG + 1
         MSG( NMSG ) = IFLAG
      END IF
      RETURN
      END

C     ---- stub for DSWRNB -----------------------------------------------
C     Verbatim body of mds/dswrnb.f; only its DBMMGR callee is stubbed.
      SUBROUTINE DSWRNB
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
      CALL DBMMGR( 4 )
      NBLOCK  = FCB( 4, IFILEX )
      INDCLR  = INDBAS + 5
      IBASE( INDBAS+3 ) = NBLOCK
      INDCBP  = INDCLR
      RETURN
      END

C     ---- stub for DBMMGR -----------------------------------------------
      SUBROUTINE DBMMGR( IOP )
      INCLUDE 'DSIOF.COM'
      IF ( IOP .EQ. 4 ) INDBAS = FCB( 2, IFILEX )
      RETURN
      END

C     ---- stub for DSWRT1 -----------------------------------------------
C     Records the call; leaves the /DBM/ and /ZZZZZZ/ state untouched.
      SUBROUTINE DSWRT1( IDATA )
      INCLUDE 'DSIOF.COM'
      COMMON / DRVRT1 / NRT1
      INTEGER IDATA( 2 )
      NRT1 = NRT1 + 1
      RETURN
      END
