      PROGRAM ENDPUTDR
C     Fixed-input driver for ENDPUT.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     ENDPUT ( mds/endput.f ) closes off the string described by BLOCK(15)
C     and then updates the dataset control block:
C
C       LIM = NBUFF - BLOCK(3)*2
C       NAME = BLOCK(1) ; CALL DSGEFL
C       BLOCK(7) > 0  -> write the IDSSH string header, advance INDCBP
C                        by BLOCK(7)*BLOCK(11)+2, and (BLOCK(3) .NE. 0)
C                        write the IDSST trailer
C       BLOCK(8) = 1  -> write the IDSCT control word and the IDSSB
C                        back-pointer at IBASE(INDCLR)
C       BLOCK(6) = BLOCK(7) -> close the string (IDSEB, or the
C                        IDSSB/IDSRT/IDSEB triple) and CALL DSWRNB
C       always        -> FCB(16,IFILEX) += 1, FCB(17,IFILEX) += BLOCK(7),
C                        CALL DSSDCB
C
C     DSSDCB is a real module and is linked from the pinned baseline.
C     DSGEFL, DSMSG1, DSMSG and DSWRNB are separate modules and are
C     stubbed below as separate program units, exactly as the Rust port
C     models them with the EndputCalls trait.  The DSWRNB stub carries the
C     verbatim body of mds/dswrnb.f; DBMMGR (which it calls) is stubbed
C     with the observable effect of its "7000" tail, INDBAS =
C     FCB(2,IFILEX), which is the only state DSWRNB reads back.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/endput_drv parity/drivers/endput.f \
C         vendor/nastran95/mds/endput.f \
C         vendor/nastran95/mds/dssdcb.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER BLOCK( 15 )
      INTEGER K, J, CASE, NMSG, MSG( 8 ), NMSG1, MSG1B( 15 )
      COMMON / DRVMSG / MSG, NMSG
      COMMON / DRVM1  / MSG1B, NMSG1
      EXTERNAL ENDPUT
C
C     ---- DSIODD defaults for the state ENDPUT reads -------------------
      MASKH1 = 'FFFF0000'X
      MASKH2 = '0000FFFF'X
      MASKE1 = 'FF000000'X
      MASKE2 = '00FF0000'X
      MASKE3 = '0000FF00'X
      MASKE4 = '000000FF'X
      MASKQ1 = MASKE1
      MASKQ2 = MASKE2
      MASKQ3 = MASKE3
      MASKQ4 = MASKE4
      MULQ1  = 2**24
      MULQ2  = 2**16
      MULQ3  = 2**8
      IDSX   = '00EE0000'X
      IDSP   = '000E0000'X
      IDSC   = '000C0000'X
      IDSRH  = '11000000'X
      IDSRT  = '77000000'X
      IDSSB  = '22000000'X
      IDSSE  = '7F000000'X
      IDSCH  = '3B000000'X
      IDSCT  = '3F000000'X
      IDSSH  = '4B000000'X
      IDSST  = '4F000000'X
      IDSSD  = 'DD000000'X
      IDSEB  = 'EB000000'X
      IDSEF  = 'EF000000'X
      NWRDEL( 1 ) = 1
      NWRDEL( 2 ) = 2
      NWRDEL( 3 ) = 2
      NWRDEL( 4 ) = 4
C
C     ---- seven cases, one per branch ----------------------------------
C
C     CASE 1: BLOCK(7)=0, BLOCK(8)=0, BLOCK(6)=BLOCK(7) -> label 30
C             (IFLG = BLOCK(9) = IDSC, so IFLG becomes IDSP and
C             BLOCK(9) is overwritten with IDSX), then DSWRNB.
C     CASE 2: BLOCK(7)=3, BLOCK(6)=3, BLOCK(8)=1 -> full header path,
C             IDSCT written, then IBASE(INDCBP) = IDSEB, DSWRNB.
C     CASE 3: BLOCK(7)=3, BLOCK(6)=5 -> BLOCK(6) .GE. BLOCK(7), so no
C             diagnostic; the BLOCK(6) .NE. BLOCK(7) exit to label 50
C             (no DSWRNB).
C     CASE 4: BLOCK(7)=3, BLOCK(6)=2 -> DSMSG1 + DSMSG(109), label 50.
C     CASE 5: BLOCK(3)=0 with BLOCK(7)>0 -> the IDSST trailer is skipped.
C     CASE 6: BLOCK(9)=IDSX at label 30 -> IFLG stays IDSX.
C     CASE 7: INDCBP-INDBAS > LIM -> DSMSG(108).
C
      DO 100 CASE = 1, 7
         NMSG  = 0
         NMSG1 = 0
         DO 7 J = 1, 8
            MSG( J ) = 0
    7    CONTINUE
         DO 8 J = 1, 15
            MSG1B( J ) = 0
    8    CONTINUE
         DO 9 J = 1, 15
            BLOCK( J ) = 0
    9    CONTINUE
         DO 10 J = 1, 700000
            IBASE( J ) = 0
   10    CONTINUE
         DO 11 K = 1, 89
            DO 111 J = 1, 17
               FCB( J, K ) = 0
  111       CONTINUE
   11    CONTINUE
C
C        ---- per-case state --------------------------------------------
         INDBAS = 100
         INDCLR = 110
         INDCBP = 120
         NBLOCK = 7
         IFILEX = 1
         NBUFF  = 200
         FCB( 2,1 ) = 100
         FCB( 4,1 ) = 7
         FCB( 16,1 ) = 40
         FCB( 17,1 ) = 400
C
         BLOCK( 1 )  = 200
         BLOCK( 2 )  = 1
         BLOCK( 3 )  = 2
         BLOCK( 4 )  = 5
         BLOCK( 6 )  = 0
         BLOCK( 7 )  = 0
         BLOCK( 8 )  = 0
         BLOCK( 9 )  = '000C0000'X
         BLOCK( 11 ) = 2
         BLOCK( 12 ) = 9
C
         IF ( CASE .EQ. 2 ) BLOCK( 6 ) = 3
         IF ( CASE .EQ. 2 ) BLOCK( 7 ) = 3
         IF ( CASE .EQ. 2 ) BLOCK( 8 ) = 1
         IF ( CASE .EQ. 3 ) BLOCK( 6 ) = 5
         IF ( CASE .EQ. 3 ) BLOCK( 7 ) = 3
         IF ( CASE .EQ. 4 ) BLOCK( 6 ) = 2
         IF ( CASE .EQ. 4 ) BLOCK( 7 ) = 3
         IF ( CASE .EQ. 5 ) BLOCK( 3 ) = 0
         IF ( CASE .EQ. 5 ) BLOCK( 6 ) = 3
         IF ( CASE .EQ. 5 ) BLOCK( 7 ) = 3
         IF ( CASE .EQ. 6 ) BLOCK( 6 ) = 3
         IF ( CASE .EQ. 6 ) BLOCK( 7 ) = 3
         IF ( CASE .EQ. 6 ) BLOCK( 9 ) = '00EE0000'X
         IF ( CASE .EQ. 7 ) BLOCK( 6 ) = 3
         IF ( CASE .EQ. 7 ) BLOCK( 7 ) = 3
         IF ( CASE .EQ. 7 ) NBUFF = 30
C
         WRITE(6,900) CASE, BLOCK( 6 ), BLOCK( 7 ), BLOCK( 8 ),
     *                BLOCK( 9 ), NBUFF
         CALL ENDPUT( BLOCK )
         WRITE(6,901) INDBAS, INDCLR, INDCBP, NBLOCK, IFILEX,
     *                FCB( 16,1 ), FCB( 17,1 )
         WRITE(6,902) BLOCK( 9 ), NMSG, ( MSG( J ), J = 1, NMSG )
         WRITE(6,903) NMSG1, ( MSG1B( J ), J = 1, 15 )
         WRITE(6,904) ( IBASE( J ), J = 100, 130 )
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,3I6,1X,Z8.8,1X,I6)
  901 FORMAT('OUT ',7I8)
  902 FORMAT('MSG ',Z8.8,1X,I2,1X,8I6)
  903 FORMAT('M1  ',I2,1X,15I8)
  904 FORMAT('IB  ',31(1X,Z8.8))
      END
C
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      IFILEX = 1
      RETURN
      END
C
      SUBROUTINE DSMSG ( IFLAG )
      INCLUDE 'DSIOF.COM'
      INTEGER MSG( 8 ), NMSG
      COMMON / DRVMSG / MSG, NMSG
      NMSG = NMSG + 1
      IF ( NMSG .LE. 8 ) MSG( NMSG ) = IFLAG
      RETURN
      END
C
      SUBROUTINE DSMSG1 ( BLOCK )
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 ), MSG1B( 15 ), NMSG1
      COMMON / DRVM1  / MSG1B, NMSG1
      INTEGER J
      NMSG1 = NMSG1 + 1
      DO 10 J = 1, 15
         MSG1B( J ) = BLOCK( J )
   10 CONTINUE
      RETURN
      END
C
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
C
C     ---- stub for DBMMGR -----------------------------------------------
C     Performs the real DBMMGR "7000" tail, INDBAS = FCB(2,IFILEX),
C     which is the only state DSWRNB reads back.
      SUBROUTINE DBMMGR ( OPCODE )
      INCLUDE 'DSIOF.COM'
      INTEGER OPCODE
      INDBAS = FCB( 2, IFILEX )
      RETURN
      END
