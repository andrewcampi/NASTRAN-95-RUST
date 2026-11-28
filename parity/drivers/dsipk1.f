      PROGRAM DSIPK1DR
C     Fixed-input driver for DSIPK1.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSIPK1 ( BLOCK, ITYPOT ) ( mds/dsipk1.f ):
C
C       IRETRN = 0
C       BLOCK( 1 ) = NAME
C       BLOCK( 8 ) = -1
C       IF ( ITYPOT .GT. 0 ) GO TO 10
C       IFLAG = IABS( ITYPOT ) + 64
C       GO TO 20
C  10   IFLAG = ITYPOT
C  20   BLOCK( 13) = IFLAG
C       CALL GETSTR( *777, BLOCK )
C       BLOCK( 7 ) = 0
C       IF ( IFLAG .GE. 1 .AND. IFLAG .LE. 4 ) GO TO 30
C       IF ( IFLAG .GE. 65 .AND. IFLAG .LE. 68 ) GO TO 30
C       CALL DSMSG1( BLOCK )
C       CALL DSMSG( 118 )
C  30   CONTINUE
C       GO TO 700
C 777   IRETRN = 1
C 700   RETURN
C
C     GETSTR, DSMSG1 and DSMSG are stubbed below as separate program
C     units so the linker resolves the external references from
C     dsipk1.f to them.  GETSTR uses the alternate return: the driver
C     asks the stub to take it or not, which is the only way to reach
C     the "777" path.
C
C     Five cases: a positive type in range, a negative type mapped into
C     the 65..68 range, a positive type out of range, a negative type
C     out of range, and a GETSTR that takes the alternate return (which
C     must leave BLOCK(7) at its sentinel, because the jump to 777
C     happens before BLOCK(7) = 0).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dsipk1_drv parity/drivers/dsipk1.f \
C         vendor/nastran95/mds/dsipk1.f
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 )
      INTEGER I, J, K
      INTEGER TYP( 5 ), ALT( 5 )
      INTEGER MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      EXTERNAL DSIPK1
C
C     ---- fixed input ---------------------------------------------------
      NAME = 101
      TYP( 1 ) = 1
      ALT( 1 ) = 0
      TYP( 2 ) = -3
      ALT( 2 ) = 0
      TYP( 3 ) = 5
      ALT( 3 ) = 0
      TYP( 4 ) = -5
      ALT( 4 ) = 0
      TYP( 5 ) = 2
      ALT( 5 ) = 1
C
C     ---- five calls under test -----------------------------------------
      DO 20 K = 1, 5
         DO 5 I = 1, 15
            BLOCK( I ) = -999
    5    CONTINUE
         MSG1SEEN = -999
         MSGSEEN  = -999
         GETSEEN  = -999
         GETALT   = ALT( K )
         IRETRN   = -999
         CALL DSIPK1( BLOCK, TYP( K ) )
         WRITE(6,900) K, TYP( K ), GETSEEN, IRETRN
         WRITE(6,901) MSG1SEEN, MSGSEEN
         WRITE(6,902) BLOCK( 1 ), BLOCK( 7 ), BLOCK( 8 ), BLOCK( 13 )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' TYP=',I4,' GET=',I5,' IRETRN=',I3)
  901 FORMAT('MSG ',2I6)
  902 FORMAT('BLK ',4I8)
      END
C
C     ---- stub for GETSTR -----------------------------------------------
C     GETSTR ( *777, BLOCK ) has an alternate return.  The stub records
C     BLOCK(13) as it was handed in and takes the alternate return when
C     the driver asks for it.
      SUBROUTINE GETSTR ( *, BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      GETSEEN = BLOCK( 13 )
      IF ( GETALT .NE. 0 ) RETURN 1
      RETURN
      END
C
C     ---- stub for DSMSG1 -----------------------------------------------
      SUBROUTINE DSMSG1 ( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      MSG1SEEN = BLOCK( 13 )
      RETURN
      END
C
C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER IFLAG, MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      COMMON / DRVOP / MSG1SEEN, MSGSEEN, GETSEEN, GETALT
      MSGSEEN = IFLAG
      RETURN
      END
