      PROGRAM ENDGETDR
C     Fixed-input driver for ENDGET ( mds/endget.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     ENDGET ( mds/endget.f ) has one dummy argument:
C
C       SUBROUTINE ENDGET( BLOCK )
C       INCLUDE 'DSIOF.COM'
C       INCLUDE 'XNSTRN.COM'
C       INTEGER BLOCK( 15 )
C       NAME = BLOCK( 1 )
C       CALL DSGEFL
C       NWORDS = BLOCK( 11 )
C       NELM = IAND( IBASE( INDCBP-2 ), MASKH2 )
C       INDCBP = INDCBP + NELM*NWORDS + BLOCK(3)*2
C       CALL DSSDCB
C       RETURN
C
C     DSGEFL and DSSDCB are separate modules and are not part of this
C     ticket, so each is stubbed below as a separate program unit.  The
C     stubs record the call order and the NAME they were handed.
C
C     The three cases pin the arithmetic:
C
C       CASE 1: NELM = 3, NWORDS = 4, BLOCK(3) = 2  ->  INDCBP + 16
C       CASE 2: the high half of IBASE(INDCBP-2) is non-zero and must be
C               masked off by MASKH2 (NELM = 1, NWORDS = 5, BLOCK(3) = 0)
C       CASE 3: NELM = 0, NWORDS = 7, BLOCK(3) = 3  ->  INDCBP + 6
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/endget_drv parity/drivers/endget.f \
C         vendor/nastran95/mds/endget.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER BLOCK(15), K, TRACE(2), NAMESEEN(2), NTRACE
      INTEGER NELM, INDCBP0, NWORDS0
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      EXTERNAL ENDGET
C
C     DSIODD initialises the /DSIO/ constants (MASKH2 among them) exactly as
C     the baseline does at job start.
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
         NAMESEEN(1) = 0
         NAMESEEN(2) = 0
         NAME        = -1
         NWORDS      = -1
         INDCBP      = 20
         INDCBP0     = INDCBP
         BLOCK( 1 )  = 400 + K
         BLOCK( 3 )  = 2
         BLOCK( 11 ) = 4
         IBASE( INDCBP-2 ) = 3
         IF ( K .EQ. 2 ) THEN
            BLOCK( 3 )  = 0
            BLOCK( 11 ) = 5
            IBASE( INDCBP-2 ) = 'ABCD0001'X
         END IF
         IF ( K .EQ. 3 ) THEN
            BLOCK( 3 )  = 3
            BLOCK( 11 ) = 7
            IBASE( INDCBP-2 ) = 0
         END IF
         NELM = IAND( IBASE( INDCBP-2 ), MASKH2 )
         CALL ENDGET( BLOCK )
         WRITE(6,900) K, BLOCK(1), NAME, NWORDS, NELM, INDCBP0, INDCBP,
     1                NTRACE, TRACE(1), TRACE(2),
     2                NAMESEEN(1), NAMESEEN(2)
   10 CONTINUE
  900 FORMAT('CASE ',I1,1X,I4,1X,I12,1X,I3,1X,I6,1X,I6,1X,I6,1X,I1,
     1       2(1X,I1),2(1X,I12))
      STOP
      END
C
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(2), NAMESEEN(2), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 1
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
C
      SUBROUTINE DSSDCB
      INCLUDE 'DSIOF.COM'
      INTEGER TRACE(2), NAMESEEN(2), NTRACE
      COMMON / DRVTRC / TRACE, NAMESEEN, NTRACE
      NTRACE = NTRACE + 1
      TRACE(NTRACE)    = 2
      NAMESEEN(NTRACE) = NAME
      RETURN
      END
