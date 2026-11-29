      PROGRAM PRELOCDR
C     Fixed-input driver for PRELOC / LOCATE ( mis/preloc.f ).  Prints
C     deterministic, fixed-format text only (no dates, timing, memory, or
C     uninitialized values).
C
C     PRELOC ( mis/preloc.f ) has one alternate return and two dummies:
C
C       SUBROUTINE PRELOC (*,BUF,FILE)
C       ...
C       ENTRY LOCATE (*,BFF,ID,FLG)
C
C     RDTRL, OPEN, FWDREC, MESAGE, READ, REWIND and SSWTCH are separate
C     modules and are not part of this ticket, so each is stubbed below as a
C     separate program unit.  ANDF is likewise stubbed (it is a bitwise AND).
C     The stubs are driven by per-case tables the driver seeds, so every
C     branch of PRELOC and LOCATE is reachable from fixed input.
C
C     PRELOC cases:
C       1  TRL(1) < 0            -> alternate return 1 (purged file)
C       2  TRL(2..7) all zero    -> alternate return 1 (empty trailer)
C       3  normal                -> OPEN, FWDREC, BUF(1)=FILE, ICHECK set
C       4  OPEN alternate return -> alternate return 1
C       5  FWDREC alternate ret  -> MESAGE(-2,FILE,'PREL' 'OC  '), fatal
C
C     LOCATE cases:
C       6  TRL(1) < 0            -> alternate return 1
C       7  trailer bit clear     -> alternate return 1
C       8  first READ matches    -> FLG = TRL(4)
C       9  second READ matches   -> FLG = TRL(7)
C      10  skip one record       -> third READ matches
C      11  EOF on first READ     -> rewind, fwdrec, retry label 20
C      12  EOF on second READ    -> rewind, fwdrec, retry label 30
C      13  no match, TRL(5)=TRL(2) -> SSWTCH(40), MESAGE(30,72,ID), alt ret 1
C
C     Case 5 is last because the fatal MESAGE stub stops the run, exactly as
C     the real MESAGE does for a negative code.  The symmetric fatal arm at
C     label 3 (READ alternate return 2) is covered by the Rust unit test,
C     because the Fortran cannot reach it in the same run.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/preloc_drv \
C         parity/drivers/preloc.f vendor/nastran95/mis/preloc.f
      INTEGER BUF(2), FILE, ID(2), FLG, K, CASE, ALTFLG, J
      INTEGER TRL(7)
      INTEGER TWO, TRLTAB, OPENTAB, FWDTAB, SSWTAB, RCODE, RDAT
      INTEGER MESNO, MESPARM, MESNAM, NMES
      INTEGER NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      COMMON /TWO   / TWO(32)
      COMMON /DRVST / CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      COMMON /DRVTR / TRLTAB(7,16)
      COMMON /DRVOP / OPENTAB(16)
      COMMON /DRVFW / FWDTAB(16)
      COMMON /DRVSS / SSWTAB(16)
      COMMON /DRVRD / RCODE(4,16), RDAT(3,4,16)
      COMMON /DRVMS / MESNO, MESPARM, MESNAM(2), NMES
      EXTERNAL PRELOC, LOCATE
C
C     ---- COMMON /TWO/ : TWO(I) = 2**(I-1) -----------------------------
      TWO(1) = 1
      DO 2 J = 2, 32
         TWO(J) = TWO(J-1) * 2
    2 CONTINUE
C
C     ---- zero every per-case table ------------------------------------
      DO 4 J = 1, 16
         OPENTAB(J) = 0
         FWDTAB(J)  = 0
         SSWTAB(J)  = 0
         DO 3 K = 1, 7
            TRLTAB(K,J) = 0
    3    CONTINUE
         DO 5 K = 1, 4
            RCODE(K,J) = 0
            RDAT(1,K,J) = 0
            RDAT(2,K,J) = 0
            RDAT(3,K,J) = 0
    5    CONTINUE
    4 CONTINUE
C
C     ---- PRELOC case 1: purged file -----------------------------------
      TRLTAB(1,1) = -5
C     ---- PRELOC case 2: empty trailer ---------------------------------
      TRLTAB(1,2) = 7
C     ---- PRELOC case 3: normal ----------------------------------------
      TRLTAB(1,3) = 7
      TRLTAB(2,3) = 1
C     ---- PRELOC case 4: OPEN alternate return -------------------------
      TRLTAB(1,4) = 7
      TRLTAB(2,4) = 1
      OPENTAB(4)  = 1
C     ---- PRELOC case 5: FWDREC alternate return (fatal) ---------------
      TRLTAB(1,5) = 7
      TRLTAB(2,5) = 1
      FWDTAB(5)   = 1
C
C     ---- LOCATE case 6: purged file -----------------------------------
      TRLTAB(1,6) = -3
C     ---- LOCATE case 7: trailer bit clear -----------------------------
      TRLTAB(1,7) = 7
C     ---- LOCATE case 8: first READ matches ----------------------------
      TRLTAB(1,8) = 7
      TRLTAB(2,8) = 65536
      TRLTAB(4,8) = 4242
      RCODE(1,8)  = 0
      RDAT(1,1,8) = 900
      RDAT(2,1,8) = 901
      RDAT(3,1,8) = 902
C     ---- LOCATE case 9: second READ matches ---------------------------
      TRLTAB(1,9) = 7
      TRLTAB(2,9) = 65536
      TRLTAB(7,9) = 4343
      RCODE(1,9)  = 0
      RDAT(1,1,9) = 800
      RCODE(2,9)  = 0
      RDAT(1,2,9) = 900
      RDAT(2,2,9) = 901
      RDAT(3,2,9) = 903
C     ---- LOCATE case 10: skip one record, third READ matches ----------
      TRLTAB(1,10) = 7
      TRLTAB(2,10) = 65536
      TRLTAB(7,10) = 4444
      RCODE(1,10)  = 0
      RDAT(1,1,10) = 800
      RCODE(2,10)  = 0
      RDAT(1,2,10) = 801
      RCODE(3,10)  = 0
      RDAT(1,3,10) = 900
      RDAT(2,3,10) = 901
      RDAT(3,3,10) = 904
C     ---- LOCATE case 11: EOF on the first READ ------------------------
      TRLTAB(1,11) = 7
      TRLTAB(2,11) = 65536
      TRLTAB(4,11) = 4545
      RCODE(1,11)  = 1
      RCODE(2,11)  = 0
      RDAT(1,2,11) = 900
      RDAT(2,2,11) = 901
      RDAT(3,2,11) = 905
C     ---- LOCATE case 12: EOF on the second READ -----------------------
      TRLTAB(1,12) = 7
      TRLTAB(2,12) = 65536
      TRLTAB(7,12) = 4646
      RCODE(1,12)  = 0
      RDAT(1,1,12) = 800
      RCODE(2,12)  = 1
      RCODE(3,12)  = 0
      RDAT(1,3,12) = 900
      RDAT(2,3,12) = 901
      RDAT(3,3,12) = 906
C     ---- LOCATE case 14: ID(2) = 17 selects TRL(K+2) with K = 1 --------
      TRLTAB(1,14) = 7
      TRLTAB(3,14) = 65536
      RCODE(1,14)  = 0
      RDAT(1,1,14) = 900
      RDAT(2,1,14) = 901
      RDAT(3,1,14) = 907
C     ---- LOCATE case 13: no match, TRL(5) = TRL(2) --------------------
      TRLTAB(1,13) = 7
      TRLTAB(2,13) = 65536
      RCODE(1,13)  = 0
      RDAT(1,1,13) = 800
      RCODE(2,13)  = 0
      RDAT(1,2,13) = 800
      SSWTAB(13)   = 1
C
C     ================= PRELOC cases 1..5 ===============================
      DO 100 CASE = 1, 4
         NOPEN  = 0
         NFWD   = 0
         NREW   = 0
         NRDTRL = 0
         NSSW   = 0
         NREAD  = 0
         NMES   = 0
         MESNO  = 0
         MESPARM = 0
         MESNAM(1) = 0
         MESNAM(2) = 0
         BUF(1) = -1
         BUF(2) = -1
         FILE   = 500 + CASE
         ALTFLG = 0
         CALL PRELOC ( *110, BUF, FILE )
         WRITE(6,900) CASE, 'PRLC', 0, 0, BUF(1), BUF(2), FILE,
     1                 NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD,
     2                 MESNO, MESPARM
         GO TO 100
  110    ALTFLG = 1
         WRITE(6,900) CASE, 'PRLC', 1, 0, BUF(1), BUF(2), FILE,
     1                 NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD,
     2                 MESNO, MESPARM
  100 CONTINUE
C
C     ================= LOCATE cases 6..13 ==============================
      DO 200 CASE = 6, 14
         NOPEN  = 0
         NFWD   = 0
         NREW   = 0
         NRDTRL = 0
         NSSW   = 0
         NREAD  = 0
         NMES   = 0
         MESNO  = 0
         MESPARM = 0
         MESNAM(1) = 0
         MESNAM(2) = 0
         BUF(1) = 600 + CASE
         BUF(2) = -1
         ID(1)  = 900
         ID(2)  = 1
         IF (CASE .EQ. 14) ID(2) = 17
         FLG    = -1
         CALL LOCATE ( *210, BUF, ID, FLG )
         WRITE(6,900) CASE, 'LCTE', 0, FLG, BUF(1), BUF(2), ID(1),
     1                 NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD,
     2                 MESNO, MESPARM
         GO TO 200
  210    WRITE(6,900) CASE, 'LCTE', 1, FLG, BUF(1), BUF(2), ID(1),
     1                 NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD,
     2                 MESNO, MESPARM
  200 CONTINUE
C
C     ================= PRELOC case 5: fatal, so it runs last ===========
      CASE   = 5
      NOPEN  = 0
      NFWD   = 0
      NREW   = 0
      NRDTRL = 0
      NSSW   = 0
      NREAD  = 0
      NMES   = 0
      MESNO  = 0
      MESPARM = 0
      MESNAM(1) = 0
      MESNAM(2) = 0
      BUF(1) = -1
      BUF(2) = -1
      FILE   = 505
      CALL PRELOC ( *120, BUF, FILE )
      WRITE(6,900) CASE, 'PRLC', 0, 0, BUF(1), BUF(2), FILE,
     1              NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD,
     2              MESNO, MESPARM
      GO TO 130
  120 WRITE(6,900) CASE, 'PRLC', 1, 0, BUF(1), BUF(2), FILE,
     1              NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD,
     2              MESNO, MESPARM
  130 CONTINUE
      STOP
  900 FORMAT('CASE',I3,1X,A4,1X,'RET',I2,1X,'FLG',I6,1X,'BUF',2I6,
     1       1X,'ID',I6,1X,'CNT',6I3,1X,'MSG',I4,1X,I6)
      END
C
      SUBROUTINE RDTRL ( TRL )
C     Test double for mds/rdtrl.f.  Copies the per-case trailer image.
      INTEGER TRL(7), K
      INTEGER CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      INTEGER TRLTAB
      COMMON /DRVST / CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      COMMON /DRVTR / TRLTAB(7,16)
      NRDTRL = NRDTRL + 1
      DO 10 K = 1, 7
         TRL(K) = TRLTAB(K,CASE)
   10 CONTINUE
      RETURN
      END
C
      SUBROUTINE OPEN ( *, FILE, BUFF, OP )
C     Test double for mds/open.f.
      INTEGER FILE, BUFF(1), OP
      INTEGER CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      INTEGER OPENTAB
      COMMON /DRVST / CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      COMMON /DRVOP / OPENTAB(16)
      NOPEN = NOPEN + 1
      IF (OPENTAB(CASE) .EQ. 1) RETURN 1
      RETURN
      END
C
      SUBROUTINE FWDREC ( *, FILE )
C     Test double for mds/fwdrec.f.
      INTEGER FILE
      INTEGER CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      INTEGER FWDTAB
      COMMON /DRVST / CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      COMMON /DRVFW / FWDTAB(16)
      NFWD = NFWD + 1
      IF (FWDTAB(CASE) .EQ. 1) RETURN 1
      RETURN
      END
C
      SUBROUTINE READ ( *, *, FILE, IDATA, N, IEORFL, M )
C     Test double for mds/read.f.  The per-case script decides the return.
      INTEGER FILE, IDATA(3), N, IEORFL, M, K, CODE
      INTEGER CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      INTEGER RCODE, RDAT
      COMMON /DRVST / CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      COMMON /DRVRD / RCODE(4,16), RDAT(3,4,16)
      NREAD = NREAD + 1
      CODE  = RCODE(NREAD,CASE)
      IF (CODE .EQ. 1) RETURN 1
      IF (CODE .EQ. 2) RETURN 2
      DO 10 K = 1, N
         IDATA(K) = RDAT(K,NREAD,CASE)
   10 CONTINUE
      M = N
      RETURN
      END
C
      SUBROUTINE REWIND ( FILE )
C     Test double for mds/rewind.f.
      INTEGER FILE
      COMMON /DRVST / CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      NREW = NREW + 1
      RETURN
      END
C
      SUBROUTINE SSWTCH ( NBIT, J )
C     Test double for mis/sswtch.f.
      INTEGER NBIT, J
      INTEGER CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      INTEGER SSWTAB
      COMMON /DRVST / CASE, NOPEN, NFWD, NREW, NRDTRL, NSSW, NREAD
      COMMON /DRVSS / SSWTAB(16)
      NSSW = NSSW + 1
      J    = SSWTAB(CASE)
      RETURN
      END
C
      INTEGER FUNCTION ANDF ( I, J )
C     Test double for the bitwise AND used by LOCATE.
      INTEGER I, J
      ANDF = IAND(I,J)
      RETURN
      END
C
      SUBROUTINE MESAGE ( NO, PARM, NAME )
C     Test double for mis/mesage.f.  A negative code is fatal: the real
C     MESAGE aborts the job, so the stub prints the message and stops.
      INTEGER NO, PARM, NAME(2)
      INTEGER MESNO, MESPARM, MESNAM, NMES
      COMMON /DRVMS / MESNO, MESPARM, MESNAM(2), NMES
      IF (NO .LT. 0) THEN
         WRITE(6,900) NO, PARM, NAME(1), NAME(2)
  900    FORMAT('MESAGE',1X,I4,1X,I6,1X,2A4)
         STOP
      END IF
      NMES     = NMES + 1
      MESNO    = NO
      MESPARM  = PARM
      MESNAM(1) = NAME(1)
      MESNAM(2) = NAME(2)
      RETURN
      END
