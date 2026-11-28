C     parity/drivers/open.f -- fixed-input driver for mds/open.f
C
C     Exercises every branch of SUBROUTINE OPEN(*,NAMFIL,BUFF,OP) with
C     deterministic, fixed-format output only.
C
C     Build (from the repo root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/open_drv parity/drivers/open.f \
C         vendor/nastran95/mds/open.f \
C         vendor/nastran95/mds/dsiodd.f
C
C     DSIODD (the IDS* markers and the MASK* masks) is the real module
C     linked from the pinned baseline.  GETURN, QOPEN, EOF, CLOSE and
C     BCKREC are separate modules and are stubbed below as separate program
C     units, exactly as the Rust port models them with the OpenCalls trait.
C     Each stub records its arguments so the driver can prove which arm of
C     OPEN ran and in what order.
C
C     Cases:
C       1  GETURN returns IFILEX=0 -> RETURN 1
C       2  OP=1 -> the label-80 normal open, FCB(16/17) zeroed
C       3  OP=3 -> the label-80 normal open, FCB(16/17) untouched
C       4  OP=0, NBLOCK+NLR<=7, OP<>-2 -> the label-11 fall-through to 80
C       5  OP=-2, NBLOCK+NLR<=7 -> the label-11 RETURN
C       6  OP=0, NBLOCK+NLR>7, IPRVOP=0 -> the label-12 -> 11 -> 80 arm
C       7  OP=0, NBLOCK+NLR>7, IPRVOP<>0 -> the EOF/CLOSE/reopen arm
C       8  OP=-2, NBLOCK+NLR>7, IPRVOP<>0 -> the EOF/CLOSE arm, RETURN
C       9  OP=2, NBLOCK+NLR>7, IPRVOP<>0 -> the reopen arm with BCKREC
C
      PROGRAM OPENRV
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / SYSTEM / ISYSTM( 157 )
      COMMON / DRVOP / NGET, NQOP, NEOF, NCLS, NBCK, QOP( 4, 8 ), QN,
     &                 CLOP( 8 ), CLN, EOFCNT, BCKCNT, GETN, FAIL
      INTEGER  BUFF( 10 )
      INTEGER  CASE, I, J, IRET, OP, NAMFIL
      INTEGER  NGET, NQOP, NEOF, NCLS, NBCK, QOP, QN, CLOP, CLN
      INTEGER  EOFCNT, BCKCNT, GETN, FAIL

      DO 950 CASE = 1, 9

C       ---- reset the /DBM/, /FCB/ and /DSIO/ state ----------------------
      DO 5 I = 1, 700000
         IBASE( I ) = 0
5     CONTINUE
      DO 6 I = 1, 17
         DO 6 J = 1, 89
            FCB( I, J ) = 0
6     CONTINUE
      DO 7 I = 1, 4
         DO 7 J = 1, 8
            QOP( I, J ) = 0
7     CONTINUE
      DO 8 I = 1, 8
         CLOP( I ) = 0
8     CONTINUE
      NGET  = 0
      NQOP  = 0
      NEOF  = 0
      NCLS  = 0
      NBCK  = 0
      QN    = 0
      CLN   = 0
      EOFCNT = 0
      BCKCNT = 0
      GETN  = 0
      FAIL  = 0
      DO 9 I = 1, 10
         BUFF( I ) = 0
9     CONTINUE

      ISYSTM( 1 ) = 1000
      IFILEX = 0
      NBLOCK = 1
      NLR    = 0
      IPRVOP = 0
      LASNAM = 0
      FCB( 16, 1 ) = 41
      FCB( 17, 1 ) = 42

      NAMFIL = 300
      OP     = 0

      IF ( CASE .EQ. 1 ) THEN
         OP = 1
         FAIL = 1
      END IF
      IF ( CASE .EQ. 2 ) THEN
         OP = 1
      END IF
      IF ( CASE .EQ. 3 ) THEN
         OP = 3
      END IF
      IF ( CASE .EQ. 4 ) THEN
         OP = 0
         NBLOCK = 3
         NLR = 4
      END IF
      IF ( CASE .EQ. 5 ) THEN
         OP = -2
         NBLOCK = 3
         NLR = 4
      END IF
      IF ( CASE .EQ. 6 ) THEN
         OP = 0
         NBLOCK = 5
         NLR = 4
         IPRVOP = 0
      END IF
      IF ( CASE .EQ. 7 ) THEN
         OP = 0
         NBLOCK = 5
         NLR = 4
         IPRVOP = 1
      END IF
      IF ( CASE .EQ. 8 ) THEN
         OP = -2
         NBLOCK = 5
         NLR = 4
         IPRVOP = 1
      END IF
      IF ( CASE .EQ. 9 ) THEN
         OP = 2
         NBLOCK = 5
         NLR = 4
         IPRVOP = 1
      END IF

      IRET = 0
      CALL OPEN ( *100, NAMFIL, BUFF, OP )
      GO TO 300
100   IRET = 1
300   CONTINUE

      WRITE( 6, 900 ) CASE, IRET, IFILEX, NBLOCK, NLR, IPRVOP, LASNAM
      WRITE( 6, 901 ) NGET, NQOP, NEOF, NCLS, NBCK
      WRITE( 6, 902 ) FCB( 16, 1 ), FCB( 17, 1 )
      WRITE( 6, 903 ) ( ( QOP( I, J ), I = 1, 4 ), J = 1, 8 )
      WRITE( 6, 904 ) ( CLOP( J ), J = 1, 8 )

900   FORMAT('CASE',I2,1X,6I8)
901   FORMAT('CNT ',5I8)
902   FORMAT('FCB ',2I8)
903   FORMAT('QOP ',32I8)
904   FORMAT('CLO ',8I8)

950   CONTINUE
      STOP
      END

C     ---- stub for GETURN -----------------------------------------------
C     Case 1 makes the first GETURN fail so OPEN takes RETURN 1.
      SUBROUTINE GETURN ( XNAME )
      INCLUDE 'DSIOF.COM'
      COMMON / DRVOP / NGET, NQOP, NEOF, NCLS, NBCK, QOP( 4, 8 ), QN,
     &                 CLOP( 8 ), CLN, EOFCNT, BCKCNT, GETN, FAIL
      INTEGER XNAME
      INTEGER  NGET, NQOP, NEOF, NCLS, NBCK, QOP, QN, CLOP, CLN
      INTEGER  EOFCNT, BCKCNT, GETN, FAIL
      NGET = NGET + 1
      GETN = GETN + 1
      IF ( FAIL .NE. 0 ) THEN
         IFILEX = 0
      ELSE
         IFILEX = 1
      END IF
      RETURN
      END

C     ---- stub for QOPEN ------------------------------------------------
      SUBROUTINE QOPEN ( *, NAMFIL, BUFF, IOP )
      INCLUDE 'DSIOF.COM'
      COMMON / DRVOP / NGET, NQOP, NEOF, NCLS, NBCK, QOP( 4, 8 ), QN,
     &                 CLOP( 8 ), CLN, EOFCNT, BCKCNT, GETN, FAIL
      INTEGER NAMFIL, BUFF( 10 ), IOP
      INTEGER  NGET, NQOP, NEOF, NCLS, NBCK, QOP, QN, CLOP, CLN
      INTEGER  EOFCNT, BCKCNT, GETN, FAIL
      NQOP = NQOP + 1
      QN   = QN + 1
      IF ( QN .LE. 8 ) THEN
         QOP( 1, QN ) = NAMFIL
         QOP( 2, QN ) = IOP
         QOP( 3, QN ) = IFILEX
         QOP( 4, QN ) = NBLOCK
      END IF
      RETURN
      END

C     ---- stub for EOF --------------------------------------------------
      SUBROUTINE EOF ( NAMFIL )
      COMMON / DRVOP / NGET, NQOP, NEOF, NCLS, NBCK, QOP( 4, 8 ), QN,
     &                 CLOP( 8 ), CLN, EOFCNT, BCKCNT, GETN, FAIL
      INTEGER NAMFIL
      INTEGER  NGET, NQOP, NEOF, NCLS, NBCK, QOP, QN, CLOP, CLN
      INTEGER  EOFCNT, BCKCNT, GETN, FAIL
      NEOF = NEOF + 1
      EOFCNT = EOFCNT + 1
      RETURN
      END

C     ---- stub for CLOSE ------------------------------------------------
      SUBROUTINE CLOSE ( FILE, IOP )
      COMMON / DRVOP / NGET, NQOP, NEOF, NCLS, NBCK, QOP( 4, 8 ), QN,
     &                 CLOP( 8 ), CLN, EOFCNT, BCKCNT, GETN, FAIL
      INTEGER FILE, IOP
      INTEGER  NGET, NQOP, NEOF, NCLS, NBCK, QOP, QN, CLOP, CLN
      INTEGER  EOFCNT, BCKCNT, GETN, FAIL
      NCLS = NCLS + 1
      CLN  = CLN + 1
      IF ( CLN .LE. 8 ) CLOP( CLN ) = IOP
      RETURN
      END

C     ---- stub for BCKREC -----------------------------------------------
      SUBROUTINE BCKREC ( NAMFIL )
      COMMON / DRVOP / NGET, NQOP, NEOF, NCLS, NBCK, QOP( 4, 8 ), QN,
     &                 CLOP( 8 ), CLN, EOFCNT, BCKCNT, GETN, FAIL
      INTEGER NAMFIL
      INTEGER  NGET, NQOP, NEOF, NCLS, NBCK, QOP, QN, CLOP, CLN
      INTEGER  EOFCNT, BCKCNT, GETN, FAIL
      NBCK = NBCK + 1
      BCKCNT = BCKCNT + 1
      RETURN
      END
