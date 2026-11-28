      PROGRAM SORTIDRV
C     Fixed-input parity driver for SORTI (mis/sorti.f).
C
C     SORTI (INPFL,OUTFL,NWDS,KEYWRD,L,NX) sorts the in-core table
C     L(NWDS,1..LEN) where LEN = NX/NWDS.  SORTI2 is the same routine with
C     KEY2 = 2 (two-key sort).  This driver exercises the in-core path only
C     (INPFL = 0, OUTFL = 0); the file-sort path needs the NASTRAN GINO
C     OPEN/READ/WRITE/CLOSE modules and is not reachable from a unit driver.
C
C     The dummy argument is L(NWDS,2), so the actual array passed in must
C     have leading dimension exactly NWDS.  The driver therefore keeps one
C     array per NWDS used: LA(2,20) for NWDS = 2 and LB(3,20) for NWDS = 3.
C
C     The routine reads two machine constants from labelled COMMON:
C       COMMON /SYSTEM/ SYSBUF,DUM38(38),NBPW   -- bits per word
C       COMMON /TWO   / TWO(16)                 -- 2**16 in the original
C     The driver sets them explicitly so the exercised code path is fixed
C     and documented rather than inherited from a zero-filled COMMON:
C       ENV A: NBPW = 32, TWO(16) = 0      -- as the baseline binary is
C              built (BTSTRP sets only TWO(1), so TWO(16) is zero and the
C              test LEN.GE.TWO(16) is always true: a negative KEYWRD takes
C              the shuttle-exchange path at label 130).
C       ENV B: NBPW = 32, TWO(16) = 65536  -- the intended value of the
C              constant, so a negative KEYWRD takes the index-decoration
C              path (labels 30-37) followed by the modified shell sort.
C
C     MESAGE is not part of this ticket, so the driver supplies a stub that
C     prints only the error code (the PARM argument is uninitialized on the
C     -37 path in the original) and returns, letting the driver continue.
C
C     Prints deterministic, fixed-format text only (no dates, timing,
C     memory, or uninitialized values).  Each case prints the tag followed
C     by L(1..NWDS,1..LEN) in Fortran column-major order, I12 fields.
C
C     CASE 1: SORTI,  KEYWRD =  1, NWDS = 2, NX = 20, duplicate keys.
C     CASE 2: SORTI,  KEYWRD =  2, NWDS = 3, NX = 18, key in row 2.
C     CASE 3: SORTI2, KEYWRD =  1, NWDS = 3, NX = 18, duplicate first keys.
C     CASE 4: SORTI,  KEYWRD = -1, NWDS = 2, NX = 20, ENV A (shuttle).
C     CASE 5: SORTI,  KEYWRD = -1, NWDS = 2, NX = 20, ENV B (decorated).
C     CASE 6: SORTI2, KEYWRD = -1, NWDS = 3, NX = 18, ENV B (both keys
C             decorated).
C     CASE 7: NX = 1 < NWDS = 2 -- immediate return, L untouched.
C     CASE 8: NX = 11, NWDS = 2 -- NX not a multiple of NWDS, error -37.
C     CASE 9: KEYWRD = -1, ENV B, oversized primary key -- decoration gives
C             up at label 124 and the shuttle exchange finishes the sort.
C     CASE 10: SORTI2, KEYWRD = -1, ENV B, oversized secondary key --
C             decoration gives up at label 120.
      IMPLICIT NONE
      INTEGER LA(2,20), LB(3,20)
      INTEGER NWDS, KEYWRD, NX, INPFL, OUTFL, I, R
      INTEGER SYSBUF, DUM38(38), NBPW, TWO(16), NFILE(6), BUFIN
      COMMON /SETUP / NFILE, BUFIN
      COMMON /SYSTEM/ SYSBUF, DUM38, NBPW
      COMMON /TWO   / TWO
      EXTERNAL SORTI, SORTI2
C
C     CASE 1: single key in row 1, NWDS = 2, NX = 20.
      CALL FILL(LA, 2, 2, 20, 1)
      NWDS = 2
      KEYWRD = 1
      NX = 20
      INPFL = 0
      OUTFL = 0
      NBPW = 32
      TWO(16) = 0
      CALL SORTI(INPFL,OUTFL,NWDS,KEYWRD,LA,NX)
      WRITE(6,900) 'CASE1', ((LA(R,I),R=1,2),I=1,10)
C
C     CASE 2: key in row 2, NWDS = 3, NX = 18.
      CALL FILL(LB, 3, 3, 18, 2)
      NWDS = 3
      KEYWRD = 2
      NX = 18
      CALL SORTI(INPFL,OUTFL,NWDS,KEYWRD,LB,NX)
      WRITE(6,900) 'CASE2', ((LB(R,I),R=1,3),I=1,6)
C
C     CASE 3: two-key sort, NWDS = 3, NX = 18.
      CALL FILL(LB, 3, 3, 18, 1)
      NWDS = 3
      KEYWRD = 1
      NX = 18
      CALL SORTI2(INPFL,OUTFL,NWDS,KEYWRD,LB,NX)
      WRITE(6,900) 'CASE3', ((LB(R,I),R=1,3),I=1,6)
C
C     CASE 4: integer sort, ENV A -- TWO(16) = 0 sends it to the shuttle
C     exchange path, so the duplicate keys keep their input order.
      CALL FILL(LA, 2, 2, 20, 1)
      NWDS = 2
      KEYWRD = -1
      NX = 20
      NBPW = 32
      TWO(16) = 0
      CALL SORTI(INPFL,OUTFL,NWDS,KEYWRD,LA,NX)
      WRITE(6,900) 'CASE4', ((LA(R,I),R=1,2),I=1,10)
C
C     CASE 5: integer sort, ENV B -- TWO(16) = 65536, so the keys are
C     decorated with their indices, sorted by the modified shell sort, and
C     the indices are divided out again.
      CALL FILL(LA, 2, 2, 20, 1)
      NWDS = 2
      KEYWRD = -1
      NX = 20
      NBPW = 32
      TWO(16) = 65536
      CALL SORTI(INPFL,OUTFL,NWDS,KEYWRD,LA,NX)
      WRITE(6,900) 'CASE5', ((LA(R,I),R=1,2),I=1,10)
C
C     CASE 6: two-key integer sort, ENV B -- both key rows decorated.
      CALL FILL(LB, 3, 3, 18, 1)
      NWDS = 3
      KEYWRD = -1
      NX = 18
      NBPW = 32
      TWO(16) = 65536
      CALL SORTI2(INPFL,OUTFL,NWDS,KEYWRD,LB,NX)
      WRITE(6,900) 'CASE6', ((LB(R,I),R=1,3),I=1,6)
C
C     CASE 7: NX = 1 < NWDS = 2 -- the routine returns at label 350 before
C     touching L.
      CALL FILL(LA, 2, 2, 20, 1)
      NWDS = 2
      KEYWRD = 1
      NX = 1
      CALL SORTI(INPFL,OUTFL,NWDS,KEYWRD,LA,NX)
      WRITE(6,900) 'CASE7', ((LA(R,I),R=1,2),I=1,3)
C
C     CASE 8: NX = 11 is not a multiple of NWDS = 2 -- error -37.
      CALL FILL(LA, 2, 2, 20, 1)
      NWDS = 2
      KEYWRD = 1
      NX = 11
      CALL SORTI(INPFL,OUTFL,NWDS,KEYWRD,LA,NX)
      WRITE(6,900) 'CASE8', ((LA(R,I),R=1,2),I=1,3)
C
C     CASE 9: KEYWRD = -1, ENV B, but one key is too large to decorate
C     (|J| > LIMIT = (2**30-LEN)/LEN), so the primary-key decoration loop
C     gives up at label 124: it divides out the indices it already added and
C     falls into the shuttle exchange.
      CALL FILL(LA, 2, 2, 20, 1)
      LA(1,3) = 200000000
      NWDS = 2
      KEYWRD = -1
      NX = 20
      NBPW = 32
      TWO(16) = 65536
      CALL SORTI(INPFL,OUTFL,NWDS,KEYWRD,LA,NX)
      WRITE(6,900) 'CASE9', ((LA(R,I),R=1,2),I=1,10)
C
C     CASE 10: SORTI2, KEYWRD = -1, ENV B, with an oversized secondary key,
C     so the secondary-key decoration loop gives up at label 120: it divides
C     out the secondary indices, then the primary ones, then shuttles.
      CALL FILL(LB, 3, 3, 18, 1)
      LB(2,4) = 200000000
      NWDS = 3
      KEYWRD = -1
      NX = 18
      NBPW = 32
      TWO(16) = 65536
      CALL SORTI2(INPFL,OUTFL,NWDS,KEYWRD,LB,NX)
      WRITE(6,900) 'CASE10', ((LB(R,I),R=1,3),I=1,6)
      STOP
  900 FORMAT(A6,21I12)
      END
C
      SUBROUTINE FILL(L, LD, NWDS, NX, KEY)
C     Fills L(1..NWDS,1..NX/NWDS) with a fixed, scrambled table.
C     Row KEY holds the sort keys (with duplicates), the other rows hold
C     payload values that identify the original entry.
      IMPLICIT NONE
      INTEGER LD, NWDS, NX, KEY, L(LD,20), I, R, LEN
      INTEGER KEYS(12)
      DATA KEYS / 5, 3, 9, 1, 7, 3, 8, 1, 6, 2, 4, 0 /
      LEN = NX/NWDS
      DO 20 I = 1, 20
      DO 10 R = 1, LD
      L(R,I) = 0
   10 CONTINUE
   20 CONTINUE
      DO 30 I = 1, LEN
      L(KEY,I) = KEYS(I)
   30 CONTINUE
      DO 50 R = 1, NWDS
      IF (R .EQ. KEY) GO TO 50
      DO 40 I = 1, LEN
      L(R,I) = R*1000 + I
   40 CONTINUE
   50 CONTINUE
      RETURN
      END
C
      SUBROUTINE MESAGE(NO,PARM,NAME)
C     Stub for the NASTRAN message routine: prints the error code only.
C     PARM is deliberately not printed -- on the -37 path in SORTI it is
C     never assigned.
      IMPLICIT NONE
      INTEGER NO, PARM, NAME(2)
      WRITE(6,900) 'MESAGE', NO
  900 FORMAT(A6,I12)
      RETURN
      END
C
C     The file-sort path of SORTI calls the NASTRAN GINO routines OPEN,
C     READ, WRITE and CLOSE.  They are not part of this ticket and the
C     in-core path never reaches them, so the driver supplies traps: if one
C     is ever entered the driver prints a marker and stops, which proves the
C     exercised path stays in core.
C
      SUBROUTINE OPEN(*,FILE,BUF,OPT)
      IMPLICIT NONE
      INTEGER FILE, BUF(1), OPT
      WRITE(6,900) 'TRAPOP', FILE
  900 FORMAT(A6,I12)
      STOP 1
      END
C
      SUBROUTINE READ(*,*,FILE,DATA,N,EOR,FLAG)
      IMPLICIT NONE
      INTEGER FILE, DATA(1), N, EOR, FLAG
      WRITE(6,900) 'TRAPRD', FILE
  900 FORMAT(A6,I12)
      STOP 1
      END
C
      SUBROUTINE WRITE(FILE,DATA,N,EOR)
      IMPLICIT NONE
      INTEGER FILE, DATA(1), N, EOR
      WRITE(6,900) 'TRAPWR', FILE
  900 FORMAT(A6,I12)
      STOP 1
      END
C
      SUBROUTINE CLOSE(FILE,OPT)
      IMPLICIT NONE
      INTEGER FILE, OPT
      WRITE(6,900) 'TRAPCL', FILE
  900 FORMAT(A6,I12)
      STOP 1
      END
