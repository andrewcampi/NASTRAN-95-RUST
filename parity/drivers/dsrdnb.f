      PROGRAM DSRDNBDR
C     Fixed-input driver for DSRDNB.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSRDNB ( mds/dsrdnb.f ) positions the /DBM/ buffer on the block
C     named by FCB(4,IFILEX) and complains when the buffer already holds
C     a different block.  DBMMGR and DSMSG are stubbed below so the
C     driver exercises only DSRDNB's own bookkeeping.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/dsrdnb_drv \
C         parity/drivers/dsrdnb.f vendor/nastran95/mds/dsrdnb.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER K, I
      INTEGER F4S( 4 ), IB3S( 4 ), IB4S( 4 )
      DATA F4S  / 7, 7, 1, 12 /
      DATA IB3S / 7, 3, 1, 12 /
      DATA IB4S / 40, 40, 5, 99 /
C
      IFILEX = 2
      INDBAS = 10
      DO 400 K = 1, 4
         DO 5 I = 1, 200
            IBASE( I ) = 0
    5    CONTINUE
         DO 6 I = 1, 17
            FCB( I, IFILEX ) = 0
    6    CONTINUE
         FCB( 4, IFILEX ) = F4S( K )
         IBASE( INDBAS + 3 ) = IB3S( K )
         IBASE( INDBAS + 4 ) = IB4S( K )
         NBLOCK = -1
         INDCLR = -1
         INDCBP = -1
         LCW    = -1
         IBLK   = -1
C
         WRITE(6,900) K, F4S( K ), IB3S( K ), IB4S( K )
         CALL DSRDNB
         WRITE(6,901) NBLOCK, INDCLR, INDCBP, LCW, IBLK
  400 CONTINUE
      STOP
  900 FORMAT('CASE ',I2,' FCB4=',I3,' IBASE(INDBAS+3)=',I3,
     &       ' IBASE(INDBAS+4)=',I3)
  901 FORMAT('  OUT NBLOCK=',I3,' INDCLR=',I3,' INDCBP=',I3,
     &       ' LCW=',I3,' IBLK=',I3)
      END
C
C     ---- stubs for the manager and the message printer -------------
      SUBROUTINE DBMMGR( IOP )
      INCLUDE 'DSIOF.COM'
      WRITE(6,910) IOP, IFILEX
      RETURN
  910 FORMAT('  CALL DBMMGR IOP=',I2,' IFILEX=',I2)
      END
C
      SUBROUTINE DSMSG( MSGID )
      WRITE(6,920) MSGID
      RETURN
  920 FORMAT('  CALL DSMSG MSGID=',I4)
      END
