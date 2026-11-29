C     CPYSTR parity driver.  Fixed input, fixed-format output only.
C
C     GETSTR, PUTSTR, ENDPUT and ENDGET are stubbed with a deterministic
C     model of the /XNSTRN/ string buffer so that CPYSTR's own logic --
C     the concatenation test, the NPREV arithmetic, the precision branch
C     and the null-record path -- is what the golden pins down.
C
      PROGRAM CPYDRV
      INTEGER INBLK(15), OUTBLK(15), FLAG, COL
      INTEGER PRC(2), WORDS(4), RLCMPX(4)
      COMMON /TYPE  / PRC, WORDS, RLCMPX
      COMMON /ZZZZZZ/ XNS(500)
      DOUBLE PRECISION XND(1)
      INTEGER IBUF(500)
      EQUIVALENCE (XNS(1),XND(1)), (XNS(1),IBUF(1))
      INTEGER NGET, NGSTR, GSTART(20), GLEN(20), GREC(20)
      COMMON /GSCR/ NGET, NGSTR, GSTART, GLEN, GREC
      INTEGER OPOS, OCAP
      COMMON /PSCR/ OPOS, OCAP
      INTEGER K
C
C     /TYPE/ as the machine-dependent initialization leaves it.
C
      PRC(1)    = 1
      PRC(2)    = 2
      WORDS(1)  = 1
      WORDS(2)  = 2
      WORDS(3)  = 2
      WORDS(4)  = 4
      RLCMPX(1) = 1
      RLCMPX(2) = 1
      RLCMPX(3) = 2
      RLCMPX(4) = 2
C
C     Case 1: single precision, two non-contiguous strings, both fit.
C
      K = 1
      CALL RESET(IBUF)
      NGSTR = 2
      GSTART(1) = 1
      GLEN(1)   = 3
      GREC(1)   = 1
      GSTART(2) = 4
      GLEN(2)   = 2
      GREC(2)   = 2
      CALL SEED(INBLK, OUTBLK, 1, 101, 6)
      FLAG = 0
      COL  = 0
      CALL CPYSTR(INBLK, OUTBLK, FLAG, COL)
      CALL SHOW(K, INBLK, OUTBLK, IBUF)
C
C     Case 2: single precision, second string contiguous with the first.
C
      K = 2
      CALL RESET(IBUF)
      NGSTR = 2
      GSTART(1) = 1
      GLEN(1)   = 3
      GREC(1)   = 1
      GSTART(2) = 4
      GLEN(2)   = 2
      GREC(2)   = 4
      CALL SEED(INBLK, OUTBLK, 1, 101, 6)
      FLAG = 0
      COL  = 0
      CALL CPYSTR(INBLK, OUTBLK, FLAG, COL)
      CALL SHOW(K, INBLK, OUTBLK, IBUF)
C
C     Case 3: single precision, one string split over two output strings.
C
      K = 3
      CALL RESET(IBUF)
      NGSTR = 1
      GSTART(1) = 1
      GLEN(1)   = 5
      GREC(1)   = 1
      CALL SEED(INBLK, OUTBLK, 1, 101, 3)
      FLAG = 0
      COL  = 0
      CALL CPYSTR(INBLK, OUTBLK, FLAG, COL)
      CALL SHOW(K, INBLK, OUTBLK, IBUF)
C
C     Case 4: double precision, one string.
C
      K = 4
      CALL RESET(IBUF)
      NGSTR = 1
      GSTART(1) = 1
      GLEN(1)   = 2
      GREC(1)   = 1
      CALL SEED(INBLK, OUTBLK, 2, 201, 4)
      FLAG = 0
      COL  = 0
      CALL CPYSTR(INBLK, OUTBLK, FLAG, COL)
      CALL SHOW(K, INBLK, OUTBLK, IBUF)
C
C     Case 5: no strings in the record -- the null-record path.
C
      K = 5
      CALL RESET(IBUF)
      NGSTR = 0
      CALL SEED(INBLK, OUTBLK, 1, 101, 6)
      FLAG = 0
      COL  = 0
      CALL CPYSTR(INBLK, OUTBLK, FLAG, COL)
      CALL SHOW(K, INBLK, OUTBLK, IBUF)
C
C     Case 6: FLAG .NE. 0 -- the first GETSTR has already been made.
C
      K = 6
      CALL RESET(IBUF)
      NGSTR = 1
      GSTART(1) = 1
      GLEN(1)   = 3
      GREC(1)   = 1
      CALL SEED(INBLK, OUTBLK, 1, 101, 6)
      FLAG = 1
      COL  = 0
      CALL CPYSTR(INBLK, OUTBLK, FLAG, COL)
      CALL SHOW(K, INBLK, OUTBLK, IBUF)
C
C     Case 7: COL .NE. 0 overrides INBLK(12).
C
      K = 7
      CALL RESET(IBUF)
      NGSTR = 1
      GSTART(1) = 1
      GLEN(1)   = 2
      GREC(1)   = 1
      CALL SEED(INBLK, OUTBLK, 1, 101, 6)
      FLAG = 0
      COL  = 7
      CALL CPYSTR(INBLK, OUTBLK, FLAG, COL)
      CALL SHOW(K, INBLK, OUTBLK, IBUF)
      STOP
      END
C
      SUBROUTINE RESET(IBUF)
      INTEGER IBUF(500), I
      DO 10 I = 1,500
      IBUF(I) = 1000 + I
   10 CONTINUE
      RETURN
      END
C
      SUBROUTINE SEED(INBLK, OUTBLK, ITYPE, IPOS, ICAP)
      INTEGER INBLK(15), OUTBLK(15), ITYPE, IPOS, ICAP
      INTEGER I, NGET, NGSTR, GSTART(20), GLEN(20), GREC(20)
      COMMON /GSCR/ NGET, NGSTR, GSTART, GLEN, GREC
      INTEGER OPOS, OCAP
      COMMON /PSCR/ OPOS, OCAP
      DO 10 I = 1,15
      INBLK(I)  = 0
      OUTBLK(I) = 0
   10 CONTINUE
      INBLK(1)  = 101
      INBLK(2)  = ITYPE
      INBLK(3)  = 0
      INBLK(12) = 3
      OUTBLK(1) = 102
      NGET = 0
      OPOS = IPOS
      OCAP = ICAP
      RETURN
      END
C
      SUBROUTINE SHOW(K, INBLK, OUTBLK, IBUF)
      INTEGER K, INBLK(15), OUTBLK(15), IBUF(500), I
      INTEGER NGET, NGSTR, GSTART(20), GLEN(20), GREC(20)
      COMMON /GSCR/ NGET, NGSTR, GSTART, GLEN, GREC
      INTEGER OPOS, OCAP
      COMMON /PSCR/ OPOS, OCAP
      WRITE (6,900) K
  900 FORMAT ('CASE',I3)
      WRITE (6,901) (INBLK(I),I=1,15)
  901 FORMAT (' IN ',15I5)
      WRITE (6,901) (OUTBLK(I),I=1,15)
      WRITE (6,902) (IBUF(I),I=1,20)
  902 FORMAT (' INB',20I5)
      WRITE (6,902) (IBUF(I),I=101,120)
      WRITE (6,902) (IBUF(I),I=401,420)
      WRITE (6,903) NGET, OPOS, OCAP
  903 FORMAT (' CNT',3I5)
      RETURN
      END
C
C     Deterministic stand-ins for the four /XNSTRN/ routines.
C
      SUBROUTINE GETSTR (*,INBLK)
      INTEGER INBLK(15)
      INTEGER NGET, NGSTR, GSTART(20), GLEN(20), GREC(20)
      COMMON /GSCR/ NGET, NGSTR, GSTART, GLEN, GREC
      NGET = NGET + 1
      IF (NGET .GT. NGSTR) RETURN 1
      INBLK(4) = GREC(NGET)
      INBLK(5) = GSTART(NGET)
      INBLK(6) = GLEN(NGET)
      RETURN
      END
C
      SUBROUTINE PUTSTR (BLOCK)
      INTEGER BLOCK(15)
      INTEGER OPOS, OCAP
      COMMON /PSCR/ OPOS, OCAP
      BLOCK(5) = OPOS
      BLOCK(6) = OCAP
      BLOCK(7) = 0
      RETURN
      END
C
      SUBROUTINE ENDPUT (BLOCK)
      INTEGER BLOCK(15)
      INTEGER OPOS, OCAP
      COMMON /PSCR/ OPOS, OCAP
      OPOS = OPOS + BLOCK(7)
      RETURN
      END
C
      SUBROUTINE ENDGET (BLOCK)
      INTEGER BLOCK(15)
      RETURN
      END
