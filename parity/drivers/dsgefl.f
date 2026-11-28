      PROGRAM DSGEFLDR
C     Fixed-input driver for DSGEFL.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSGEFL ( mds/dsgefl.f ) has no dummy arguments; it reads and writes
C     COMMON /DSIO/ and /DBM/ from DSIOF.COM, IBASE from XNSTRN.COM,
C     FCB from /FCB/ and IUNIT from /DSUNIT/:
C
C       IF ( NAME .GE. 101 .AND. NAME .LE. 320 ) GO TO 10
C       CALL GETURN ( NAME )
C       GO TO 20
C    10 IFILEX = IUNIT( NAME-100 )
C    20 IF ( IFILEX .NE. 0 ) GO TO 30
C       IF ( IRETRN .EQ. 77 ) GO TO 50
C       CALL DSMSG ( 107 )
C    30 IOBUF =  FCB( 2, IFILEX )
C       IF ( IOBUF .EQ. 0 ) GO TO 40
C       IPRVOP = FCB( 1,IFILEX )
C       IF ( IPRVOP .EQ. 2 ) IPRVOP = 0
C       INDBAS = IOBUF
C       INDCBP = INDBAS + IBASE( INDBAS+1 ) - 1
C       INDCLR = INDBAS + IBASE( INDBAS+2 ) - 1
C       NBLOCK = FCB( 4, IFILEX )
C       LCW    = IBASE( INDBAS+4 )
C       LASNAM = NAME
C       GO TO 50
C    40 IFILEX = 0
C    50 CONTINUE
C       RETURN
C
C     GETURN and DSMSG are separate modules and are not part of this
C     ticket, so each is stubbed below as a separate program unit.
C
C     The real DSMSG(107) ends the job through MESAGE(-61,...) and never
C     returns, so the oracle never reaches the FCB(2,IFILEX) read with
C     IFILEX = 0 (which would be an out-of-bounds FCB(2,0) subscript).
C     The stub therefore records the call and then substitutes IFILEX = 1,
C     a valid FCB column, so the following read stays in bounds and
C     deterministic.  FCB(2,1) is zero, so the routine still takes the
C     IFILEX = 0 exit at label 40.
C
C     Eight cases cover every branch:
C
C       CASE 1: NAME=200, IUNIT(100)=5, FCB(2,5)<>0, FCB(1,5)=1
C       CASE 2: NAME=200, IUNIT(100)=0, IRETRN=0   -> DSMSG(107)
C       CASE 3: NAME=200, IUNIT(100)=0, IRETRN=77  -> no DSMSG
C       CASE 4: NAME=50,  GETURN -> 6, FCB(1,6)=2  -> IPRVOP forced to 0
C       CASE 5: NAME=50,  GETURN -> 0, IRETRN=0    -> DSMSG(107)
C       CASE 6: NAME=200, IUNIT(100)=7, FCB(2,7)=0 -> IFILEX = 0
C       CASE 7: NAME=101, IUNIT(1)=8,   FCB(1,8)=0
C       CASE 8: NAME=320, IUNIT(220)=9, FCB(1,9)=2
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dsgefl_drv parity/drivers/dsgefl.f \
C         vendor/nastran95/mds/dsgefl.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER*2 IUNIT
      COMMON / DSUNIT / IUNIT(220)
      INTEGER K, J, CASE, NTRACE, TRACE(8), GETVAL(8)
      COMMON / DRVTRC / TRACE, NTRACE
      COMMON / DRVGET / GETVAL
      EXTERNAL DSGEFL
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
      DO 6 K = 1, 89
         DO 61 J = 1, 17
            FCB( J, K ) = 0
   61    CONTINUE
    6 CONTINUE
      DO 7 K = 1, 220
         IUNIT( K ) = 0
    7 CONTINUE
C
C     ---- fixed FCB / IBASE contents -----------------------------------
C     Unit 5: a live buffer at INDBAS=1000.
      FCB( 1, 5 ) = 1
      FCB( 2, 5 ) = 1000
      FCB( 4, 5 ) = 7
      IBASE( 1001 ) = 11
      IBASE( 1002 ) = 21
      IBASE( 1004 ) = 99
C     Unit 6: IPRVOP = 2, which the routine maps to 0.
      FCB( 1, 6 ) = 2
      FCB( 2, 6 ) = 2000
      FCB( 4, 6 ) = 3
      IBASE( 2001 ) = 5
      IBASE( 2002 ) = 9
      IBASE( 2004 ) = 44
C     Unit 8: IPRVOP = 0.
      FCB( 1, 8 ) = 0
      FCB( 2, 8 ) = 3000
      FCB( 4, 8 ) = 1
      IBASE( 3001 ) = 2
      IBASE( 3002 ) = 3
      IBASE( 3004 ) = 4
C     Unit 9: IPRVOP = 2.
      FCB( 1, 9 ) = 2
      FCB( 2, 9 ) = 4000
      FCB( 4, 9 ) = 12
      IBASE( 4001 ) = 6
      IBASE( 4002 ) = 7
      IBASE( 4004 ) = 8
C     Unit 7: no buffer.
      FCB( 1, 7 ) = 1
      FCB( 2, 7 ) = 0
      FCB( 4, 7 ) = 0
C     Unit 1: the DSMSG stub's substitute unit, no buffer.
      FCB( 1, 1 ) = 0
      FCB( 2, 1 ) = 0
      FCB( 4, 1 ) = 0
C
      IUNIT( 1 )   = 8
      IUNIT( 220 ) = 9
C
      DO 100 CASE = 1, 8
         NTRACE = 0
         DO 8 J = 1, 8
            TRACE( J ) = 0
    8    CONTINUE
         DO 9 J = 1, 8
            GETVAL( J ) = 0
    9    CONTINUE
         IFILEX = -1
         IPRVOP = -1
         INDBAS = -1
         INDCBP = -1
         INDCLR = -1
         NBLOCK = -1
         LCW    = -1
         LASNAM = -1
         IRETRN = 0
         IF ( CASE .EQ. 1 ) NAME = 200
         IF ( CASE .EQ. 2 ) NAME = 200
         IF ( CASE .EQ. 3 ) NAME = 200
         IF ( CASE .EQ. 4 ) NAME = 50
         IF ( CASE .EQ. 5 ) NAME = 50
         IF ( CASE .EQ. 6 ) NAME = 200
         IF ( CASE .EQ. 7 ) NAME = 101
         IF ( CASE .EQ. 8 ) NAME = 320
         IUNIT( 100 ) = 5
         IF ( CASE .EQ. 2 ) IUNIT( 100 ) = 0
         IF ( CASE .EQ. 3 ) IUNIT( 100 ) = 0
         IF ( CASE .EQ. 6 ) IUNIT( 100 ) = 7
         IF ( CASE .EQ. 3 ) IRETRN = 77
         IF ( CASE .EQ. 4 ) GETVAL( 1 ) = 6
         IF ( CASE .EQ. 5 ) GETVAL( 1 ) = 0
C
         WRITE(6,900) CASE, NAME, IRETRN, GETVAL( 1 )
         CALL DSGEFL
         WRITE(6,901) IFILEX, IPRVOP, INDBAS, INDCBP, INDCLR, NBLOCK,
     *                LCW, LASNAM, NTRACE, TRACE( 1 )
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,I6,1X,I6,1X,I6)
  901 FORMAT('OUT ',9I8,1X,I8)
      END
C
      SUBROUTINE GETURN ( INAME )
      INCLUDE 'DSIOF.COM'
      INTEGER INAME, GETVAL(8)
      COMMON / DRVGET / GETVAL
      IFILEX = GETVAL( 1 )
      RETURN
      END
C
      SUBROUTINE DSMSG ( IFLAG )
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(8), NTRACE
      COMMON / DRVTRC / TRACE, NTRACE
      NTRACE = NTRACE + 1
      TRACE( NTRACE ) = 1000 + IFLAG
C     The real DSMSG(107) never returns; substitute a valid FCB column.
      IFILEX = 1
      RETURN
      END
