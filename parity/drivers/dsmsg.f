      PROGRAM DSMSGDR
C     Fixed-input driver for DSMSG.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSMSG ( mds/dsmsg.f ) is the GINO/MDS I/O diagnostic reporter.  It
C     has one dummy argument, IFLAG, and dispatches on it:
C
C         CALL FNAME ( NAME, XNAME )
C         IF ( XNAME( 1 ) .NE. 0 ) GO TO 4
C         XNAME( 1 ) = BLANK
C         XNAME( 2 ) = BLANK
C       4 CONTINUE
C         IF ( IABS(IFLAG) .EQ. 777 ) GO TO 7770
C         IF ( IFLAG .NE. 1 .AND. IFLAG .NE. 2 .AND. IFLAG .NE. 8 )
C        C      WRITE( IWR, 5 ) IFLAG
C         IF ( IFLAG .GT. 100 ) GO TO 1000
C         GO TO ( 10, 20, 30, 40, 50, 60, 70, 80, 90 ),IFLAG
C
C     IFLAG 1, 2 and 8 report on LOUT and return through 90000; every
C     other in-range value falls into the 7000 diagnostic dump and then
C     into 99999 CALL MESAGE( -61, 0, 0 ), which is fatal.  IFLAG 777
C     takes the 7770 dump and returns.
C
C     The dump helpers DBMDIA / DSHXDP / DSHXDD and the fatal-exit
C     routine MESAGE are outside this ticket's module set, so the driver
C     supplies deterministic stubs for them and links the real FNAME
C     ( mis/fname.f ) so the XNAME values are genuine.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dsmsg_drv parity/drivers/dsmsg.f \
C         vendor/nastran95/mds/dsmsg.f vendor/nastran95/mis/fname.f
C
      INCLUDE 'DSIOF.COM'
      COMMON / DSIO   / MSSOFT
      INCLUDE 'GINOX.COM'
      COMMON / LOGOUT / LOUT
      INCLUDE 'XNSTRN.COM'
      COMMON / DDIOSV / IFLPOS(2,MAXPRI)
      COMMON / SOFCOM / NFILES,FILNAM(10),FILSIZ(10)
      COMMON / SYS    / BLKSIZ,DIRSIZ,SUPSIZ,AVBLKS,HIBLK
      COMMON / SYSTEM / ISYSTM(175)
      COMMON / XFIST / LFIST, NFIST, IFIST( 100 )
      COMMON / XFIAT / IFIAT( 643 )
      INTEGER XNAME(2), BLANK
      INTEGER FILNAM,FILSIZ,BLKSIZ,DIRSIZ,SUPSIZ,AVBLKS,HIBLK
      INTEGER GINO(52)
      EQUIVALENCE ( IEOR, GINO(1) )
      EQUIVALENCE (ISYSTM(  2), IWR   ),
     *            (ISYSTM(151), NLLOG ),
     *            (ISYSTM(152), LOGLIN)
      INTEGER IFLAG, K, J, SECTION
      DATA BLANK / 1H /
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
      DO 6 K = 1, 643
         IFIAT( K ) = 0
    6 CONTINUE
      DO 7 K = 1, 100
         IFIST( K ) = 0
    7 CONTINUE
      DO 8 J = 1, MAXFCB
         DO 8 K = 1, 17
            FCB( K, J ) = 0
    8 CONTINUE
      DO 10 J = 1, MAXFCB
         FCB( 13, J ) = BLANK
         FCB( 14, J ) = BLANK
   10 CONTINUE
      DO 9 J = 1, NUMFCB
         DO 9 K = 1, 3
            MDSFCB( K, J ) = 0
    9 CONTINUE
      DO 11 K = 1, 175
         ISYSTM( K ) = 0
   11 CONTINUE
      DO 12 K = 1, 10
         FILNAM( K ) = 0
         FILSIZ( K ) = 0
   12 CONTINUE
      DO 13 J = 1, MAXPRI
         IFLPOS( 1, J ) = 0
         IFLPOS( 2, J ) = 0
   13 CONTINUE
C
C     ---- zero every /DSIO/ member (no uninitialized values) --------
      IEOR   = 0
      IOERR  = 0
      IPRVOP = 0
      IRETRN = 0
      IRWORD = 0
      IDATAD = 0
      IDSN   = 0
      LCW    = 0
      LWORDS = 0
      MASKH1 = 0
      MASKH2 = 0
      MASKE1 = 0
      MASKE2 = 0
      MASKE3 = 0
      MASKE4 = 0
      MAXDSN = 0
      NWORDS = 0
      NBUFF  = 0
      IOBLK  = 0
      NBFZ   = 0
      NLR    = 0
      MASKQ1 = 0
      MASKQ2 = 0
      MASKQ3 = 0
      MASKQ4 = 0
      IDSX   = 0
      IDSP   = 0
      IDSC   = 0
      IDSRH  = 0
      IDSRT  = 0
      IDSSB  = 0
      IDSSE  = 0
      IDSCH  = 0
      IDSCT  = 0
      IDSSH  = 0
      IDSST  = 0
      IDSSD  = 0
      IDSEB  = 0
      IDSEF  = 0
      IBLOCK = 0
      LASNAM = 0
      MCBMAS = 0
      MULQ1  = 0
      MULQ2  = 0
      MULQ3  = 0
      LHALF  = 0
      LENDSP = 0
      LENWPB = 0
      NWRDEL( 1 ) = 0
      NWRDEL( 2 ) = 0
      NWRDEL( 3 ) = 0
      NWRDEL( 4 ) = 0
C
C     ---- fixed control words ----------------------------------------
      IWR    = 6
      LOUT   = 6
      NLLOG  = 0
      LOGLIN = 0
      IOCODE = 3
      IFILEX = 1
      IDSN   = 2
      NBLOCK = 4
      INDBAS = 1
      NFILES = 0
      BLKSIZ = 0
      MSSOFT = 0
C
C     ---- /XFIST/ so that FNAME resolves NAME -------------------------
C     FNAME indexes FIST(3) as IFIST(1) and FIST(4) as IFIST(2).
      LFIST = 0
      NFIST = 1
      IFIST( 1 ) = 0
      IFIST( 2 ) = 0
C
      DO 200 SECTION = 1, 2
C       Section 1: NAME is absent from /XFIST/, so FNAME returns the
C       ' (NO' / 'NE) ' placeholder and XNAME( 1 ) is non-zero.
C       Section 2: NAME is present with a non-positive index, so FNAME
C       returns NAME( 1 ) = 0 and DSMSG blanks both halves of XNAME.
         IF ( SECTION .EQ. 1 ) THEN
            NAME = 42
            IFIST( 1 ) = 43
         ELSE
            NAME = 0
            IFIST( 1 ) = 0
         END IF
         WRITE(6,900) SECTION, NAME
         IF ( SECTION .EQ. 1 ) THEN
C           ---- LOUT paths and the 99999 MESAGE paths (no dump) ----
            DO 100 K = 1, 9
               IF ( K .EQ. 4 .OR. K .EQ. 7 ) GO TO 100
               IFLAG = K
               WRITE(6,901) IFLAG
               CALL DSMSG ( IFLAG )
  100       CONTINUE
C           ---- the 7000 dump paths, one per distinct format ----
            IFLAG = 4
            WRITE(6,901) IFLAG
            CALL DSMSG ( IFLAG )
            IFLAG = 7
            WRITE(6,901) IFLAG
            CALL DSMSG ( IFLAG )
            IFLAG = 102
            WRITE(6,901) IFLAG
            CALL DSMSG ( IFLAG )
C           ---- the 7770 dump path, which returns cleanly ----
            IFLAG = 777
            WRITE(6,901) IFLAG
            CALL DSMSG ( IFLAG )
         ELSE
            IFLAG = 1
            WRITE(6,901) IFLAG
            CALL DSMSG ( IFLAG )
            IFLAG = 2
            WRITE(6,901) IFLAG
            CALL DSMSG ( IFLAG )
            IFLAG = 8
            WRITE(6,901) IFLAG
            CALL DSMSG ( IFLAG )
         END IF
         WRITE(6,902) LOGLIN
  200 CONTINUE
      STOP
  900 FORMAT('SECTION',I2,1X,'NAME=',I6)
  901 FORMAT('CALL IFLAG=',I6)
  902 FORMAT('LOGLIN=',I6)
      END
C
C     ---- deterministic stubs for out-of-scope dump helpers -----------
      SUBROUTINE DSHXDD ( II, IARR, LEN )
      INTEGER IARR( * )
      WRITE( 6, 901 ) II, LEN
  901 FORMAT('DSHXDD',I5,I5)
      RETURN
      END
      SUBROUTINE DSHXDP ( IARR, LEN )
      INTEGER IARR( * )
      WRITE( 6, 901 ) LEN
  901 FORMAT('DSHXDP',I5)
      RETURN
      END
      SUBROUTINE DBMDIA
      WRITE( 6, 901 )
  901 FORMAT('DBMDIA')
      RETURN
      END
      SUBROUTINE MESAGE ( NO, PARM, NAME )
      INTEGER PARM, NAME( 2 )
      WRITE( 6, 901 ) NO, PARM
  901 FORMAT('MESAGE',I6,I6)
      RETURN
      END
