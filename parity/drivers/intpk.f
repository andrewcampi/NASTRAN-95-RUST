      PROGRAM INTPKDR
C     Fixed-input driver for INTPK ( mds/intpk.f ).
C
C       SUBROUTINE INTPK ( *, FILE, BLOCK, ITYPOT, IFLAG )
C       NAME = FILE
C       IF ( IFLAG .EQ. 0 ) GO TO 10
C       CALL DSIPK1( BLOCK, ITYPOT )
C       GO TO 700
C  10   IEOL = 0
C       IENDRC = 0
C       CALL DSIPK1( IBLKB, ITYPOT )
C  700  CONTINUE
C       IF ( IRETRN .NE. 0 ) RETURN 1
C       RETURN
C
C     DSIPK1 is stubbed below so the driver can observe which string
C     control block arrived and the ITYPOT it was handed.  The stub sets
C     IRETRN from a driver-controlled common variable, which is what the
C     real DSIPK1 does on end-of-record.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).
C
C     CASE 1: IFLAG=1, IRETRN=0 -> DSIPK1(BLOCK), normal return.
C     CASE 2: IFLAG=0, IRETRN=0 -> IEOL/IENDRC cleared, DSIPK1(IBLKB).
C     CASE 3: IFLAG=1, IRETRN=1 -> DSIPK1(BLOCK), alternate return.
C     CASE 4: IFLAG=0, IRETRN=1 -> IEOL/IENDRC cleared, DSIPK1(IBLKB),
C             alternate return.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I build/nastran95/mds \
C         -o /tmp/intpk_drv parity/drivers/intpk.f \
C         build/nastran95/mds/intpk.f
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'DSIOF.COM'
      COMMON / ZNTPKX / A(4), IROW, IEOL, IENDRC
      INTEGER FILE, BLOCK( 15 ), ITYPOT, IFLAG
      INTEGER I, K, IRET
      INTEGER IFL( 4 ), IRT( 4 )
      INTEGER SEEN1, SEENTYP, SEENRET, IRTSET
      COMMON / DRVOP / SEEN1, SEENTYP, SEENRET, IRTSET
      EXTERNAL INTPK
C
C     ---- fixed input ---------------------------------------------------
      IFL( 1 ) = 1
      IRT( 1 ) = 0
      IFL( 2 ) = 0
      IRT( 2 ) = 0
      IFL( 3 ) = 1
      IRT( 3 ) = 1
      IFL( 4 ) = 0
      IRT( 4 ) = 1
C
      DO 20 K = 1, 4
         DO 5 I = 1, 15
            BLOCK( I ) = -999
            IBLKB( I ) = -777
    5    CONTINUE
         BLOCK( 1 ) = 11
         IBLKB( 1 ) = 22
         IEOL   = -5
         IENDRC = -6
         SEEN1   = -999
         SEENTYP = -999
         SEENRET = -999
         IRTSET  = IRT( K )
         FILE    = 101
         ITYPOT  = 3
         IFLAG   = IFL( K )
         IRET    = 0
         CALL INTPK( *100, FILE, BLOCK, ITYPOT, IFLAG )
         GO TO 200
  100    IRET = 1
  200    CONTINUE
         WRITE(6,900) K, SEEN1, SEENTYP, SEENRET, IEOL, IENDRC, IRET
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' B1=',I5,' TYP=',I5,' RET=',I5,
     *       ' IEOL=',I5,' IENDRC=',I5,' ALT=',I5)
      END
C
C     ---- stub for DSIPK1 -----------------------------------------------
      SUBROUTINE DSIPK1 ( BLOCK, ITYPOT )
      INCLUDE 'DSIOF.COM'
      INTEGER BLOCK( 15 ), ITYPOT
      INTEGER SEEN1, SEENTYP, SEENRET, IRTSET
      COMMON / DRVOP / SEEN1, SEENTYP, SEENRET, IRTSET
      SEEN1   = BLOCK( 1 )
      SEENTYP = ITYPOT
      IRETRN  = IRTSET
      SEENRET = IRETRN
      RETURN
      END
