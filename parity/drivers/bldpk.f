      PROGRAM BLDPKDR
C     Fixed-input driver for BLDPK ( mds/bldpk.f ).
C
C       SUBROUTINE BLDPK ( ITYPIN, ITYPOT, FILE, BLOCK, IFLAG )
C       ITRAIL = IFLAG
C       ITYPI  = ITYPIN
C       ITYPO  = ITYPOT
C       NAME   = FILE
C       IF ( ITYPI .LT. 1 .OR. ITYPI .GT. 4 ) GO TO 40
C       IF ( ITYPO .LT. 1 .OR. ITYPO .GT. 4 ) GO TO 40
C       IF ( IFLAG .EQ. 0 ) GO TO 20
C       CALL DSBLPK ( BLOCK )
C       GO TO 30
C  20   ITRAIL = 0
C       CALL DSBLPK ( IBLKA )
C  30   GO TO 700
C  40   IF ( IFLAG .EQ. 0 ) CALL DSMSG1 ( IBLKA )
C       IF ( IFLAG .NE. 0 ) CALL DSMSG1 ( BLOCK )
C       CALL DSMSG( 118 )
C 700   RETURN
C
C     DSBLPK, DSMSG1 and DSMSG are stubbed below so the driver can observe
C     which string control block arrived, the /PAKBLK/ state at the call,
C     and the error path.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).
C
C     CASE 1: ITYPIN=1, ITYPOT=2, IFLAG=1 -> DSBLPK(BLOCK), ITRAIL=1.
C     CASE 2: ITYPIN=1, ITYPOT=2, IFLAG=0 -> ITRAIL=0, DSBLPK(IBLKA).
C     CASE 3: ITYPIN=0, ITYPOT=2, IFLAG=1 -> error, DSMSG1(BLOCK).
C     CASE 4: ITYPIN=1, ITYPOT=5, IFLAG=0 -> error, DSMSG1(IBLKA).
C     CASE 5: ITYPIN=5, ITYPOT=0, IFLAG=0 -> error, DSMSG1(IBLKA).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I build/nastran95/mds \
C         -o /tmp/bldpk_drv parity/drivers/bldpk.f \
C         build/nastran95/mds/bldpk.f
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 ), FILE
      INTEGER ITYPIN, ITYPOT, IFLAG
      INTEGER I, K
      INTEGER TIN( 5 ), TOT( 5 ), IFL( 5 )
      INTEGER SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME
      INTEGER MSG1SEEN, MSGSEEN
      COMMON / DRVOP / SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME,
     *                 MSG1SEEN, MSGSEEN
      EXTERNAL BLDPK
C
C     ---- fixed input ---------------------------------------------------
      TIN( 1 ) = 1
      TOT( 1 ) = 2
      IFL( 1 ) = 1
C
      TIN( 2 ) = 1
      TOT( 2 ) = 2
      IFL( 2 ) = 0
C
      TIN( 3 ) = 0
      TOT( 3 ) = 2
      IFL( 3 ) = 1
C
      TIN( 4 ) = 1
      TOT( 4 ) = 5
      IFL( 4 ) = 0
C
      TIN( 5 ) = 5
      TOT( 5 ) = 0
      IFL( 5 ) = 0
C
      DO 20 K = 1, 5
         DO 5 I = 1, 15
            BLOCK( I ) = -999
            IBLKA( I ) = -777
    5    CONTINUE
         BLOCK( 1 ) = 11
         IBLKA( 1 ) = 22
         SEEN1     = -999
         SEENTRAIL = -999
         SEENTYPI  = -999
         SEENTYPO  = -999
         SEENNAME  = -999
         MSG1SEEN  = -999
         MSGSEEN   = -999
         FILE      = 101
         ITYPIN    = TIN( K )
         ITYPOT    = TOT( K )
         IFLAG     = IFL( K )
         CALL BLDPK( ITYPIN, ITYPOT, FILE, BLOCK, IFLAG )
         WRITE(6,900) K, SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME
         WRITE(6,901) MSG1SEEN, MSGSEEN
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' B1=',I5,' TRL=',I5,' TI=',I5,' TO=',I5,
     *       ' NAME=',I5)
  901 FORMAT('MSG ',2I5)
      END
C
C     ---- stub for DSBLPK -----------------------------------------------
      SUBROUTINE DSBLPK ( BLOCK )
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 )
      INTEGER SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME
      INTEGER MSG1SEEN, MSGSEEN
      COMMON / DRVOP / SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME,
     *                 MSG1SEEN, MSGSEEN
      SEEN1     = BLOCK( 1 )
      SEENTRAIL = ITRAIL
      SEENTYPI  = ITYPI
      SEENTYPO  = ITYPO
      SEENNAME  = NAME
      RETURN
      END
C
C     ---- stub for DSMSG1 -----------------------------------------------
      SUBROUTINE DSMSG1 ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME
      INTEGER MSG1SEEN, MSGSEEN
      COMMON / DRVOP / SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME,
     *                 MSG1SEEN, MSGSEEN
      MSG1SEEN = BLOCK( 1 )
      RETURN
      END
C
C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER IFLAG
      INTEGER SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME
      INTEGER MSG1SEEN, MSGSEEN
      COMMON / DRVOP / SEEN1, SEENTRAIL, SEENTYPI, SEENTYPO, SEENNAME,
     *                 MSG1SEEN, MSGSEEN
      MSGSEEN = IFLAG
      RETURN
      END
