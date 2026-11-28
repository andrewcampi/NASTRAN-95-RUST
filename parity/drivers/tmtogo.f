      PROGRAM TMTOGODR
C     Fixed-input driver for TMTOGO.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     TMTOGO ( TOGO ) computes the time remaining:
C
C       CALL KLOCK (TNOW)
C       TBEGIN = TMBEGN
C       TOGO   = TPROB - (TNOW - TBEGIN)
C
C     KLOCK is a machine clock routine, so the driver supplies its own
C     deterministic KLOCK that returns a fixed value from COMMON /KLCK/.
C     TPROB comes from COMMON /STIME/.
C
C     NOTE ON TMBEGN: the oracle declares
C
C       INTEGER TBEGIN, TPROB,TNOW,TOGO
C       COMMON /SYSTEM/ XSYS(17),TMBEGN
C
C     TMBEGN is NOT in the INTEGER list and there is no IMPLICIT NONE, so
C     by the implicit T -> REAL rule TMBEGN is a REAL word of /SYSTEM/.
C     The driver therefore declares it REAL too, and TBEGIN = TMBEGN is a
C     REAL -> INTEGER truncation toward zero.  The fractional cases below
C     make that truncation visible.
C
C     The cases cover elapsed > 0, a fractional TMBEGN, elapsed = 0,
C     elapsed < 0 (clock went backwards), a negative TOGO, a negative
C     TMBEGN, and all-zero.
      INTEGER       TOGO, TPROB, TNOW
      INTEGER       XSYS(17)
      REAL          TMBEGN
      COMMON / SYSTEM / XSYS, TMBEGN
      COMMON / STIME  / TPROB
      COMMON / KLCK   / TNOW
      EXTERNAL TMTOGO
      INTEGER K
C
      DO 100 K = 1, 7
C
C       FIXED PER-CASE INPUTS
C
        IF (K .EQ. 1) THEN
          TMBEGN = 1000.0
          TNOW   = 1300
          TPROB  = 5000
        ELSE IF (K .EQ. 2) THEN
          TMBEGN = 1000.75
          TNOW   = 1300
          TPROB  = 5000
        ELSE IF (K .EQ. 3) THEN
          TMBEGN = 1000.0
          TNOW   = 1000
          TPROB  = 5000
        ELSE IF (K .EQ. 4) THEN
          TMBEGN = 1000.0
          TNOW   = 900
          TPROB  = 5000
        ELSE IF (K .EQ. 5) THEN
          TMBEGN = 1000.0
          TNOW   = 2000
          TPROB  = 500
        ELSE IF (K .EQ. 6) THEN
          TMBEGN = -2.5
          TNOW   = 0
          TPROB  = 100
        ELSE
          TMBEGN = 0.0
          TNOW   = 0
          TPROB  = 0
        END IF
C
        CALL TMTOGO ( TOGO )
C
        WRITE (6,900) K, TMBEGN, TNOW, TPROB, TOGO
  100 CONTINUE
      STOP
C
  900 FORMAT ('CASE ',I1,' TBEGIN=',F10.3,' TNOW=',I8,' TPROB=',I8,
     1        ' TOGO=',I8)
      END
C
      SUBROUTINE KLOCK ( ITIME )
C     Deterministic stand-in for the machine clock: returns the value the
C     driver placed in COMMON /KLCK/.
      INTEGER ITIME, KTNOW
      COMMON / KLCK / KTNOW
      ITIME = KTNOW
      RETURN
      END
