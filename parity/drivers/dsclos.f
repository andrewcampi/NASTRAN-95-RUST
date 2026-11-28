      PROGRAM DSCLOSDR
C     Fixed-input driver for DSCLOS ( mds/dsclos.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     DSCLOS ( mds/dsclos.f ) has one dummy argument:
C
C       SUBROUTINE DSCLOS ( IUNIT )
C       INCLUDE 'DSIOF.COM'
C       CLOSE ( IUNIT )
C       NUMCLS = NUMCLS + 1
C       RETURN
C       END
C
C     The driver opens two direct-access files, closes them one at a time,
C     then closes a unit that was never opened.  After each call it reports
C     NUMCLS from /DBM/ and INQUIREs the unit so the golden pins both the
C     counter bump and the fact that the unit really was disconnected.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -I vendor/nastran95/mds -o /tmp/dsclos_drv \
C         parity/drivers/dsclos.f vendor/nastran95/mds/dsclos.f
      INCLUDE 'DSIOF.COM'
      INTEGER K, IUNIT, ISTAT
      LOGICAL LOPEN
      EXTERNAL DSCLOS
C
C     ---- fixed input ---------------------------------------------------
      NUMCLS = 0
      NUMOPN = 0
      NUMWRI = 0
      NUMREA = 0
C
      OPEN ( UNIT=61, FILE='dsclos_a.dat', RECL=16, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='UNKNOWN' )
      OPEN ( UNIT=62, FILE='dsclos_b.dat', RECL=16, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='UNKNOWN' )
C
      DO 20 K = 1, 3
         IUNIT = 60 + K
         CALL DSCLOS ( IUNIT )
         INQUIRE ( UNIT=IUNIT, OPENED=LOPEN )
         WRITE(6,900) K, IUNIT, NUMCLS, LOPEN
   20 CONTINUE
C
C     A second DSCLOS on an already-closed unit still bumps the counter.
      CALL DSCLOS ( 61 )
      INQUIRE ( UNIT=61, OPENED=LOPEN )
      WRITE(6,900) 4, 61, NUMCLS, LOPEN
C
C     Leave no files behind.  DSCLOS already closed both units, so each
C     file has to be reopened before it can be deleted.
      OPEN ( UNIT=61, FILE='dsclos_a.dat', RECL=16, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='OLD', IOSTAT=ISTAT )
      CLOSE ( UNIT=61, STATUS='DELETE', IOSTAT=ISTAT )
      OPEN ( UNIT=62, FILE='dsclos_b.dat', RECL=16, FORM='UNFORMATTED',
     1       ACCESS='DIRECT', STATUS='OLD', IOSTAT=ISTAT )
      CLOSE ( UNIT=62, STATUS='DELETE', IOSTAT=ISTAT )
      STOP
  900 FORMAT('CASE ',I1,' UNIT=',I3,' NUMCLS=',I2,' OPENED=',L1)
      END
