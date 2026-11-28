      PROGRAM DSBRC1DR
C     Fixed-input driver for DSBRC1.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSBRC1 ( mds/dsbrc1.f ) has no dummy arguments; it walks INDCBP
C     backwards to the previous record boundary:
C
C         IF ( INDCLR .NE. INDCBP ) GO TO 20
C         IF ( ( INDCLR-INDBAS ) .NE. 5 ) GO TO 10
C         IF ( NBLOCK .EQ. 1 ) GO TO 100
C         CALL DSRDPB
C         INDCBP = INDCBP - 1
C         GO TO 100
C      10 INDCBP = INDCBP - 1
C         GO TO 100
C      20 INDCBP = INDCLR
C     100 IF ( NBLOCK .NE. 1 ) GO TO 110
C         IF ( ( INDCLR-INDBAS ) .NE. 5 ) GO TO 110
C         GO TO 7000
C     110 ID = IAND( IBASE( INDCBP ), MASKQ1 )
C         IF ( ID .EQ. IDSEF ) GO TO 7000
C         IF ( ID .NE. IDSRT ) GO TO 120
C         INDCBP = INDBAS + ( IAND( IBASE( INDCBP ), MASKH2 ) ) - 1
C         ID = IAND( IBASE( INDCBP ), MASKQ1 )
C     120 IF ( ID .EQ. IDSRH ) GO TO 140
C         IF ( ID .EQ. IDSSB ) GO TO 140
C         IF ( ID .EQ. IDSEB ) GO TO 130
C         CALL DSMSG( 106 )
C     130 INDCBP = INDCBP - 1
C         GO TO 100
C     140 IFLAG = IAND( IBASE( INDCBP ), MASKQ2 )
C         IF ( IFLAG .EQ. IDSC ) GO TO 7000
C         IF ( IFLAG .EQ. IDSP ) GO TO 7000
C         IF ( ( INDCBP-INDBAS ) .LE. 5 ) GO TO 150
C         INDCBP = INDCBP - 1
C         GO TO 100
C     150 IF ( NBLOCK .EQ. 1 ) GO TO 7000
C         CALL DSRDPB
C         INDCBP = INDCBP - 1
C         GO TO 100
C     7000 INDCLR = INDCBP
C
C     DSRDPB is stubbed below with the same body as mds/dsrdpb.f minus
C     the DBMMGR(6) call, because the driver pre-seeds the previous
C     block's header in IBASE.  DSMSG is stubbed to record its code.
C
C     Eight cases cover every branch:
C
C       CASE 1: INDCLR = INDCBP = INDBAS+5, NBLOCK = 1  -> 100/7000
C       CASE 2: INDCLR .NE. INDCBP, IDSRH|IDSC          -> 20/140/7000
C       CASE 3: INDCLR = INDCBP, IDSEF                  -> 10/110/7000
C       CASE 4: IDSRT chain to IDSRH|IDSC               -> 110/120/140/7000
C       CASE 5: IDSEB then IDSRH|IDSP                   -> 130/140/7000
C       CASE 6: unknown id -> DSMSG(106)                -> 120/130
C       CASE 7: IDSRH, INDCBP-INDBAS = 5, NBLOCK = 2    -> 150/DSRDPB
C       CASE 8: IDSRH, walk down to INDBAS+5, NBLOCK=1  -> 140/150/7000
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dsbrc1_drv parity/drivers/dsbrc1.f \
C         vendor/nastran95/mds/dsbrc1.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER CASE, K, J, NDSRDPB, NDSMSG, MSG(8), IFL1
      COMMON / DRVTRC / NDSRDPB, NDSMSG, MSG
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
C
      MASKQ1 = 'FF000000'X
      MASKQ2 = '00FF0000'X
      MASKH2 = '0000FFFF'X
      IDSC   = '000C0000'X
      IDSP   = '000E0000'X
      IDSRH  = '11000000'X
      IDSRT  = '77000000'X
      IDSSB  = '22000000'X
      IDSEB  = 'EB000000'X
      IDSEF  = 'EF000000'X
      IFL1   = '00010000'X
C
      DO 100 CASE = 1, 8
         NDSRDPB = 0
         NDSMSG = 0
         DO 6 J = 1, 8
            MSG( J ) = 0
    6    CONTINUE
         DO 7 K = 1000, 1100
            IBASE( K ) = 0
    7    CONTINUE
         INDBAS = 1000
         IBASE( 1003 ) = 1
         IBASE( 1004 ) = 6
C
C        ---- buffer contents per case --------------------------------
         IF ( CASE .EQ. 1 ) THEN
            NBLOCK = 1
            INDCLR = 1005
            INDCBP = 1005
         END IF
         IF ( CASE .EQ. 2 ) THEN
            NBLOCK = 1
            INDCLR = 1010
            INDCBP = 1009
            IBASE( 1010 ) = IDSRH + IDSC
         END IF
         IF ( CASE .EQ. 3 ) THEN
            NBLOCK = 1
            INDCLR = 1010
            INDCBP = 1010
            IBASE( 1009 ) = IDSEF
         END IF
         IF ( CASE .EQ. 4 ) THEN
            NBLOCK = 1
            INDCLR = 1010
            INDCBP = 1010
            IBASE( 1009 ) = IDSRT + 6
            IBASE( 1005 ) = IDSRH + IDSC
         END IF
         IF ( CASE .EQ. 5 ) THEN
            NBLOCK = 1
            INDCLR = 1010
            INDCBP = 1010
            IBASE( 1009 ) = IDSEB
            IBASE( 1008 ) = IDSRH + IDSP
         END IF
         IF ( CASE .EQ. 6 ) THEN
            NBLOCK = 1
            INDCLR = 1010
            INDCBP = 1010
            IBASE( 1009 ) = '12345678'X
            IBASE( 1008 ) = IDSRH + IDSC
         END IF
         IF ( CASE .EQ. 7 ) THEN
            NBLOCK = 2
            INDCLR = 1005
            INDCBP = 1009
            IBASE( 1005 ) = IDSRH + IFL1
         END IF
         IF ( CASE .EQ. 8 ) THEN
            NBLOCK = 1
            INDCLR = 1010
            INDCBP = 1009
            DO 81 K = 1005, 1010
               IBASE( K ) = IDSRH + IFL1
   81       CONTINUE
         END IF
C
         WRITE(6,900) CASE, INDCLR, INDCBP, NBLOCK
         CALL DSBRC1
         WRITE(6,901) INDCLR, INDCBP, NBLOCK, NDSRDPB, NDSMSG,
     *                ( MSG( J ), J = 1, 4 )
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,I6,1X,I6,1X,I4)
  901 FORMAT('OUT ',5I8,1X,4I6)
      END
C
      SUBROUTINE DSRDPB
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER NDSRDPB, NDSMSG, MSG(8)
      COMMON / DRVTRC / NDSRDPB, NDSMSG, MSG
      NDSRDPB = NDSRDPB + 1
      IF ( NDSRDPB .GT. 8 ) THEN
         WRITE(6,910) NDSRDPB
         STOP
      END IF
      NBLOCK = NBLOCK - 1
      INDCLR = IBASE( INDBAS+4 ) + INDBAS - 1
      INDCBP = INDCLR
      IBLK   = IBASE( INDBAS+3 )
      IF ( IBLK .EQ. NBLOCK ) GO TO 10
      CALL DSMSG( 102 )
   10 RETURN
  910 FORMAT('DSRDPB RUNAWAY',I4)
      END
C
      SUBROUTINE DSMSG( IFLAG )
      INTEGER IFLAG, NDSRDPB, NDSMSG, MSG(8)
      COMMON / DRVTRC / NDSRDPB, NDSMSG, MSG
      NDSMSG = NDSMSG + 1
      IF ( NDSMSG .LE. 8 ) MSG( NDSMSG ) = IFLAG
      RETURN
      END
