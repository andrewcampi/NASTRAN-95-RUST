      PROGRAM PACKDR
C     Fixed-input driver for PACK ( mds/pack.f ).
C
C       SUBROUTINE PACK ( A, FILE, MCB )
C       COMMON / PACKX  / ITYPIN, ITYPOT, IROBGN, LASROW, INCR
C       COMMON / DDIOSV / IFLPOS( 2,80 )
C       INTEGER A(4), MCB(7)
C       ... walks A row by row, skips all-zero rows, converts through
C       DSUPKC when ITYPIN != ITYPOT, flushes through ENDPUT/PUTSTR at
C       record boundaries, closes with DSBPNK ...
C
C     DSMSG1, DSMSG, DSGEFL, PUTSTR, ENDPUT, DSUPKC and DSBPNK are
C     stubbed below so the driver can observe the packed string, the
C     /PAKBLK/ state at each call, and the error path.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).
C
C     CASE 1: ITYPIN=ITYPOT=1, rows 1..3 -> straight copy.
C     CASE 2: ITYPIN=1, ITYPOT=2 -> DSUPKC conversion.
C     CASE 3: rows 1,2 all zero, row 3 non-zero -> skip logic.
C     CASE 4: IBLKC(6)=2 -> record boundary flush.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I build/nastran95/mds \
C         -o /tmp/pack_drv parity/drivers/pack.f \
C         build/nastran95/mds/pack.f
      INCLUDE 'PAKBLK.COM'
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      COMMON / PACKX  / ITYPIN, ITYPOT, IROBGN, LASROW, INCR
      COMMON / DDIOSV / IFLPOS( 2,80 )
      INTEGER A( 4 ), FILE, MCB( 7 )
      INTEGER I, K, CASE
      INTEGER NPUT, NEND, NBPNK, NMSG1, NMSG
      COMMON / DRVOP / CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      EXTERNAL PACK
C
      DO 100 K = 1, 4
         CASE = K
C        ---- fixed input -------------------------------------------
         DO 5 I = 1, 15
            IBLKC( I ) = 0
    5    CONTINUE
         DO 6 I = 1, 7
            MCB( I ) = 0
    6    CONTINUE
         DO 7 I = 1, 6
            IBASE( I ) = -999
    7    CONTINUE
         DO 8 I = 1, 4
            A( I ) = 0
    8    CONTINUE
         NWRDEL( 1 ) = 1
         NWRDEL( 2 ) = 2
         NWRDEL( 3 ) = 2
         NWRDEL( 4 ) = 4
         ITYPIN = 1
         ITYPOT = 1
         IROBGN = 1
         LASROW = 3
         INCR   = 1
         FILE   = 101
         MCB( 2 ) = 0
         IBLKC( 5 ) = 0
         IBLKC( 6 ) = 10
         IBLKC( 11 ) = 1
         IBLKC( 14 ) = 10
         A( 1 ) = 10
         A( 2 ) = 20
         A( 3 ) = 30
         A( 4 ) = 40
         IF ( CASE .EQ. 2 ) ITYPOT = 2
         IF ( CASE .EQ. 3 ) THEN
            A( 1 ) = 0
            A( 2 ) = 0
            A( 3 ) = 30
            A( 4 ) = 40
         END IF
         IF ( CASE .EQ. 4 ) IBLKC( 6 ) = 2
         NPUT = 0
         NEND = 0
         NBPNK = 0
         NMSG1 = 0
         NMSG = 0
         CALL PACK( A, FILE, MCB )
         WRITE(6,900) K, IBASE(1), IBASE(2), IBASE(3), IBASE(4),
     *                IBASE(5), IBASE(6)
         WRITE(6,901) IBLKC(4), IBLKC(7), IBLKC(10), NPUT, NEND,
     *                NBPNK, NMSG1, NMSG
  100 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' IBASE=',6I6)
  901 FORMAT('     IBLKC4=',I3,' IBLKC7=',I3,' IBLKC10=',I3,
     *       ' NPUT=',I2,' NEND=',I2,' NBPNK=',I2,
     *       ' NMSG1=',I2,' NMSG=',I2)
      END
C
C     ---- stub for DSMSG1 -----------------------------------------------
      SUBROUTINE DSMSG1( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      COMMON / DRVOP / CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      NMSG1 = NMSG1 + 1
      RETURN
      END
C
C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG( IMSG )
      INTEGER IMSG
      INTEGER CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      COMMON / DRVOP / CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      NMSG = NMSG + 1
      RETURN
      END
C
C     ---- stub for DSGEFL -----------------------------------------------
      SUBROUTINE DSGEFL
      RETURN
      END
C
C     ---- stub for PUTSTR -----------------------------------------------
      SUBROUTINE PUTSTR( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      COMMON / DRVOP / CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      NPUT = NPUT + 1
      BLOCK( 5 ) = BLOCK( 5 ) + 1
      RETURN
      END
C
C     ---- stub for ENDPUT -----------------------------------------------
      SUBROUTINE ENDPUT( BLOCK )
      INTEGER BLOCK( 15 )
      INTEGER CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      COMMON / DRVOP / CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      NEND = NEND + 1
      RETURN
      END
C
C     ---- stub for DSUPKC -----------------------------------------------
      SUBROUTINE DSUPKC( ITYPIN, ITYPOT, IN, A )
      INTEGER ITYPIN, ITYPOT, IN, A( 4 )
      A( 1 ) = IN * 10
      RETURN
      END
C
C     ---- stub for DSBPNK -----------------------------------------------
      SUBROUTINE DSBPNK( BLOCK, MCB )
      INTEGER BLOCK( 15 ), MCB( 7 )
      INTEGER CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      COMMON / DRVOP / CASE, NPUT, NEND, NBPNK, NMSG1, NMSG
      NBPNK = NBPNK + 1
      RETURN
      END
