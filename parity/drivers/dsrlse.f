      PROGRAM DSRLSEDR
C     Fixed-input driver for DSRLSE ( mds/dsrlse.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSRLSE ( mds/dsrlse.f ) has no dummy arguments:
C
C       SUBROUTINE DSRLSE
C       INCLUDE 'DSIOF.COM'
C       INCLUDE 'GINOX.COM'
C       INEXT  = IFILEX
C  10   NEXDSN = IAND( MDSFCB( 3,INEXT ), MASKH2 )
C       IF ( NEXDSN .EQ. 0 ) GO TO 20
C       MDSFCB( 1, INEXT ) = IAND( MDSFCB( 1,INEXT ), MASKH1 )
C       MDSFCB( 2, INEXT ) = 0
C       MDSFCB( 3, INEXT ) = 0
C       CALL DSOPEN ( MDSNAM(NEXDSN), NEXDSN, 1 )
C       CALL DSCLOS ( NEXDSN )
C       INEXT  = NEXDSN
C       GO TO 10
C  20   RETURN
C
C     DSOPEN ( mds/dsopen.f ) and DSCLOS ( mds/dsclos.f ) are separate
C     modules and are not part of this ticket, so each is stubbed below as a
C     separate program unit.  The stubs record the call order and the
C     arguments DSRLSE handed them.
C
C     Cases:
C
C       CASE 1: IFILEX = 1, chain 1 -> 2 -> 3 -> end  (two releases)
C       CASE 2: IFILEX = 4, MDSFCB(3,4) = 0           (no releases)
C       CASE 3: IFILEX = 5, chain 5 -> 6 -> end        (one release)
C
C     MDSFCB(3,I) carries the next dataset in its low half (MASKH2) and the
C     parent in its high half (MASKH1); the driver seeds both halves so a
C     port that masks with the wrong constant shows up in the golden.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsrlse_drv \
C         parity/drivers/dsrlse.f vendor/nastran95/mds/dsrlse.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'GINOX.COM'
      INTEGER K, I, NTRACE
      INTEGER TRCUNIT(8), TRCIOP(8), TRCKND(8)
      CHARACTER*4 TRCNAM(8)
      COMMON / DRVTRC / TRCNAM, TRCUNIT, TRCIOP, TRCKND, NTRACE
      EXTERNAL DSRLSE
C
C     ---- fixed input ---------------------------------------------------
      MASKH1 = 'FFFF0000'X
      MASKH2 = '0000FFFF'X
      MULQ2  = 2**16
      MAXDSN = 89
      DO 10 I = 1, 89
         MDSFCB( 1,I ) = 0
         MDSFCB( 2,I ) = 0
         MDSFCB( 3,I ) = 0
         MDSNAM( I )   = ' '
   10 CONTINUE
C
C     CASE 1: 1 -> 2 -> 3 -> end
      MDSFCB( 1,1 ) = '11110000'X
      MDSFCB( 2,1 ) = 101
      MDSFCB( 3,1 ) = 'AAAA0002'X
      MDSFCB( 1,2 ) = '22220000'X
      MDSFCB( 2,2 ) = 202
      MDSFCB( 3,2 ) = 'BBBB0003'X
      MDSFCB( 1,3 ) = '33330000'X
      MDSFCB( 2,3 ) = 303
      MDSFCB( 3,3 ) = 'CCCC0000'X
C     CASE 2: 4 -> end
      MDSFCB( 1,4 ) = '44440000'X
      MDSFCB( 2,4 ) = 404
      MDSFCB( 3,4 ) = 'DDDD0000'X
C     CASE 3: 5 -> 6 -> end
      MDSFCB( 1,5 ) = '55550000'X
      MDSFCB( 2,5 ) = 505
      MDSFCB( 3,5 ) = 'EEEE0006'X
      MDSFCB( 1,6 ) = '66660000'X
      MDSFCB( 2,6 ) = 606
      MDSFCB( 3,6 ) = 'FFFF0000'X
      MDSNAM( 2 ) = 'DATASET-TWO'
      MDSNAM( 3 ) = 'DATASET-THREE'
      MDSNAM( 6 ) = 'DATASET-SIX'
C
C     ---- the calls under test ------------------------------------------
      DO 20 K = 1, 3
         NTRACE = 0
         DO 15 I = 1, 8
            TRCNAM( I )  = '    '
            TRCUNIT( I ) = 0
            TRCIOP( I )  = 0
            TRCKND( I )  = 0
   15    CONTINUE
         IF (K .EQ. 1) IFILEX = 1
         IF (K .EQ. 2) IFILEX = 4
         IF (K .EQ. 3) IFILEX = 5
         CALL DSRLSE
         WRITE(6,900) K, IFILEX, NTRACE
         DO 18 I = 1, NTRACE
            WRITE(6,901) I, TRCKND( I ), TRCUNIT( I ), TRCIOP( I ),
     1                   TRCNAM( I )
   18    CONTINUE
         WRITE(6,902) MDSFCB( 1,1 ), MDSFCB( 2,1 ), MDSFCB( 3,1 )
         WRITE(6,902) MDSFCB( 1,2 ), MDSFCB( 2,2 ), MDSFCB( 3,2 )
         WRITE(6,902) MDSFCB( 1,3 ), MDSFCB( 2,3 ), MDSFCB( 3,3 )
         WRITE(6,902) MDSFCB( 1,4 ), MDSFCB( 2,4 ), MDSFCB( 3,4 )
         WRITE(6,902) MDSFCB( 1,5 ), MDSFCB( 2,5 ), MDSFCB( 3,5 )
         WRITE(6,902) MDSFCB( 1,6 ), MDSFCB( 2,6 ), MDSFCB( 3,6 )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' IFILEX=',I3,' NTRACE=',I2)
  901 FORMAT('  TRACE ',I1,' KND=',I1,' UNIT=',I3,' IOP=',I3,' NAME=',A4)
  902 FORMAT('  FCB ',I12,1X,I6,1X,I12)
      END
C
      SUBROUTINE DSOPEN ( DSNAME, IUNIT, IOP )
C     Test double for mds/dsopen.f.
      CHARACTER*72 DSNAME
      INTEGER IUNIT, IOP
      INTEGER TRCUNIT(8), TRCIOP(8), TRCKND(8), NTRACE
      CHARACTER*4 TRCNAM(8)
      COMMON / DRVTRC / TRCNAM, TRCUNIT, TRCIOP, TRCKND, NTRACE
      NTRACE = NTRACE + 1
      TRCKND( NTRACE )  = 1
      TRCUNIT( NTRACE ) = IUNIT
      TRCIOP( NTRACE )  = IOP
      TRCNAM( NTRACE )  = DSNAME(1:4)
      RETURN
      END
C
      SUBROUTINE DSCLOS ( IUNIT )
C     Test double for mds/dsclos.f.
      INTEGER IUNIT
      INTEGER TRCUNIT(8), TRCIOP(8), TRCKND(8), NTRACE
      CHARACTER*4 TRCNAM(8)
      COMMON / DRVTRC / TRCNAM, TRCUNIT, TRCIOP, TRCKND, NTRACE
      NTRACE = NTRACE + 1
      TRCKND( NTRACE )  = 2
      TRCUNIT( NTRACE ) = IUNIT
      TRCIOP( NTRACE )  = 0
      TRCNAM( NTRACE )  = '    '
      RETURN
      END
