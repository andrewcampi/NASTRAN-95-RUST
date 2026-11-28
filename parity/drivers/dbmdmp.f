      PROGRAM DBMDMPDR
C     Fixed-input driver for DBMDMP.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMDMP ( mds/dbmdmp.f ) dumps the in-memory data base directory:
C
C       WRITE ( IWR, 900 ) IDBBAS, IDBFRE, ... LENOPC
C       WRITE ( IWR, 901 )
C       DO 10 I = 1, 80
C       WRITE ( IWR, 902 ) I, ( FCB(K,I),K=1,15)
C  10   CONTINUE
C       CALL DBMDIA
C       ... free-chain walk (every WRITE in it is commented out) ...
C
C     IWR is the second word of COMMON /SYSTEM/; the driver sets it to 6
C     so the dump lands on stdout.  DBMDIA is stubbed below as a separate
C     program unit so the linker resolves the external reference from
C     dbmdmp.f to it; the stub records that it ran.
C
C     The free-chain walk produces no output (all of its WRITEs are
C     commented out in the oracle), but it does read MEM, so the driver
C     declares MEM(100) -- the common block is sized by the largest
C     declaration -- and builds a two-block chain so the walk terminates
C     normally instead of being skipped.
C
C     FCB(13,I) and FCB(14,I) are the DMAP file name, printed with 2A4.
C     They are seeded with printable four-character names so the golden
C     stays plain text.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dbmdmp_drv parity/drivers/dbmdmp.f \
C         vendor/nastran95/mds/dbmdmp.f
      INCLUDE 'DSIOF.COM'
      INTEGER MEM( 100 )
      COMMON / ZZZZZZ / MEM
      INTEGER ISYSBF, IWR
      COMMON / SYSTEM / ISYSBF, IWR
      INTEGER I, K, DIASEEN
      COMMON / DRVDIA / DIASEEN
      EXTERNAL DBMDMP
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      ISYSBF = 0
C
C     /DBM/ CONTENTS
      IDBBAS = 1
      IDBFRE = 10
      IDBDIR = 2
      INDBAS = 3
      INDCLR = 4
      INDCBP = 5
      NBLOCK = 6
      LENALC = 7
      IOCODE = 8
      IFILEX = 9
      NAME   = 101
      MAXALC = 11
      MAXBLK = 12
      MAXDSK = 13
      IDBLEN = 14
      IDBADR = 15
      IBASBF = 16
      INDDIR = 17
      NUMOPN = 18
      NUMCLS = 19
      NUMWRI = 20
      NUMREA = 21
      LENOPC = 22
C
C     FREE CHAIN: BLOCK 10 -> BLOCK 20 -> END
      DO 5 I = 1, 100
         MEM( I ) = 0
    5 CONTINUE
      MEM( 10 ) = 0
      MEM( 11 ) = 20
      MEM( 12 ) = 5
      MEM( 20 ) = 10
      MEM( 21 ) = 0
      MEM( 22 ) = 7
C
C     FCB: EVERY WORD IS A DISTINCT FIXED VALUE SO A WRONG SUBSCRIPT
C     SHOWS UP IN THE GOLDEN.
      DO 20 I = 1, MAXFCB
         DO 10 K = 1, 17
            FCB( K,I ) = -999
   10    CONTINUE
   20 CONTINUE
      DO 30 I = 1, 80
         FCB(  1,I ) = I
         FCB(  2,I ) = 1000 + I
         FCB(  3,I ) = 2000 + I
         FCB(  4,I ) = 3000 + I
         FCB(  5,I ) = 4000 + I
         FCB(  6,I ) = 5000 + I
         FCB(  7,I ) = 700000 + I
         FCB(  8,I ) = MOD( I, 10 )
         FCB(  9,I ) = 9000 + I
         FCB( 10,I ) = 10000 + I
         FCB( 11,I ) = 11000 + I
         FCB( 12,I ) = 12000 + I
         FCB( 13,I ) = '44434241'X
         FCB( 14,I ) = '5A595857'X
         FCB( 15,I ) = 1500 + I
   30 CONTINUE
C
C     ---- the call under test -------------------------------------------
      DIASEEN = 0
      CALL DBMDMP
      WRITE(6,900) DIASEEN
      STOP
  900 FORMAT('DBMDIA CALLED=',I3)
      END
C
C     ---- stub for DBMDIA -----------------------------------------------
      SUBROUTINE DBMDIA
      INTEGER DIASEEN
      COMMON / DRVDIA / DIASEEN
      DIASEEN = 1
      RETURN
      END
