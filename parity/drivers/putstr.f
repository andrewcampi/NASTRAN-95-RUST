C     parity/drivers/putstr.f -- fixed-input driver for mds/putstr.f
C
C     Exercises every branch of SUBROUTINE PUTSTR ( BLOCK ) with
C     deterministic, fixed-format output only.
C
C     Build (from the repo root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/putstr_drv parity/drivers/putstr.f \
C         vendor/nastran95/mds/putstr.f \
C         vendor/nastran95/mds/dsiodd.f \
C         vendor/nastran95/mds/dssdcb.f
C
C     DSIODD (the IDS* constants and NWRDEL) and DSSDCB are real modules
C     linked from the pinned baseline.  DSGEFL and DSWRNB are separate
C     modules and are stubbed below as separate program units, exactly as
C     the Rust port models them with the PutstrCalls trait.  The DSGEFL
C     stub loads /DBM/ from a fixed table so INDBAS/INDCBP/INDCLR are
C     fixed numbers rather than real machine addresses; the DSWRNB stub is
C     the real body with DBMMGR reduced to the one FCB(4,IFILEX) read it
C     depends on.
C
C     Cases:
C       1  BLOCK(8)=-1, room available -> label 20, NLR<>0 -> IDSSD write
C       2  BLOCK(8)=-1, no room -> the DSWRNB flush at line 45
C       3  BLOCK(8)=0 -> the label-30 entry with BLOCK(11)/BLOCK(9)
C       4  NELM<1, IFLG=IDSX -> the label-40 arm without IDSP
C       5  NELM<1, IFLG<>IDSX -> the label-40 arm with IDSP
C       6  NLR=0 -> the label-70 arm skips the IDSSD write
C
      PROGRAM PUTDRV
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / SYSTEM / ISYSBF, DUM1( 77 ), IDIAG, DUM2( 21 )
      COMMON / DRVGE / GEBAS, GECBP, GECLR, GEFIL, GEBLK
      COMMON / DRVWR / NWR
      INTEGER  BLOCK( 15 )
      INTEGER  CASE, I, J

      DO 950 CASE = 1, 6

C       ---- reset the /DBM/, /FCB/ and /ZZZZZZ/ state -------------------
      DO 5 I = 1, 700000
         IBASE( I ) = 0
5     CONTINUE
      DO 6 I = 1, 17
         DO 6 J = 1, 89
            FCB( I, J ) = 0
6     CONTINUE
      DO 7 I = 1, 15
         BLOCK( I ) = 0
7     CONTINUE
      NWR = 0

      ISYSBF = 1000
      IDIAG  = 0
      IFILEX = 1
      NBLOCK = 0
      NBUFF  = 996
      CALL DSIODD

C       ---- per-case setup ---------------------------------------------
      GEBAS = 201
      GECBP = 206
      GECLR = 206
      GEFIL = 1
      GEBLK = 1

      BLOCK( 1 )  = 300
      BLOCK( 2 )  = 1
      BLOCK( 3 )  = 0
      BLOCK( 12 ) = 7
      BLOCK( 13 ) = 1

      IF ( CASE .EQ. 1 ) THEN
         BLOCK( 8 )  = -1
         BLOCK( 2 )  = 2
         GECBP       = 205
         GECLR       = 205
      END IF
      IF ( CASE .EQ. 2 ) THEN
         BLOCK( 8 )  = -1
         BLOCK( 2 )  = 4
         GECBP       = 1190
         GECLR       = 1190
      END IF
      IF ( CASE .EQ. 3 ) THEN
         BLOCK( 8 )  = 0
         BLOCK( 9 )  = IDSC
         BLOCK( 11 ) = 3
         BLOCK( 14 ) = 3
      END IF
      IF ( CASE .EQ. 4 ) THEN
         BLOCK( 8 )  = 0
         BLOCK( 9 )  = IDSX
         BLOCK( 11 ) = 3
         BLOCK( 14 ) = 6
         GECBP       = 1190
         GECLR       = 1195
      END IF
      IF ( CASE .EQ. 5 ) THEN
         BLOCK( 8 )  = 0
         BLOCK( 9 )  = IDSC
         BLOCK( 11 ) = 3
         BLOCK( 14 ) = 6
         GECBP       = 1190
         GECLR       = 1195
      END IF
      IF ( CASE .EQ. 6 ) THEN
         BLOCK( 8 )  = 0
         BLOCK( 9 )  = IDSC
         BLOCK( 11 ) = 3
         BLOCK( 14 ) = 1
         GECBP       = 204
         GECLR       = 204
      END IF

      CALL PUTSTR( BLOCK )

      WRITE( 6, 900 ) CASE, INDBAS, INDCBP, INDCLR, NBLOCK, IFILEX, NWR
      WRITE( 6, 901 ) ( BLOCK( I ), I = 1, 15 )
      WRITE( 6, 902 ) ( IBASE( I ), I = 201, 215 )
      WRITE( 6, 903 ) ( IBASE( I ), I = 1185, 1200 )

900   FORMAT('CASE',I2,1X,6I8)
901   FORMAT('BLK ',15(1X,Z8.8))
902   FORMAT('IB  ',15(1X,Z8.8))
903   FORMAT('IBH ',16(1X,Z8.8))

950   CONTINUE
      STOP
      END

C     ---- stub for DSGEFL -----------------------------------------------
C     Loads /DBM/ from the fixed /DRVGE/ table instead of from a real
C     file-control block.
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / DRVGE / GEBAS, GECBP, GECLR, GEFIL, GEBLK
      IFILEX = GEFIL
      INDBAS = GEBAS
      INDCBP = GECBP
      INDCLR = GECLR
      NBLOCK = GEBLK
      LASNAM = NAME
      RETURN
      END

C     ---- stub for DSWRNB -----------------------------------------------
C     The real body, with DBMMGR(4) reduced to the one FCB(4,IFILEX) read
C     PUTSTR depends on.
      SUBROUTINE DSWRNB
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / DRVWR / NWR
      NWR = NWR + 1
      IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
      NBLOCK  = FCB( 4, IFILEX )
      INDCLR  = INDBAS + 5
      IBASE( INDBAS+3 ) = NBLOCK
      INDCBP  = INDCLR
      RETURN
      END
