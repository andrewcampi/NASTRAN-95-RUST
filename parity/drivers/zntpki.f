      PROGRAM ZNTPKIDR
C     Fixed-input driver for ZNTPKI ( mds/zntpki.f ).
C
C       SUBROUTINE ZNTPKI
C       COMMON / ZNTPKX / A(4), I, IEOL, IENDRC
C       IRETRN = 0
C       I      = IBLKB( 4 )
C       INDEX  = ( IBLKB(5)-1 )*IBLKB(14) + 1 + IBLKB(7)*IBLKB(11)
C       ITYPOT = IBLKB( 13 )
C       IF ( ITYPOT .NE. IBLKB(2) ) GO TO 50
C       NUM = NWRDEL( ITYPOT )
C       DO 40 KK = 1, NUM
C       A( KK ) = IBASE( INDEX + KK - 1 )
C  40   CONTINUE
C       GO TO 70
C  50   CALL DSUPKC( IBLKB(2), ITYPOT, IBASE( INDEX ), A )
C  70   CONTINUE
C       IBLKB( 4 ) = IBLKB( 4 ) + 1
C       IBLKB( 7 ) = IBLKB( 7 ) + 1
C       IBLKB(10 ) = IBLKB( 4 )
C       IF ( IBLKB( 7 ) .LT. IBLKB( 6 ) ) GO TO 200
C       CALL ENDGET( IBLKB )
C       CALL GETSTR( *100, IBLKB )
C 100   IBLKB( 7 ) = 0
C 200   CONTINUE
C       IF ( IRETRN .NE. 0 ) GO TO 300
C       IEOL    = 0
C       IENDRC  = 0
C       GO TO 700
C 300   IEOL    = 1
C       IENDRC  = 1
C 700   RETURN
C
C     DSUPKC, ENDGET and GETSTR are stubbed below so the driver can
C     observe the arguments and drive the end-of-record path.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).
C
C     CASE 1: ITYPOT == IBLKB(2), no end-of-record -> A from IBASE.
C     CASE 2: ITYPOT != IBLKB(2), no end-of-record -> DSUPKC.
C     CASE 3: end-of-record, GETSTR normal return, IRETRN=0.
C     CASE 4: end-of-record, GETSTR alternate return, IRETRN=1.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I build/nastran95/mds \
C         -o /tmp/zntpki_drv parity/drivers/zntpki.f \
C         build/nastran95/mds/zntpki.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / ZNTPKX / A(4), I, IEOL, IENDRC
      INTEGER A
      INTEGER I, K, KK
      INTEGER TYP( 4 ), ALT( 4 )
      INTEGER DUPIN, DUPOUT, DUPVAL, DUPSEEN
      INTEGER ENDSEEN, GETSEEN, GETALT
      COMMON / DRVOP / DUPIN, DUPOUT, DUPVAL, DUPSEEN,
     *                 ENDSEEN, GETSEEN, GETALT
      EXTERNAL ZNTPKI
C
C     ---- fixed input ---------------------------------------------------
C     ITYPOT, GETSTR alternate-return flag, GETSTR IRETRN value.
      TYP( 1 ) = 2
      ALT( 1 ) = 0
C
      TYP( 2 ) = 3
      ALT( 2 ) = 0
C
      TYP( 3 ) = 2
      ALT( 3 ) = 0
C
      TYP( 4 ) = 2
      ALT( 4 ) = 1
C
      DO 20 K = 1, 4
         DO 5 KK = 1, 15
            IBLKB( KK ) = 0
    5    CONTINUE
         DO 6 KK = 1, 4
            A( KK ) = -999
    6    CONTINUE
         DO 7 KK = 1, 700000
            IBASE( KK ) = 0
    7    CONTINUE
         IBASE( 3 ) = 77
         IBASE( 4 ) = 88
         NWRDEL( 1 ) = 1
         NWRDEL( 2 ) = 2
         NWRDEL( 3 ) = 2
         NWRDEL( 4 ) = 4
C
         IBLKB( 2 ) = 2
         IBLKB( 4 ) = 5
         IBLKB( 5 ) = 1
         IBLKB( 6 ) = 9
         IBLKB( 7 ) = 2
         IBLKB( 11 ) = 1
         IBLKB( 13 ) = TYP( K )
         IBLKB( 14 ) = 10
C
C        CASE 3 and 4 force the end-of-record path.
         IF ( K .GE. 3 ) IBLKB( 6 ) = 3
C
         I       = -999
         IEOL    = -5
         IENDRC  = -6
         IRETRN  = 0
         DUPIN   = -999
         DUPOUT  = -999
         DUPVAL  = -999
         DUPSEEN = -999
         ENDSEEN = -999
         GETSEEN = -999
         GETALT  = ALT( K )
         CALL ZNTPKI
         WRITE(6,900) K, A( 1 ), A( 2 ), I, IEOL, IENDRC, IRETRN
         WRITE(6,901) IBLKB( 4 ), IBLKB( 7 ), IBLKB( 10 )
         WRITE(6,902) DUPIN, DUPOUT, DUPVAL, DUPSEEN
         WRITE(6,903) ENDSEEN, GETSEEN
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' A1=',I5,' A2=',I5,' I=',I5,' IEOL=',I5,
     *       ' IENDRC=',I5,' IRETRN=',I5)
  901 FORMAT('BLK ',3I6)
  902 FORMAT('DUP ',4I6)
  903 FORMAT('END ',2I6)
      END
C
C     ---- stub for DSUPKC -----------------------------------------------
      SUBROUTINE DSUPKC ( ITYPIN, ITYPOT, IN, OUT )
      INTEGER ITYPIN, ITYPOT, IN, OUT( 4 )
      INTEGER DUPIN, DUPOUT, DUPVAL, DUPSEEN
      INTEGER ENDSEEN, GETSEEN, GETALT
      COMMON / DRVOP / DUPIN, DUPOUT, DUPVAL, DUPSEEN,
     *                 ENDSEEN, GETSEEN, GETALT
      DUPIN   = ITYPIN
      DUPOUT  = ITYPOT
      DUPVAL  = IN
      OUT( 1 ) = 55
      OUT( 2 ) = 66
      DUPSEEN = OUT( 1 )
      RETURN
      END
C
C     ---- stub for ENDGET -----------------------------------------------
      SUBROUTINE ENDGET ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER DUPIN, DUPOUT, DUPVAL, DUPSEEN
      INTEGER ENDSEEN, GETSEEN, GETALT
      COMMON / DRVOP / DUPIN, DUPOUT, DUPVAL, DUPSEEN,
     *                 ENDSEEN, GETSEEN, GETALT
      ENDSEEN = BLOCK( 4 )
      RETURN
      END
C
C     ---- stub for GETSTR -----------------------------------------------
      SUBROUTINE GETSTR ( *, BLOCK )
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 )
      INTEGER DUPIN, DUPOUT, DUPVAL, DUPSEEN
      INTEGER ENDSEEN, GETSEEN, GETALT
      COMMON / DRVOP / DUPIN, DUPOUT, DUPVAL, DUPSEEN,
     *                 ENDSEEN, GETSEEN, GETALT
      GETSEEN = BLOCK( 7 )
      IF ( GETALT .NE. 0 ) THEN
         IRETRN = 1
         RETURN 1
      END IF
      RETURN
      END
