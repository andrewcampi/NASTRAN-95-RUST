      PROGRAM DBMDIADR
C     Fixed-input driver for DBMDIA.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMDIA ( mds/dbmdia.f ) has no dummy arguments.  It walks FCB(.,1:80)
C     and dumps the in-memory data base directory to IWR.  The driver
C     seeds a directory that exercises every branch of the loop:
C
C       I=1  in-memory blocks only, FCB(13)=0 so SCRATCH is installed
C       I=2  disk blocks only, IEXTB >= FCB(7,IFILEX) so the row is skipped
C       I=3  disk blocks only, IEXTB <  FCB(7,IFILEX) so the row is printed
C       I=4  empty row, skipped by the FCB(9)=0 .AND. FCB(5)=0 test
C       I=5  in-memory blocks, FCB(13) already set so SCRATCH is not used
C       I=7  always skipped by the I .EQ. 7 test
C
C     The FCB(13)/FCB(14) words are printed after the call so the golden
C     pins the SCRATCH mutation.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dbmdia_drv parity/drivers/dbmdia.f \
C         vendor/nastran95/mds/dbmdia.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'ZZZZZZ.COM'
      COMMON / SYSTEM / ISYSBF, IWR
      INTEGER J
      EXTERNAL DBMDIA
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      ISYSBF = 1004
      IFILEX = 1
      DO 5 J = 1, 10
         MEM( J ) = J * 10
    5 CONTINUE
      DO 6 J = 1, 17
         FCB( J, 1 ) = 0
    6 CONTINUE
C     FCB(7,IFILEX) is the disk-block threshold used by the skip test.
      FCB( 7, 1 ) = 5
C     I = 1 : in-memory only.
      FCB( 9, 1 )  = 5
      FCB( 10, 1 ) = 1
      FCB( 4, 1 )  = 11
C     I = 2 : disk only, above the threshold.
      FCB( 5, 2 )  = 10
      FCB( 6, 2 )  = 20
      FCB( 4, 2 )  = 22
C     I = 3 : disk only, below the threshold.
      FCB( 5, 3 )  = 10
      FCB( 6, 3 )  = 12
      FCB( 4, 3 )  = 33
C     I = 4 : empty row.
C     I = 5 : in-memory, FCB(13) already set.
      FCB( 9, 5 )  = 7
      FCB( 10, 5 ) = 2
      FCB( 4, 5 )  = 55
      FCB( 13, 5 ) = Z'41424344'
      FCB( 14, 5 ) = Z'45464748'
C     I = 7 : must be skipped even though it looks populated.
      FCB( 9, 7 )  = 9
      FCB( 5, 7 )  = 9
C
C     ---- call under test -----------------------------------------------
      CALL DBMDIA
      WRITE(6,900) FCB( 13,1 ), FCB( 14,1 )
      WRITE(6,900) FCB( 13,3 ), FCB( 14,3 )
      WRITE(6,900) FCB( 13,5 ), FCB( 14,5 )
      WRITE(6,900) FCB( 13,7 ), FCB( 14,7 )
      STOP
  900 FORMAT('AFTER FCB13=',Z8.8,' FCB14=',Z8.8)
      END
