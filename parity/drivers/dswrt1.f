      PROGRAM DSWRT1DR
C     Fixed-input driver for DSWRT1.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSWRT1 ( mds/dswrt1.f ) takes one dummy argument, IDATA(2), and
C     appends words to the in-memory data base buffer in /ZZZZZZ/.  It
C     calls DSWRNB, which calls DBMMGR(4) to flush the buffer to disk.
C     The real DBMMGR needs the whole GINO/DBM machinery, so the driver
C     supplies a no-op DBMMGR and links the real DSWRNB.  Everything
C     DSWRT1 and DSWRNB do to /ZZZZZZ/ and /DSIO/ is therefore the
C     reference code; only the disk flush is elided.
C
C     The DSIO constants are the ones DSIODD installs (mds/dsiodd.f).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dswrt1_drv parity/drivers/dswrt1.f \
C         vendor/nastran95/mds/dswrt1.f vendor/nastran95/mds/dswrnb.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
C     DSWRT1 declares IDATA(2) but copies up to NWORDS words out of it,
C     so the actual argument is sized for the largest case.
      INTEGER IDATA( 8 )
      INTEGER K, J
      INTEGER NLW(5), NNB(5), NIB(5), NIE(5)
C     LWORDS, NBLOCK, IBLOCK and IEOR for each case.
      DATA NLW / -1, 0, 3, 3, 2 /
      DATA NNB /  1, 2, 1, 2, 1 /
      DATA NIB /  1, 1, 1, 1, 1 /
      DATA NIE /  0, 0, 0, 0, 1 /
      EXTERNAL DSWRT1
C
      DO 1 J = 1, 8
         IDATA( J ) = 111 * J
    1 CONTINUE
C
      DO 200 K = 1, 5
C        ---- reset the DSIO constants and the buffer -------------------
         LHALF  = 16
         MASKH1 = 'FFFF0000'X
         MASKH2 = '0000FFFF'X
         MASKE1 = 'FF000000'X
         MASKE2 = '00FF0000'X
         MASKE3 = '0000FF00'X
         MASKE4 = '000000FF'X
         MASKQ1 = MASKE1
         MASKQ2 = MASKE2
         MASKQ3 = MASKE3
         MASKQ4 = MASKE4
         IDSX   = '00EE0000'X
         IDSP   = '000E0000'X
         IDSC   = '000C0000'X
         IDSRH  = '11000000'X
         IDSRT  = '77000000'X
         IDSSB  = '22000000'X
         IDSSE  = '7F000000'X
         IDSEB  = 'EB000000'X
         IDSEF  = 'EF000000'X
         NBUFF  = 20
         NWORDS = 4
         LWORDS = NLW( K )
         IBLOCK = NIB( K )
         NBLOCK = NNB( K )
         IEOR   = NIE( K )
         IFILEX = 1
         INDBAS = 1
         INDCLR = 6
         INDCBP = 6
         DO 10 J = 1, 40
            IBASE( J ) = 0
   10    CONTINUE
         DO 11 J = 1, 17
            FCB( J, 1 ) = 0
   11    CONTINUE
         FCB( 4, 1 ) = 7
C        Seed the buffer with recognisable words.
         DO 12 J = 1, 4
            IBASE( 6 + J ) = 900 + J
   12    CONTINUE
C
         WRITE(6,900) K, LWORDS, NBLOCK, IBLOCK, IEOR
         CALL DSWRT1( IDATA )
         WRITE(6,901) LWORDS, NWORDS, INDCLR, INDCBP, NBLOCK, IEOR
         DO 20 J = 1, 24, 8
            WRITE(6,902) J, ( IBASE( J + I - 1 ), I = 1, 8 )
   20    CONTINUE
  200 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' LWORDS=',I3,' NBLOCK=',I2,' IBLOCK=',I2,
     &       ' IEOR=',I2)
  901 FORMAT('  OUT LWORDS=',I3,' NWORDS=',I3,' INDCLR=',I3,' INDCBP=',I3,
     &       ' NBLOCK=',I2,' IEOR=',I2)
  902 FORMAT('  IBASE(',I3,')=',8(1X,Z8.8))
      END
C
C     ---- no-op disk flush ---------------------------------------------
      SUBROUTINE DBMMGR ( OPCODE )
      INTEGER OPCODE
      RETURN
      END
