      PROGRAM DSSKRCDR
C     Fixed-input driver for DSSKRC.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSSKRC ( mds/dsskrc.f ) has no dummy arguments; it walks the I/O
C     buffer in COMMON /ZZZZZZ/ IBASE looking for the next block:
C
C      10 ID = IAND( IBASE( INDCLR ), MASKQ1 )
C         IF ( ID .EQ. IDSRH ) GO TO 40
C         IF ( ID .EQ. IDSSB ) GO TO 40
C         IF ( ID .EQ. IDSEF ) GO TO 30
C         IF ( ID .EQ. IDSEB ) GO TO 20
C         CALL DSMSG ( 103 )
C      20 CALL DSRDNB
C         GO TO 10
C      30 INDCLR = INDCLR + 1
C         INDCBP = INDCLR
C         GO TO 7000
C      40 LEN  = IAND( IBASE( INDCLR ), MASKH2 )
C         ICLR = INDCLR + LEN + 1
C         ID   = IAND( IBASE( ICLR ), MASKQ1 )
C         IF ( ID .EQ. IDSRT ) GO TO 50
C         CALL DSMSG ( 104 )
C      50 IFLG = IAND( IBASE( ICLR ), MASKQ2 )
C         IF ( IFLG .EQ. IDSC ) GO TO 60
C         CALL DSRDNB
C         GO TO 10
C      60 INDCLR = ICLR +  1
C         INDCBP = INDCLR
C     7000 RETURN
C
C     DSRDNB and DSMSG are separate modules and are not part of this
C     ticket, so each is stubbed below as a separate program unit.  The
C     DSRDNB stub advances INDCLR by one word, which is what reading the
C     next block does, and records the call.  A hard iteration cap keeps a
C     malformed buffer from looping forever.
C
C     Seven cases cover every branch:
C
C       CASE 1: IDSRH header, IDSRT|IDSC trailer  -> label 60
C       CASE 2: IDSSB header, IDSRT|IDSC trailer  -> label 60
C       CASE 3: IDSEF word                        -> label 30
C       CASE 4: IDSEB word, then a good block     -> label 20 then 60
C       CASE 5: unknown word (DSMSG 103), then a good block
C       CASE 6: IDSRH header, trailer without IDSRT but with IDSC
C               (DSMSG 104)                       -> label 60
C       CASE 7: IDSRH header, trailer with neither IDSRT nor IDSC
C               (DSMSG 104, DSRDNB), then a good block
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dsskrc_drv parity/drivers/dsskrc.f \
C         vendor/nastran95/mds/dsskrc.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER CASE, K, J, NTRACE, TRACE(16), NDSRDNB
      COMMON / DRVTRC / TRACE, NTRACE, NDSRDNB
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
C
C     DSIODD constants, spelled out so the driver links against dsskrc.f
C     alone.
      MASKQ1 = 'FF000000'X
      MASKQ2 = '00FF0000'X
      MASKH2 = '0000FFFF'X
      IDSRH  = '11000000'X
      IDSSB  = '22000000'X
      IDSRT  = '77000000'X
      IDSC   = '000C0000'X
      IDSEF  = 'EF000000'X
      IDSEB  = 'EB000000'X
C
      DO 100 CASE = 1, 7
         NTRACE = 0
         NDSRDNB = 0
         DO 6 J = 1, 16
            TRACE( J ) = 0
    6    CONTINUE
         DO 7 K = 1000, 1100
            IBASE( K ) = 0
    7    CONTINUE
         INDCLR = 1000
         INDCBP = 1000
C
C        ---- buffer contents per case --------------------------------
         IF ( CASE .EQ. 1 ) THEN
            IBASE( 1000 ) = IOR( IDSRH, 3 )
            IBASE( 1004 ) = IOR( IDSRT, IDSC )
         END IF
         IF ( CASE .EQ. 2 ) THEN
            IBASE( 1000 ) = IOR( IDSSB, 3 )
            IBASE( 1004 ) = IOR( IDSRT, IDSC )
         END IF
         IF ( CASE .EQ. 3 ) THEN
            IBASE( 1000 ) = IDSEF
         END IF
         IF ( CASE .EQ. 4 ) THEN
            IBASE( 1000 ) = IDSEB
            IBASE( 1001 ) = IOR( IDSRH, 2 )
            IBASE( 1004 ) = IOR( IDSRT, IDSC )
         END IF
         IF ( CASE .EQ. 5 ) THEN
            IBASE( 1000 ) = '12345678'X
            IBASE( 1001 ) = IOR( IDSRH, 2 )
            IBASE( 1004 ) = IOR( IDSRT, IDSC )
         END IF
         IF ( CASE .EQ. 6 ) THEN
            IBASE( 1000 ) = IOR( IDSRH, 3 )
            IBASE( 1004 ) = IDSC
         END IF
         IF ( CASE .EQ. 7 ) THEN
            IBASE( 1000 ) = IOR( IDSRH, 3 )
            IBASE( 1004 ) = '000D0000'X
            IBASE( 1005 ) = IOR( IDSRH, 2 )
            IBASE( 1008 ) = IOR( IDSRT, IDSC )
         END IF
C
         WRITE(6,900) CASE, INDCLR, INDCBP
         CALL DSSKRC
         WRITE(6,901) INDCLR, INDCBP, NDSRDNB, NTRACE, TRACE( 1 ),
     *                TRACE( 2 )
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,I6,1X,I6)
  901 FORMAT('OUT ',6I8)
      END
C
      SUBROUTINE DSRDNB
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(16), NTRACE, NDSRDNB
      COMMON / DRVTRC / TRACE, NTRACE, NDSRDNB
      NDSRDNB = NDSRDNB + 1
      IF ( NDSRDNB .GT. 8 ) THEN
         WRITE(6,910) NDSRDNB
         STOP
      END IF
      INDCLR = INDCLR + 1
      RETURN
  910 FORMAT('DSRDNB RUNAWAY',I4)
      END
C
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER TRACE(16), NTRACE, NDSRDNB
      COMMON / DRVTRC / TRACE, NTRACE, NDSRDNB
      NTRACE = NTRACE + 1
      IF ( NTRACE .LE. 16 ) TRACE( NTRACE ) = 1000 + IFLAG
      RETURN
      END
