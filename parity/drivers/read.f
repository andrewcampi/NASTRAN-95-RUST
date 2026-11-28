C     parity/drivers/read.f -- fixed-input driver for mds/read.f
C
C     Exercises every branch of SUBROUTINE READ ( *, *, FILE, IDATA, N,
C     IEORFL, M ) with deterministic, fixed-format output only.
C
C     Build (from the repo root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/read_drv parity/drivers/read.f \
C         vendor/nastran95/mds/read.f \
C         vendor/nastran95/mds/dsiodd.f \
C         vendor/nastran95/mds/dsskrc.f \
C         vendor/nastran95/mds/dssdcb.f
C
C     DSIODD (the IDS* markers and the MASK* masks), DSSKRC and DSSDCB are
C     real modules linked from the pinned baseline.  DSGEFL, DSMSG, DBMLBK,
C     DSRDNB and DSRDMB are separate modules and are stubbed below as
C     separate program units, exactly as the Rust port models them with the
C     ReadCalls trait.  The DSGEFL stub loads /DBM/ from a fixed table so
C     INDBAS/INDCLR/INDCBP are fixed numbers rather than real machine
C     addresses; the DSRDNB stub is the real body with DBMMGR(5) reduced to
C     the one FCB(4,IFILEX) read READ depends on.
C
C     Cases:
C       1  IPRVOP<>0 -> DSMSG(4), then a full copy of NWORDS words
C       2  ID=IDSEB, LASBLK>NBLOCK -> DSRDNB, then the copy
C       3  ID=IDSEB, LASBLK<=NBLOCK -> IRETRN=1, RETURN 1
C       4  ID=IDSEF -> the label-40 arm, RETURN 1
C       5  unknown ID -> DSMSG(105), then the label-40 arm
C       6  IREQ>IWORDS -> the label-80 DSRDMB arm
C       7  NWORDS<=0 -> the label-70 arm, INDCBP += IREQ
C       8  IEOR<>0 -> the DSSKRC resync arm
C
      PROGRAM READRV
      INCLUDE 'DSIOF.COM'
      INCLUDE 'GINOX.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / SYSTEM / ISYSBF, DUM1( 77 ), IDIAG, DUM2( 21 )
      COMMON / DRVGE / GEBAS, GECBP, GECLR, GEFIL, GEBLK, GELAS
      COMMON / DRVWR / NMSG, NRDNB, NRDMB
      INTEGER  IDATA( 3 )
      INTEGER  CASE, I, J, IRET, M, N, IEORFL, FILE

      DO 950 CASE = 1, 8

C       ---- reset the /DBM/, /FCB/ and /ZZZZZZ/ state -------------------
      DO 5 I = 1, 700000
         IBASE( I ) = 0
5     CONTINUE
      DO 6 I = 1, 17
         DO 6 J = 1, 89
            FCB( I, J ) = 0
6     CONTINUE
      NMSG  = 0
      NRDNB = 0
      NRDMB = 0
      IDATA( 1 ) = 0
      IDATA( 2 ) = 0
      IDATA( 3 ) = 0
      M = 0

      ISYSBF = 1000
      IDIAG  = 0
      IFILEX = 1
      NBLOCK = 1
      NBUFF  = 996
      IPRVOP = 0
      CALL DSIODD

      GEBAS = 201
      GECBP = 206
      GECLR = 206
      GEFIL = 1
      GEBLK = 1
      GELAS = 1

      FILE   = 300
      N      = 3
      IEORFL = 0

      IBASE( 207 ) = 111
      IBASE( 208 ) = 222
      IBASE( 209 ) = 333

      IF ( CASE .EQ. 1 ) THEN
         IPRVOP = 1
         IBASE( 206 ) = IDSRH + 3
      END IF
      IF ( CASE .EQ. 2 ) THEN
         IBASE( 206 ) = IDSEB
         GELAS = 5
         N = 2
      END IF
      IF ( CASE .EQ. 3 ) THEN
         IBASE( 206 ) = IDSEB
         GELAS = 1
      END IF
      IF ( CASE .EQ. 4 ) THEN
         IBASE( 206 ) = IDSEF
      END IF
      IF ( CASE .EQ. 5 ) THEN
         IBASE( 206 ) = '55000000'X
      END IF
      IF ( CASE .EQ. 6 ) THEN
         IBASE( 206 ) = IDSRH + 2
         N = 5
      END IF
      IF ( CASE .EQ. 7 ) THEN
         IBASE( 206 ) = IDSRH + 2
         N = 0
      END IF
      IF ( CASE .EQ. 8 ) THEN
         IBASE( 206 ) = IDSRH + 2
         N = 2
         IEORFL = 1
         IBASE( 209 ) = IDSRT + IDSC
      END IF

      IRET = 0
      CALL READ ( *100, *200, FILE, IDATA, N, IEORFL, M )
      GO TO 300
100   IRET = 1
      GO TO 300
200   IRET = 2
300   CONTINUE

      WRITE( 6, 900 ) CASE, IRET, INDCLR, INDCBP, NBLOCK, IFILEX
      WRITE( 6, 901 ) NMSG, NRDNB, NRDMB, M
      WRITE( 6, 902 ) IDATA( 1 ), IDATA( 2 )
      WRITE( 6, 903 ) ( IBASE( I ), I = 201, 215 )

900   FORMAT('CASE',I2,1X,5I8)
901   FORMAT('CNT ',4I8)
902   FORMAT('DAT ',2I8)
903   FORMAT('IB  ',15(1X,Z8.8))

950   CONTINUE
      STOP
      END

C     ---- stub for DSGEFL -----------------------------------------------
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / DRVGE / GEBAS, GECBP, GECLR, GEFIL, GEBLK, GELAS
      IFILEX = GEFIL
      INDBAS = GEBAS
      INDCBP = GECBP
      INDCLR = GECLR
      NBLOCK = GEBLK
      LASNAM = NAME
      RETURN
      END

C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( MSGID )
      COMMON / DRVWR / NMSG, NRDNB, NRDMB
      INTEGER MSGID
      NMSG = NMSG + 1
      RETURN
      END

C     ---- stub for DBMLBK -----------------------------------------------
      SUBROUTINE DBMLBK ( LASBLK )
      COMMON / DRVGE / GEBAS, GECBP, GECLR, GEFIL, GEBLK, GELAS
      INTEGER LASBLK
      LASBLK = GELAS
      RETURN
      END

C     ---- stub for DSRDNB -----------------------------------------------
C     The real body, with DBMMGR(5) reduced to the one FCB(4,IFILEX) read
C     READ depends on.  The stub also plants the next record header so the
C     driver's case 2 reaches the copy arm.
      SUBROUTINE DSRDNB
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / DRVWR / NMSG, NRDNB, NRDMB
      NRDNB = NRDNB + 1
      NBLOCK = FCB( 4, IFILEX )
      INDCLR = INDBAS + 5
      INDCBP = INDCLR
      LCW    = IBASE( INDBAS+4 )
      IBLK   = IBASE( INDBAS+3 )
      IBASE( INDCLR ) = IDSRH + 2
      RETURN
      END

C     ---- stub for DSRDMB -----------------------------------------------
      SUBROUTINE DSRDMB ( IDATA, M )
      COMMON / DRVWR / NMSG, NRDNB, NRDMB
      INTEGER IDATA( 2 ), M
      NRDMB = NRDMB + 1
      M = 1
      RETURN
      END
