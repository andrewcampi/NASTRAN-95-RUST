      PROGRAM UNPACKDR
C     Fixed-input driver for UNPACK ( mds/unpack.f ).
C
C       SUBROUTINE UNPACK ( *, FILE, A )
C       COMMON / UNPAKX / ITYPOT, IROBGN, LASROW, INCR
C       REAL A(4), IBASE
C       NUM = NWRDEL( IABS( ITYPOT ) )
C       CALL DSIPK1( IBLKD, ITYPOT )
C       IF ( IRETRN .EQ. 1 ) GO TO 7700
C       ... row loop copying IBASE into A, zero-filling before IROBGN ...
C
C     NWRDEL is the array in COMMON /DSIO/ (DSIOF.COM), not a function.
C     DSIPK1, ENDGET, GETSTR, DSSKRC, DSSDCB and DSUPKC are stubbed
C     below so the driver can observe the arguments and drive the
C     copy, zero-fill, conversion and alternate-return paths.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).
C
C     CASE 1: types match, IROBGN=1, LASROW=3 -> straight copy.
C     CASE 2: IBLKD(4)=2, IROBGN=1 -> zero-fill then copy.
C     CASE 3: IBLKD(2) != ITYPE -> DSUPKC conversion.
C     CASE 4: DSIPK1 sets IRETRN=1 -> alternate return.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I build/nastran95/mds \
C         -o /tmp/unpack_drv parity/drivers/unpack.f \
C         build/nastran95/mds/unpack.f
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / UNPAKX / ITYPOT, IROBGN, LASROW, INCR
      REAL A( 4 ), IBASE
      INTEGER FILE, K, I
      INTEGER CASE
      COMMON / DRVOP / CASE
      EXTERNAL UNPACK
C
      DO 100 K = 1, 4
         CASE = K
C        ---- fixed input -------------------------------------------
         DO 5 I = 1, 15
            IBLKD( I ) = 0
    5    CONTINUE
         DO 6 I = 1, 4
            A( I ) = -999.0
    6    CONTINUE
         IBASE( 1 ) = 10.0
         IBASE( 2 ) = 20.0
         IBASE( 3 ) = 30.0
         IBASE( 4 ) = 40.0
         NWRDEL( 1 ) = 1
         NWRDEL( 2 ) = 2
         NWRDEL( 3 ) = 2
         NWRDEL( 4 ) = 4
         ITYPOT = 1
         IROBGN = 1
         LASROW = 3
         INCR   = 1
         FILE   = 101
         IRETRN = 0
         CALL UNPACK( *999, FILE, A )
         WRITE(6,900) K, A(1), A(2), A(3), IRETRN
  100 CONTINUE
      STOP
  999 CONTINUE
      WRITE(6,900) CASE, A(1), A(2), A(3), IRETRN
      STOP
  900 FORMAT('CASE ',I1,' A1=',F8.1,' A2=',F8.1,' A3=',F8.1,
     *       ' IRETRN=',I2)
      END
C
C     ---- stub for DSIPK1 -----------------------------------------------
      SUBROUTINE DSIPK1( IBLKD, ITYPOT )
      INCLUDE 'DSIOF.COM'
      INTEGER IBLKD( 15 ), ITYPOT
      INTEGER CASE
      COMMON / DRVOP / CASE
      IF ( CASE .EQ. 4 ) THEN
         IRETRN = 1
         RETURN
      END IF
      IRETRN = 0
      IBLKD( 2 )  = 1
      IBLKD( 4 )  = 1
      IBLKD( 5 )  = 1
      IBLKD( 6 )  = 3
      IBLKD( 7 )  = 0
      IBLKD( 8 )  = 0
      IBLKD( 11 ) = 1
      IBLKD( 13 ) = 1
      IBLKD( 14 ) = 1
      IF ( CASE .EQ. 2 ) IBLKD( 4 ) = 2
      IF ( CASE .EQ. 3 ) IBLKD( 2 ) = 2
      RETURN
      END
C
C     ---- stub for ENDGET -----------------------------------------------
      SUBROUTINE ENDGET( IBLKD )
      INTEGER IBLKD( 15 )
      RETURN
      END
C
C     ---- stub for GETSTR -----------------------------------------------
      SUBROUTINE GETSTR( *, IBLKD )
      INTEGER IBLKD( 15 )
      RETURN
      END
C
C     ---- stub for DSSKRC -----------------------------------------------
      SUBROUTINE DSSKRC
      RETURN
      END
C
C     ---- stub for DSSDCB -----------------------------------------------
      SUBROUTINE DSSDCB
      RETURN
      END
C
C     ---- stub for DSUPKC -----------------------------------------------
      SUBROUTINE DSUPKC( ITYPIN, ITYPOT, IN, A )
      INTEGER ITYPIN, ITYPOT
      REAL IN, A( 4 )
      A( 1 ) = IN * 10.0
      RETURN
      END
