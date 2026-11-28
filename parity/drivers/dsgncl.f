      PROGRAM DSGNCLDR
C     Fixed-input driver for DSGNCL ( mds/dsgncl.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSGNCL ( mds/dsgncl.f ) has no dummy arguments:
C
C       SUBROUTINE DSGNCL
C       INCLUDE 'DSIOF.COM'
C       INCLUDE 'GINOX.COM'
C       IDSN =  MDSFCB( 2, IFILEX )
C       CALL DSCLOS( IDSN )
C       MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
C       RETURN
C       END
C
C     DSGNCL reads the dataset number out of MDSFCB(2,IFILEX), closes that
C     unit through DSCLOS, and clears the MASKH2 bit in MDSFCB(1,IDSN).
C     The driver sets up /GINOX/ and /DSIO/ by hand, opens the unit so the
C     close is observable, and reports the resulting MDSFCB word, NUMCLS and
C     the INQUIRE state of the unit.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsgncl_drv \
C         parity/drivers/dsgncl.f vendor/nastran95/mds/dsgncl.f \
C         vendor/nastran95/mds/dsclos.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'GINOX.COM'
      INTEGER K, IDSN, ISTAT
      LOGICAL LOPEN
      EXTERNAL DSGNCL
C
C     ---- fixed input ---------------------------------------------------
C     MASKH1 clears the low bit; MASKH2 is the "dataset is open" bit.
      MASKH1 = -2
      MASKH2 = 1
      NUMCLS = 0
      NUMOPN = 0
      NUMWRI = 0
      NUMREA = 0
C
      DO 20 K = 1, 2
         IFILEX = 3
         IDSN   = 70 + K
         MDSFCB( 2, IFILEX ) = IDSN
C        Both low bits set, so the IAND with MASKH1 is observable.
         MDSFCB( 1, IDSN )   = 3
         IF (K .EQ. 1) THEN
            OPEN ( UNIT=IDSN, FILE='dsgncl_drv.dat', RECL=16,
     1             FORM='UNFORMATTED', ACCESS='DIRECT',
     2             STATUS='UNKNOWN' )
         END IF
         CALL DSGNCL
         INQUIRE ( UNIT=IDSN, OPENED=LOPEN )
         WRITE(6,900) K, IDSN, MDSFCB(1,IDSN), NUMCLS, LOPEN
   20 CONTINUE
C
C     Leave no files behind.
      OPEN ( UNIT=71, FILE='dsgncl_drv.dat', RECL=16,
     1       FORM='UNFORMATTED', ACCESS='DIRECT', STATUS='OLD',
     2       IOSTAT=ISTAT )
      CLOSE ( UNIT=71, STATUS='DELETE', IOSTAT=ISTAT )
      STOP
  900 FORMAT('CASE ',I1,' IDSN=',I3,' MDSFCB1=',I3,' NUMCLS=',I2,
     1       ' OPENED=',L1)
      END
