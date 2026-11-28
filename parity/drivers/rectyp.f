      PROGRAM RECTYPDR
C     Fixed-input driver for RECTYP ( mds/rectyp.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     RECTYP ( mds/rectyp.f ) has two dummy arguments:
C
C       SUBROUTINE RECTYP ( FILE, ITYPE )
C       INCLUDE 'DSIOF.COM'
C       INCLUDE 'XNSTRN.COM'
C       INTEGER FILE
C       NAME = FILE
C       CALL DSGEFL
C     5 ID   = IAND( IBASE( INDCLR ), MASKQ1 )
C       IF ( ID .EQ. IDSSB ) GO TO 10
C       IF ( ID .EQ. IDSEB ) GO TO 20
C       ITYPE = 0
C       GO TO 7000
C    10 ITYPE = 1
C       GO TO 7000
C    20 CALL DSRDNB
C       CALL DSSDCB
C       GO TO 5
C    7000 RETURN
C
C     DSGEFL, DSRDNB and DSSDCB are separate modules and are not part of
C     this ticket, so each is stubbed below as a separate program unit.  The
C     DSRDNB stub advances INDCLR by one word, which is what the real
C     routine does when it reads the next block, so the loop re-reads the
C     word the stub moved to.
C
C     Cases:
C
C       CASE 1: IBASE(INDCLR) is IDSSB            -> ITYPE = 1, no DSRDNB
C       CASE 2: IBASE(INDCLR) is IDSEB, the next
C               word is IDSSB                     -> DSRDNB, DSSDCB, ITYPE = 1
C       CASE 3: IBASE(INDCLR) is neither          -> ITYPE = 0
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/rectyp_drv parity/drivers/rectyp.f \
C         vendor/nastran95/mds/rectyp.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER FILE, ITYPE, K, TRACE(4), NAMESEEN(4), NTRACE, INDCLR0
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      EXTERNAL RECTYP
C
C     DSIODD initialises the /DSIO/ constants (IDSSB, IDSEB, MASKQ1) exactly
C     as the baseline does at job start.
      CALL DSIODD
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
C
      DO 10 K = 1, 3
         NTRACE      = 0
         TRACE(1)    = 0
         TRACE(2)    = 0
         TRACE(3)    = 0
         TRACE(4)    = 0
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAMESEEN(3) = 0
         NAMESEEN(4) = 0
         NAME    = -1
         ITYPE   = -1
         INDCLR  = 30
         INDCLR0 = INDCLR
         FILE    = 500 + K
         IBASE( INDCLR ) = 0
         IF ( K .EQ. 1 ) IBASE( INDCLR ) = IDSSB
         IF ( K .EQ. 2 ) THEN
            IBASE( INDCLR )   = IDSEB
            IBASE( INDCLR+1 ) = IDSSB
         END IF
         CALL RECTYP( FILE, ITYPE )
         WRITE(6,900) K, FILE, NAME, ITYPE, INDCLR0, INDCLR, NTRACE,
     1                TRACE(1), TRACE(2), TRACE(3), TRACE(4),
     2                NAMESEEN(1), NAMESEEN(2), NAMESEEN(3), NAMESEEN(4)
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I12,1X,I3,1X,I6,1X,I6,1X,I1,
     1       4(1X,I1),4(1X,I12))
      STOP
      END
C
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(4), NAMESEEN(4), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 1
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
C
      SUBROUTINE DSRDNB
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(4), NAMESEEN(4), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = NAME
      INDCLR = INDCLR + 1
      RETURN
      END
C
      SUBROUTINE DSSDCB
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(4), NAMESEEN(4), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 3
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
