      PROGRAM DBMIODR
C     Fixed-input driver for DBMIO.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMIO ( mds/dbmio.f ) is the /DBM/ block I/O dispatcher.  The four
C     device routines it calls (DSGNOP, DSGNCL, DSGNWR, DSGNRD) are
C     stubbed below so the driver exercises only DBMIO's own FCB
C     bookkeeping.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/dbmio_drv \
C         parity/drivers/dbmio.f vendor/nastran95/mds/dbmio.f
      INCLUDE 'DSIOF.COM'
      INTEGER OPCODE, I, K
      INTEGER OPS( 15 ), IOCS( 15 ), F15S( 15 ), F4S( 15 ), F5S( 15 )
      INTEGER F6S( 15 ), NBS( 15 )
C
C     OPCODE, IOCODE, FCB(15), FCB(4), FCB(5), FCB(6), NBLOCK per case.
      DATA OPS  / 1, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 4, 5, 6, 7 /
      DATA IOCS / 0, 1, 2, 2, 3, 0, 1, 1, 1, 0, 0, 0, 0, 0, 0 /
      DATA F15S / 0, 0, 0, 0, 0, 0, 701, 703, 700, 701, 700, 0, 0, 0, 0 /
      DATA F4S  / 0, 0, 5, 5, 5, 0, 9, 9, 9, 0, 0, 3, 3, 3, 0 /
      DATA F5S  / 0, 0, 7, 0, 7, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 /
      DATA F6S  / 0, 0, 7, 0, 7, 0, 9, 9, 9, 0, 0, 3, 3, 3, 0 /
      DATA NBS  / 4, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0 /
C
      IFILEX = 3
      MDSNAM( IFILEX ) = 'dbmio_scratch.dat'
C
      DO 400 K = 1, 15
         DO 5 I = 1, 17
            FCB( I, IFILEX ) = 0
    5    CONTINUE
         OPCODE = OPS( K )
         IOCODE = IOCS( K )
         NBLOCK = NBS( K )
         FCB( 15, IFILEX ) = F15S( K )
         FCB(  4, IFILEX ) = F4S( K )
         FCB(  5, IFILEX ) = F5S( K )
         FCB(  6, IFILEX ) = F6S( K )
C
         WRITE(6,900) K, OPCODE, IOCODE, NBLOCK
         CALL DBMIO( OPCODE )
         WRITE(6,901) IFILEX, IOCODE, NBLOCK
         WRITE(6,902) ( FCB( I, IFILEX ), I = 1, 15 )
  400 CONTINUE
      STOP
  900 FORMAT('CASE ',I2,' OPCODE=',I2,' IOCODE=',I2,' NBLOCK=',I3)
  901 FORMAT('  OUT IFILEX=',I2,' IOCODE=',I2,' NBLOCK=',I3)
  902 FORMAT('  FCB=',15I4)
      END
C
C     ---- stubs for the device layer -------------------------------
      SUBROUTINE DSGNOP
      INCLUDE 'DSIOF.COM'
      WRITE(6,910) 'DSGNOP', IFILEX
      RETURN
  910 FORMAT('  CALL ',A6,' IFILEX=',I2)
      END
C
      SUBROUTINE DSGNCL
      INCLUDE 'DSIOF.COM'
      WRITE(6,910) 'DSGNCL', IFILEX
      RETURN
  910 FORMAT('  CALL ',A6,' IFILEX=',I2)
      END
C
      SUBROUTINE DSGNWR
      INCLUDE 'DSIOF.COM'
      WRITE(6,910) 'DSGNWR', IFILEX
      RETURN
  910 FORMAT('  CALL ',A6,' IFILEX=',I2)
      END
C
      SUBROUTINE DSGNRD
      INCLUDE 'DSIOF.COM'
      WRITE(6,910) 'DSGNRD', IFILEX
      RETURN
  910 FORMAT('  CALL ',A6,' IFILEX=',I2)
      END
