      PROGRAM ZBLPKIDR
C     Fixed-input driver for ZBLPKI ( mds/zblpki.f ).
C
C       SUBROUTINE ZBLPKI
C       COMMON / ZBLPKX / A(4), I
C       IBLKA(15) = I
C       ITYPIN = IBLKA( 13 )
C       NWORDS = NWRDEL( ITYPIN )
C       IF ( IBLKA( 2 ) .GE. 3 ) GO TO 5
C       INCCNT = 1
C       GO TO 8
C  5    INCCNT = 2
C  8    CONTINUE
C       DO 10 K = 1, NWORDS
C       IF ( A( K ) .NE. 0 ) GO TO 20
C 10    CONTINUE
C       GO TO 7000
C 20    IF ( IBLKA( 4 ) .EQ. 0 ) GO TO 35
C       NEXROW = IBLKA( 4 ) + IBLKA( 7 )
C       ICROW  = IBLKA( 15 )
C       IF ( ICROW .GE. NEXROW ) GO TO 30
C       CALL DSMSG1( IBLKA )
C       CALL DSMSG( 119 )
C 30    IF ( ICROW .EQ. NEXROW ) GO TO 40
C       CALL ENDPUT( IBLKA )
C       CALL PUTSTR( IBLKA )
C       IBLKA( 7 ) = 0
C 35    ICROW = IBLKA( 15 )
C       IBLKA( 4 ) = ICROW
C 40    INDEX  = ( IBLKA( 5 ) - 1  ) * IBLKA( 14 ) + 1
C       IF ( ITYPIN .NE. IBLKA(2) ) GO TO 100
C       DO 50 KK = 1, NWORDS
C       IBASE( INDEX + KK - 1 ) = A( KK )
C 50    CONTINUE
C       GO TO 200
C 100   CALL DSUPKC ( ITYPIN, IBLKA( 2 ), A, IBASE( INDEX ) )
C 200   CONTINUE
C       IBLKA( 5 ) = IBLKA( 5 ) + INCCNT
C       IBLKA( 7 ) = IBLKA( 7 ) + 1
C       IBLKA(10 ) = IBLKA(10 ) + IBLKA( 11 )
C       IF ( IBLKA( 6 ) .GT. IBLKA( 7 ) ) GO TO 7000
C       CALL ENDPUT( IBLKA )
C       CALL PUTSTR( IBLKA )
C       IBLKA( 4 ) = 0
C       IBLKA( 7 ) = 0
C 7000  RETURN
C
C     DSMSG1, DSMSG, ENDPUT, PUTSTR and DSUPKC are stubbed below.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).
C
C     CASE 1: all A zero -> early return, IBLKA untouched.
C     CASE 2: IBLKA(4)=0, type match -> write through IBASE.
C     CASE 3: IBLKA(4)!=0, ICROW == NEXROW -> write, no flush.
C     CASE 4: IBLKA(4)!=0, ICROW > NEXROW -> DSMSG 119, flush.
C     CASE 5: type mismatch -> DSUPKC.
C     CASE 6: end of record -> flush, IBLKA(4)=0, IBLKA(7)=0.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I build/nastran95/mds \
C         -o /tmp/zblpki_drv parity/drivers/zblpki.f \
C         build/nastran95/mds/zblpki.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / ZBLPKX / A(4), I
      INTEGER A
      INTEGER K, KK
      INTEGER MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN
      INTEGER DUPIN, DUPOUT, DUPSEEN
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN,
     *                 DUPIN, DUPOUT, DUPSEEN
      EXTERNAL ZBLPKI
C
      DO 20 K = 1, 6
         DO 5 KK = 1, 15
            IBLKA( KK ) = 0
    5    CONTINUE
         DO 6 KK = 1, 4
            A( KK ) = 0
    6    CONTINUE
         DO 7 KK = 1, 700000
            IBASE( KK ) = 0
    7    CONTINUE
         NWRDEL( 1 ) = 1
         NWRDEL( 2 ) = 2
         NWRDEL( 3 ) = 2
         NWRDEL( 4 ) = 4
C
C        Common setup: type 2, 2 words per element.
         IBLKA( 2 ) = 2
         IBLKA( 5 ) = 1
         IBLKA( 6 ) = 9
         IBLKA( 11 ) = 1
         IBLKA( 13 ) = 2
         IBLKA( 14 ) = 10
         IBLKA( 15 ) = 1
         A( 1 ) = 11
         A( 2 ) = 22
C
         IF ( K .EQ. 1 ) THEN
            A( 1 ) = 0
            A( 2 ) = 0
         ELSE IF ( K .EQ. 2 ) THEN
            IBLKA( 4 ) = 0
            IBLKA( 7 ) = 0
         ELSE IF ( K .EQ. 3 ) THEN
            IBLKA( 4 ) = 1
            IBLKA( 7 ) = 0
            IBLKA( 15 ) = 1
         ELSE IF ( K .EQ. 4 ) THEN
            IBLKA( 4 ) = 5
            IBLKA( 7 ) = 0
            IBLKA( 15 ) = 1
         ELSE IF ( K .EQ. 5 ) THEN
            IBLKA( 4 ) = 0
            IBLKA( 7 ) = 0
            IBLKA( 13 ) = 3
         ELSE IF ( K .EQ. 6 ) THEN
            IBLKA( 4 ) = 0
            IBLKA( 7 ) = 0
            IBLKA( 6 ) = 1
         END IF
C
         I       = 1
         MSG1SEEN = -999
         MSGSEEN  = -999
         ENDSEEN  = -999
         PUTSEEN  = -999
         DUPIN    = -999
         DUPOUT   = -999
         DUPSEEN  = -999
         CALL ZBLPKI
         WRITE(6,900) K, IBLKA( 4 ), IBLKA( 5 ), IBLKA( 7 ), IBLKA( 10 )
         WRITE(6,901) IBASE( 1 ), IBASE( 2 ), IBASE( 3 )
         WRITE(6,902) MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN
         WRITE(6,903) DUPIN, DUPOUT, DUPSEEN
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' B4=',I4,' B5=',I4,' B7=',I4,' B10=',I4)
  901 FORMAT('BAS ',3I6)
  902 FORMAT('MSG ',4I6)
  903 FORMAT('DUP ',3I6)
      END
C
C     ---- stub for DSMSG1 -----------------------------------------------
      SUBROUTINE DSMSG1 ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN
      INTEGER DUPIN, DUPOUT, DUPSEEN
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN,
     *                 DUPIN, DUPOUT, DUPSEEN
      MSG1SEEN = BLOCK( 4 )
      RETURN
      END
C
C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER IFLAG
      INTEGER MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN
      INTEGER DUPIN, DUPOUT, DUPSEEN
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN,
     *                 DUPIN, DUPOUT, DUPSEEN
      MSGSEEN = IFLAG
      RETURN
      END
C
C     ---- stub for ENDPUT -----------------------------------------------
      SUBROUTINE ENDPUT ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN
      INTEGER DUPIN, DUPOUT, DUPSEEN
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN,
     *                 DUPIN, DUPOUT, DUPSEEN
      ENDSEEN = BLOCK( 5 )
      RETURN
      END
C
C     ---- stub for PUTSTR -----------------------------------------------
      SUBROUTINE PUTSTR ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN
      INTEGER DUPIN, DUPOUT, DUPSEEN
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN,
     *                 DUPIN, DUPOUT, DUPSEEN
      PUTSEEN = BLOCK( 7 )
      RETURN
      END
C
C     ---- stub for DSUPKC -----------------------------------------------
      SUBROUTINE DSUPKC ( ITYPIN, ITYPOT, IN, OUT )
      INTEGER ITYPIN, ITYPOT, IN( 4 ), OUT
      INTEGER MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN
      INTEGER DUPIN, DUPOUT, DUPSEEN
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, ENDSEEN, PUTSEEN,
     *                 DUPIN, DUPOUT, DUPSEEN
      DUPIN  = ITYPIN
      DUPOUT = ITYPOT
      OUT    = IN( 1 ) + IN( 2 )
      DUPSEEN = OUT
      RETURN
      END
