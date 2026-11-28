C     parity/drivers/qopen.f -- fixed-input driver for mds/qopen.f
C
C     Exercises every branch of SUBROUTINE QOPEN ( *, NAMFIL, BUFF, IOP )
C     with deterministic, fixed-format output only.
C
C     Build (from the repo root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/qopen_drv parity/drivers/qopen.f \
C         vendor/nastran95/mds/qopen.f \
C         vendor/nastran95/mds/dsiodd.f \
C         vendor/nastran95/mds/dssdcb.f
C
C     DSIODD and DSSDCB are real modules and are linked from the pinned
C     baseline.  LOCFX, DSMSG, DBMNAM, RDTRL and DBMMGR are separate
C     modules and are stubbed below as separate program units, exactly as
C     the Rust port models them with the QopenCalls trait.  LOCFX returns
C     fixed synthetic addresses so INDBAS is a fixed number rather than a
C     real machine address; DBMMGR is reduced to the two FCB assignments
C     its OPCODE-1 arm makes that QOPEN depends on.
C
C     Cases (INIT is a DATA-initialised local, so case 1 is the only one
C     that runs the initialisation arm):
C       1  INIT=0, IOP=1, FCB(2,1)=0, no overlap, FCB(13/14) match,
C          FCB(4,1)=0 -> the label-40 new-file arm
C       2  INIT=1, IOP=0, FCB(2,1)<>0 -> DSMSG(5); FCB(2,3) overlaps
C          -> DSMSG(3); RDTRL zero -> IOCODE 0
C       3  IOP=2, FCB(13/14) mismatch, RDTRL zero -> IOCODE 0
C       4  IOP=3, FCB(13/14) mismatch, RDTRL zero -> IOCODE 1
C       5  IOP=2, FCB(13/14) match, FCB(4,1)<>0 -> label-35 arm
C       6  IOP=1, IDIAG bit 2**14 set -> DSMSG(1)
C       7  IOP=2, FCB(13/14) match, FCB(4,1)<>0, IBASE(INDBAS+3)<>NBLOCK
C          -> label-35 arm then DSMSG(102)
C
      PROGRAM QOPDRV
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / SYSTEM / ISYSBF, DUM1( 77 ), IDIAG, DUM2( 21 )
      COMMON / DRVLOC / NLOC, LOCV( 4 )
      COMMON / DRVMSG / MSG( 8 ), NMSG
      COMMON / DRVTRL / ITRLV( 7 )
      COMMON / DRVMGR / NMGR
      INTEGER  BUFF( 10 )
      INTEGER  CASE, I, J

      DO 950 CASE = 1, 7

C       ---- reset the /DBM/, /FCB/ and /ZZZZZZ/ state -------------------
      DO 5 I = 1, 700000
         IBASE( I ) = 0
5     CONTINUE
      DO 6 I = 1, 17
         DO 6 J = 1, 89
            FCB( I, J ) = 0
6     CONTINUE
      DO 7 I = 1, 8
         MSG( I ) = 0
7     CONTINUE
      NMSG = 0
      NMGR = 0
      DO 8 I = 1, 7
         ITRLV( I ) = 0
8     CONTINUE
      DO 9 I = 1, 4
         LOCV( I ) = 0
9     CONTINUE

      ISYSBF = 1000
      IDIAG  = 0
      IFILEX = 1
      NBLOCK = 0
      INDCLR = 0
      INDCBP = 0
      IOCODE = 0
      NAME   = 0

C       ---- per-case setup ---------------------------------------------
      IF ( CASE .EQ. 1 ) THEN
         NLOC = 0
         LOCV( 1 ) = 1000
         LOCV( 2 ) = 1200
      ELSE
         NLOC = 0
         LOCV( 1 ) = 1200
      END IF

      IOP = 1
      IF ( CASE .EQ. 2 ) THEN
         IOP = 0
         FCB( 2, 1 ) = 201
         FCB( 2, 3 ) = 500
      END IF
      IF ( CASE .EQ. 3 ) IOP = 2
      IF ( CASE .EQ. 4 ) IOP = 3
      IF ( CASE .EQ. 5 ) IOP = 2
      IF ( CASE .EQ. 5 ) IBASE( 204 ) = 9
      IF ( CASE .EQ. 5 ) THEN
         FCB( 13, 1 ) = 300
         FCB( 14, 1 ) = 301
         FCB( 4, 1 ) = 9
         FCB( 3, 1 ) = 4
      END IF
      IF ( CASE .EQ. 6 ) IDIAG = 2**14
      IF ( CASE .EQ. 7 ) THEN
         IOP = 2
         FCB( 13, 1 ) = 300
         FCB( 14, 1 ) = 301
         FCB( 4, 1 ) = 9
         FCB( 3, 1 ) = 4
         IBASE( 204 ) = 5
      END IF

      CALL QOPEN( *999, 300, BUFF, IOP )

      WRITE( 6, 900 ) CASE, NAME, IOCODE, INDBAS, NBLOCK, INDCLR,
     *                INDCBP, NBUFF, NBFZ, IFILEX
      WRITE( 6, 901 ) ( FCB( I, 1 ), I = 1, 14 )
      WRITE( 6, 902 ) NMSG, ( MSG( I ), I = 1, NMSG )
      WRITE( 6, 903 ) NMGR
      WRITE( 6, 904 ) ( IBASE( I ), I = 201, 215 )

900   FORMAT('CASE',I2,1X,9I6)
901   FORMAT('FCB ',14I6)
902   FORMAT('MSG ',I2,1X,8I6)
903   FORMAT('MGR ',I6)
904   FORMAT('IB  ',15(1X,Z8.8))

950   CONTINUE
999   CONTINUE
      STOP
      END

C     ---- stub for LOCFX ------------------------------------------------
C     Returns a fixed synthetic address per call, so INDBAS is a fixed
C     number instead of a real machine address.
      INTEGER FUNCTION LOCFX( A )
      INTEGER A( * )
      COMMON / DRVLOC / NLOC, LOCV( 4 )
      NLOC = NLOC + 1
      LOCFX = LOCV( NLOC )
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

C     ---- stub for DBMNAM -----------------------------------------------
      SUBROUTINE DBMNAM( NAM, DNAME, IFIL )
      INTEGER NAM, DNAME( 2 ), IFIL
      DNAME( 1 ) = NAM
      DNAME( 2 ) = NAM + 1
      RETURN
      END

C     ---- stub for RDTRL ------------------------------------------------
      SUBROUTINE RDTRL( ITRL )
      COMMON / DRVTRL / ITRLV( 7 )
      INTEGER ITRL( 7 )
      DO 10 I = 1, 7
         ITRL( I ) = ITRLV( I )
10    CONTINUE
      RETURN
      END

C     ---- stub for DBMMGR -----------------------------------------------
C     Reduced to the two FCB assignments the OPCODE-1 arm makes that
C     QOPEN depends on.
      SUBROUTINE DBMMGR( OPCODE )
      INCLUDE 'DSIOF.COM'
      COMMON / DRVMGR / NMGR
      INTEGER OPCODE
      NMGR = NMGR + 1
      IF ( OPCODE .EQ. 1 ) THEN
         FCB( 1, IFILEX )  = IOCODE
         FCB( 12, IFILEX ) = FCB( 2, IFILEX )
      END IF
      RETURN
      END
