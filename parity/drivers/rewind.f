      PROGRAM REWINDDR
C     Fixed-input driver for REWIND ( mds/rewind.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     REWIND ( mds/rewind.f ) has one dummy argument:
C
C       SUBROUTINE REWIND ( FILE )
C       INCLUDE 'DSIOF.COM'
C       INCLUDE 'XNSTRN.COM'
C       INTEGER FILE
C       NAME   = FILE
C       CALL DSGEFL
C       CALL DBMMGR ( 3 )
C       NBLOCK = FCB( 4, IFILEX )
C       IF ( IPRVOP .EQ. 0 ) GO TO 30
C       IBASE( INDBAS+3 ) = 1
C       IBASE( INDBAS+4 ) = 6
C       FCB( 16, IFILEX ) = 0
C       FCB( 17, IFILEX ) = 0
C    30 INDCLR = INDBAS+5
C       INDCBP = INDCLR
C       CALL DSSDCB
C       RETURN
C
C     DSGEFL, DBMMGR and DSSDCB are separate modules and are not part of
C     this ticket, so each is stubbed below as a separate program unit.  The
C     DBMMGR stub records the opcode and sets FCB(4,IFILEX), which is the
C     only state REWIND reads back from it.
C
C     Cases: IPRVOP = 0 (the buffer is not re-initialised) and IPRVOP = 1
C     (the buffer header and the string/term counters are reset).  Both
C     cases still run the label-30 tail, which is outside the IF.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/rewind_drv parity/drivers/rewind.f \
C         vendor/nastran95/mds/rewind.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER FILE, K, TRACE(3), NAMESEEN(3), NTRACE, OPSEEN
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVOP / OPSEEN
      EXTERNAL REWIND
C
C     DSIODD initialises the /DSIO/ constants exactly as the baseline does at
C     job start.
      CALL DSIODD
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
C
      DO 10 K = 1, 2
         NTRACE      = 0
         TRACE(1)    = 0
         TRACE(2)    = 0
         TRACE(3)    = 0
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAMESEEN(3) = 0
         OPSEEN      = 0
         NAME        = -1
         NBLOCK      = -1
         INDCLR      = -1
         INDCBP      = -1
         INDBAS      = 40
         IFILEX      = 1
         IPRVOP      = K - 1
         FILE        = 600 + K
         IBASE( INDBAS+3 ) = 9
         IBASE( INDBAS+4 ) = 9
         FCB( 4, IFILEX )  = 0
         FCB( 16, IFILEX ) = 5
         FCB( 17, IFILEX ) = 6
         CALL REWIND( FILE )
         WRITE(6,900) K, FILE, NAME, IPRVOP, NBLOCK, OPSEEN,
     1                IBASE( INDBAS+3 ), IBASE( INDBAS+4 ),
     2                FCB( 16, IFILEX ), FCB( 17, IFILEX ),
     3                INDCLR, INDCBP, NTRACE,
     4                TRACE(1), TRACE(2), TRACE(3),
     5                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3)
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I12,1X,I2,1X,I6,1X,I12,2(1X,I6),
     1       2(1X,I6),2(1X,I6),1X,I1,3(1X,I1),3(1X,I12))
      STOP
      END
C
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 1
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
C
      SUBROUTINE DBMMGR ( OPCODE )
      INCLUDE 'DSIOF.COM'
      INTEGER OPCODE, OPSEEN
      INTEGER TRACE(3), NAMESEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      COMMON / DRVOP / OPSEEN
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = NAME
      OPSEEN = OPCODE
      FCB( 4, IFILEX ) = 9
      RETURN
      END
C
      SUBROUTINE DSSDCB
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(3), NAMESEEN(3), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 3
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
