      PROGRAM GETSTRDR
C     Fixed-input driver for GETSTR.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     GETSTR ( mds/getstr.f ) walks the DSIOF string-control words in
C     IBASE and unpacks the next string header into BLOCK(15):
C
C       BLOCK( 1 )  = NAME (input)
C       BLOCK( 8 )  = -1 selects the header-parse path (labels 10..40)
C       BLOCK( 4 )  = IBASE( INDCBP )        at label 130
C       BLOCK( 6 )  = IAND( IBASE( INDCBP-1 ), MASKH2 )
C       BLOCK( 5 )  = ( INDCBP-1 ) / BLOCK( 14 ) + 1
C       BLOCK( 8 )  = 1 and IRETRN = 1 on the IDSCT path (alternate return)
C
C     DSPRCL and DSSDCB are real modules and are linked from the pinned
C     baseline.  DSGEFL, DSMSG, DSRDNB, DSMSG1 and DSSKRC are separate
C     modules and are stubbed below as separate program units, exactly as
C     the Rust port models them with the GetstrCalls trait.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/getstr_drv parity/drivers/getstr.f \
C         vendor/nastran95/mds/getstr.f \
C         vendor/nastran95/mds/dsprcl.f \
C         vendor/nastran95/mds/dssdcb.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER BLOCK( 15 )
      INTEGER K, J, CASE, ALT, NTRACE, TRACE(16)
      INTEGER NMSG1, MSG1B( 15 )
      COMMON / DRVTRC / TRACE, NTRACE
      COMMON / DRVM1  / MSG1B, NMSG1
      EXTERNAL GETSTR
C
C     ---- DSIODD defaults for the state GETSTR reads -------------------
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
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
      DO 6 K = 1, 89
         DO 61 J = 1, 17
            FCB( J, K ) = 0
   61    CONTINUE
    6 CONTINUE
C
C     ---- eight cases, one per branch ----------------------------------
C
C     CASE 1: header path, IDSSB/IDSCH, ends on IDSSH -> normal return.
C     CASE 2: header path, IDSSB/IDSCH, ends on IDSCT -> alternate return.
C     CASE 3: BLOCK(8) = 0, IDSSD skipped, ends on IDSSH.
C     CASE 4: header path, IDSSE -> DSRDNB, then IDSSH.
C     CASE 5: header path, unknown ID -> DSMSG(112), DSRDNB, then IDSSH.
C     CASE 6: header path, IDSEB at label 10 -> DSRDNB, then IDSSB.
C     CASE 7: header path, IDSCH mismatch -> DSMSG1 + DSMSG(111).
C     CASE 8: LCW exceeded -> DSMSG(113).
C
      DO 100 CASE = 1, 8
         NTRACE = 0
         NMSG1  = 0
         DO 7 J = 1, 16
            TRACE( J ) = 0
    7    CONTINUE
         DO 8 J = 1, 15
            MSG1B( J ) = 0
    8    CONTINUE
         DO 9 J = 1, 15
            BLOCK( J ) = -999
    9    CONTINUE
         DO 10 J = 1, 700000
            IBASE( J ) = 0
   10    CONTINUE
C
C        ---- per-case IBASE layout -------------------------------------
C        INDBAS = 100, INDCLR = 200, INDCBP = 300, LCW = 50.
C        IBASE(300) = IDSSB word, IBASE(301) = IDSCH word with low byte 1.
C        IBASE(303) = the string header word.
         INDBAS = 100
         INDCLR = 200
         INDCBP = 300
         LCW    = 50
         IFILEX = 1
         IBASE( 300 ) = '22000000'X
         IBASE( 301 ) = '3B000001'X
         IBASE( 303 ) = '4B000000'X
         IBASE( 304 ) = '00001234'X
C        IBASE(INDCLR) is the word the label-10 loop reads.
         IBASE( 200 ) = '22000000'X
C
         BLOCK( 1 ) = 200
         BLOCK( 8 ) = -1
C
         IF ( CASE .EQ. 2 ) IBASE( 303 ) = '3F000000'X
         IF ( CASE .EQ. 3 ) BLOCK( 8 ) = 0
         IF ( CASE .EQ. 3 ) IBASE( 303 ) = 'DD000000'X
         IF ( CASE .EQ. 3 ) IBASE( 304 ) = '4B000000'X
         IF ( CASE .EQ. 3 ) IBASE( 305 ) = '00005678'X
         IF ( CASE .EQ. 4 ) IBASE( 303 ) = '7F000000'X
         IF ( CASE .EQ. 4 ) IBASE( 305 ) = '4B000000'X
         IF ( CASE .EQ. 4 ) IBASE( 306 ) = '0000ABCD'X
         IF ( CASE .EQ. 5 ) IBASE( 303 ) = '99000000'X
         IF ( CASE .EQ. 5 ) IBASE( 305 ) = '4B000000'X
         IF ( CASE .EQ. 5 ) IBASE( 306 ) = '0000BEEF'X
         IF ( CASE .EQ. 6 ) IBASE( 200 ) = 'EB000000'X
         IF ( CASE .EQ. 7 ) IBASE( 301 ) = '3C000001'X
         IF ( CASE .EQ. 8 ) LCW = 10
C
         WRITE(6,900) CASE, BLOCK( 1 ), BLOCK( 8 ), INDBAS, INDCBP,
     *                INDCLR, LCW
         ALT = 0
         CALL GETSTR( *88, BLOCK )
         GO TO 90
   88    ALT = 1
   90    CONTINUE
         WRITE(6,901) ALT, IRETRN, INDCBP, INDCLR, IFILEX, NTRACE,
     *                TRACE( 1 ), TRACE( 2 ), TRACE( 3 ), TRACE( 4 )
         WRITE(6,902) ( BLOCK( J ), J = 1, 15 )
         WRITE(6,903) NMSG1, ( MSG1B( J ), J = 1, 15 )
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,I6,1X,I6,1X,4I8)
  901 FORMAT('OUT ',10I8)
  902 FORMAT('BLK ',15I8)
  903 FORMAT('M1  ',I2,1X,15I8)
      END
C
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(16), NTRACE
      COMMON / DRVTRC / TRACE, NTRACE
      NTRACE = NTRACE + 1
      TRACE( NTRACE ) = 1
      IFILEX = 1
      RETURN
      END
C
      SUBROUTINE DSMSG ( IFLAG )
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(16), NTRACE
      COMMON / DRVTRC / TRACE, NTRACE
      NTRACE = NTRACE + 1
      TRACE( NTRACE ) = 1000 + IFLAG
      RETURN
      END
C
      SUBROUTINE DSRDNB
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER TRACE(16), NTRACE
      COMMON / DRVTRC / TRACE, NTRACE
      NTRACE = NTRACE + 1
      TRACE( NTRACE ) = 2
C     Simulate reading the next block: its first word is a string-block
C     header, so the label-10 loop terminates on the next pass.
      IBASE( INDCLR ) = '22000000'X
      RETURN
      END
C
      SUBROUTINE DSMSG1 ( BLOCK )
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 )
      INTEGER MSG1B( 15 ), NMSG1
      COMMON / DRVM1 / MSG1B, NMSG1
      INTEGER J
      NMSG1 = NMSG1 + 1
      DO 5 J = 1, 15
         MSG1B( J ) = BLOCK( J )
    5 CONTINUE
      RETURN
      END
C
      SUBROUTINE DSSKRC
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(16), NTRACE
      COMMON / DRVTRC / TRACE, NTRACE
      NTRACE = NTRACE + 1
      TRACE( NTRACE ) = 3
      RETURN
      END
