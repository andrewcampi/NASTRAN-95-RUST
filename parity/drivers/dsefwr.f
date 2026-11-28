      PROGRAM DSEFWRDR
C     Fixed-input driver for DSEFWR.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSEFWR ( mds/dsefwr.f ) has no dummy arguments; it reads and writes
C     COMMON /DSIO/ and /DBM/ from DSIOF.COM and IBASE from XNSTRN.COM:
C
C       IF ( IPRVOP .NE. 0 ) GO TO 10
C       CALL DSMSG ( 7 )
C    10 IF ( INDCLR .EQ. INDCBP ) GO TO 20
C       IBASE( INDCBP+1 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
C       INDCLR = INDCBP + 2
C       INDCBP = INDCLR
C    20 IF ( ( INDCLR-INDBAS-2 ) .LT. NBUFF ) GO TO 30
C       IBASE( INDCLR ) = IDSEB
C       CALL DSWRNB
C    30 IBASE( INDCLR   ) = IDSEF
C       IBASE( INDCLR+1 ) = IDSEB
C       INDCLR = INDCLR + 1
C       INDCBP = INDCLR
C       IF ( ( INDCLR-INDBAS ) .LE. NBUFF ) GO TO 40
C       CALL DSWRNB
C    40 RETURN
C
C     DSMSG and DSWRNB are separate modules and are not part of this
C     ticket, so each is stubbed below as a separate program unit.  The
C     stubs only record that they were called (and with which IFLAG), so
C     the golden pins the call sequence DSEFWR produces.
C
C     Six cases cover every branch:
C
C       CASE 1: IPRVOP=1, INDCLR=INDCBP, NBUFF large  -> no calls at all
C       CASE 2: IPRVOP=0, INDCLR=INDCBP, NBUFF large  -> DSMSG(7) only
C       CASE 3: IPRVOP=1, INDCLR<>INDCBP, NBUFF large -> header write only
C       CASE 4: IPRVOP=1, INDCLR=INDCBP, NBUFF=7       -> both DSWRNB calls
C       CASE 5: IPRVOP=1, INDCLR=INDCBP, NBUFF=8       -> second DSWRNB only
C       CASE 6: IPRVOP=0, INDCLR<>INDCBP, NBUFF=5      -> everything
C
C     Build (the .COM includes live next to the Fortran source):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dsefwr_drv parity/drivers/dsefwr.f \
C         vendor/nastran95/mds/dsefwr.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER K, J, CASE, NTRACE, TRACE(8)
      INTEGER IPRV(6), ICLR(6), ICBP(6), NBUF(6)
      COMMON / DRVTRC / TRACE, NTRACE
      EXTERNAL DSEFWR
C
C     ---- fixed /DSIO/ constants ---------------------------------------
C     The DSIODD values for the four control-word ids DSEFWR uses.  They
C     are spelled out here rather than obtained by CALL DSIODD so the
C     driver links against dsefwr.f alone.
      IDSRT = '77000000'X
      IDSC  = '000C0000'X
      IDSEF = 'EF000000'X
      IDSEB = 'EB000000'X
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
C
C     ---- fixed per-case inputs ----------------------------------------
      IPRV( 1 ) = 1
      ICLR( 1 ) = 10
      ICBP( 1 ) = 10
      NBUF( 1 ) = 100
C
      IPRV( 2 ) = 0
      ICLR( 2 ) = 10
      ICBP( 2 ) = 10
      NBUF( 2 ) = 100
C
      IPRV( 3 ) = 1
      ICLR( 3 ) = 20
      ICBP( 3 ) = 10
      NBUF( 3 ) = 100
C
      IPRV( 4 ) = 1
      ICLR( 4 ) = 10
      ICBP( 4 ) = 10
      NBUF( 4 ) = 7
C
      IPRV( 5 ) = 1
      ICLR( 5 ) = 10
      ICBP( 5 ) = 10
      NBUF( 5 ) = 8
C
      IPRV( 6 ) = 0
      ICLR( 6 ) = 20
      ICBP( 6 ) = 10
      NBUF( 6 ) = 5
C
      DO 100 CASE = 1, 6
         NTRACE = 0
         DO 6 J = 1, 8
            TRACE( J ) = 0
    6    CONTINUE
C        IBASE(9..14) is the window the routine can touch; zero it so a
C        spurious store is visible in the golden file.
         DO 7 J = 9, 14
            IBASE( J ) = 0
    7    CONTINUE
         INDBAS = 1
         IPRVOP = IPRV( CASE )
         INDCLR = ICLR( CASE )
         INDCBP = ICBP( CASE )
         NBUFF  = NBUF( CASE )
C
         WRITE(6,900) CASE, IPRVOP, INDBAS, INDCLR, INDCBP, NBUFF
         CALL DSEFWR
         WRITE(6,901) INDCLR, INDCBP, NTRACE,
     *                TRACE( 1 ), TRACE( 2 ), TRACE( 3 ), TRACE( 4 )
         WRITE(6,902) ( IBASE( J ), J = 9, 14 )
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,I2,1X,I6,1X,I6,1X,I6,1X,I6)
  901 FORMAT('OUT ',7I6)
  902 FORMAT('IB  ',6I12)
      END
C
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER TRACE(8), NTRACE
      COMMON / DRVTRC / TRACE, NTRACE
      NTRACE = NTRACE + 1
      TRACE( NTRACE ) = 1000 + IFLAG
      RETURN
      END
C
      SUBROUTINE DSWRNB
      INTEGER TRACE(8), NTRACE
      COMMON / DRVTRC / TRACE, NTRACE
      NTRACE = NTRACE + 1
      TRACE( NTRACE ) = 2
      RETURN
      END
