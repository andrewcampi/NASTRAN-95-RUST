      PROGRAM DSGNOPDR
C     Fixed-input driver for DSGNOP ( mds/dsgnop.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSGNOP ( mds/dsgnop.f ) has no dummy arguments:
C
C       SUBROUTINE DSGNOP
C       INCLUDE 'DSIOF.COM'
C       INCLUDE 'GINOX.COM'
C       INCLUDE 'XNSTRN.COM'
C         CHARACTER*4     CBUFF( 3 )
C         EQUIVALENCE     (CBUFF,IBASE)
C         IDSN    = IFILEX
C         IF ( IOCODE .GE. 2 ) GO TO 10
C         IF ( IOCODE .NE. 1 ) GO TO 30
C         CALL DSRLSE
C         GO TO 30
C    10   INEXT   = IAND( MDSFCB( 3, IDSN ), MASKH2 )
C         IF ( INEXT .EQ. 0 ) GO TO 30
C         ITEST =  FCB( 6, IDSN )
C         IF ( NBLOCK .LE. ITEST ) GO TO 30
C         IDSN    = INEXT
C         GO TO 10
C    30   IOP = MOD ( IOCODE,2 )
C         MDSFCB( 2,IFILEX ) = IDSN
C         MDSFCB( 1,IDSN )   = IOR( MDSFCB( 1,IDSN ), MASKH2 )
C    40   CONTINUE
C         CALL DSOPEN( MDSNAM( IDSN ), IDSN, IOCODE)
C         RETURN
C         END
C
C     Two quirks the golden pins:
C
C       * `IOP = MOD ( IOCODE,2 )` is computed and then never used: DSOPEN
C         is called with IOCODE, not IOP.
C       * The `CBUFF`/`IBASE` equivalence is declared but never referenced.
C
C     DSOPEN and DSCLOS are replaced by printing stubs so the driver shows
C     exactly which calls DSGNOP (and, on IOCODE=1, DSRLSE) makes.  DSRLSE
C     itself is the real mds/dsrlse.f.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsgnop_drv \
C         parity/drivers/dsgnop.f vendor/nastran95/mds/dsgnop.f \
C         vendor/nastran95/mds/dsrlse.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'GINOX.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER K, I, ISTAT
      EXTERNAL DSGNOP
C
C     ---- fixed input ---------------------------------------------------
C     MASKH1 is the high half, MASKH2 the low half, as DSRLSE uses them.
      MASKH1 = -65536
      MASKH2 = 65535
      NUMOPN = 0
      NUMCLS = 0
      NUMWRI = 0
      NUMREA = 0
      DO 5 I = 1, NUMFCB
         MDSFCB( 1, I ) = 0
         MDSFCB( 2, I ) = 0
         MDSFCB( 3, I ) = 0
         WRITE ( MDSNAM( I ), 950 ) I
    5 CONTINUE
C
C     Dataset chain: 3 -> 5 -> 0.  FCB(6,3)=10 and FCB(6,5)=40 are the last
C     block of each dataset, so NBLOCK decides how far the walk goes.
C     DSRLSE zeroes MDSFCB(3,*) as it walks, so the chain is re-seeded for
C     every case.
      FCB( 6, 3 )    = 10
      FCB( 6, 5 )    = 40
C
      DO 20 K = 0, 3
         IFILEX = 3
         IOCODE = K
         NBLOCK = 20
         MDSFCB( 3, 3 ) = 5
         MDSFCB( 3, 5 ) = 0
         MDSFCB( 1, 3 ) = 0
         MDSFCB( 1, 5 ) = 0
         MDSFCB( 2, 3 ) = 0
         MDSFCB( 2, 5 ) = 0
         WRITE(6,900) K
         CALL DSGNOP
         WRITE(6,901) K, MDSFCB(2,3), MDSFCB(1,3), MDSFCB(1,5)
   20 CONTINUE
C
C     NBLOCK below FCB(6,IFILEX) stops the walk at IFILEX.
      IFILEX = 3
      IOCODE = 2
      NBLOCK = 10
      MDSFCB( 3, 3 ) = 5
      MDSFCB( 3, 5 ) = 0
      MDSFCB( 1, 3 ) = 0
      MDSFCB( 1, 5 ) = 0
      MDSFCB( 2, 3 ) = 0
      MDSFCB( 2, 5 ) = 0
      WRITE(6,900) 4
      CALL DSGNOP
      WRITE(6,901) 4, MDSFCB(2,3), MDSFCB(1,3), MDSFCB(1,5)
      STOP
  900 FORMAT('CASE ',I1)
  901 FORMAT('CASE ',I1,' MDSFCB2_3=',I3,' MDSFCB1_3=',I6,
     1       ' MDSFCB1_5=',I6)
  950 FORMAT('DSNAME_',I2.2)
      END
C
      SUBROUTINE DSOPEN ( DSNAME, IUNIT, IOP )
C     Printing stub for mds/dsopen.f.
      CHARACTER*72 DSNAME
      WRITE(6,900) IUNIT, IOP, DSNAME(1:9)
  900 FORMAT('  DSOPEN UNIT=',I3,' IOP=',I1,' NAME=',A9)
      RETURN
      END
C
      SUBROUTINE DSCLOS ( IUNIT )
C     Printing stub for mds/dsclos.f.
      WRITE(6,900) IUNIT
  900 FORMAT('  DSCLOS UNIT=',I3)
      RETURN
      END
