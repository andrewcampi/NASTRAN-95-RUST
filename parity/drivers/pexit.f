      PROGRAM PEXITDR
C     Fixed-input driver for PEXIT.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     PEXIT is the end-of-job epilogue.  It calls MSGWRT, WALTIM, CPUTIM,
C     NASLNK, DBMSTF and EXIT, all of which are machine/system routines, so
C     the driver supplies deterministic stand-ins for each of them.  The
C     stand-ins print a fixed marker so the golden proves which branch of
C     PEXIT was taken.
C
C     EXIT: the oracle ends with CALL EXIT(0), which gfortran resolves to
C     its intrinsic and which terminates the process.  The driver therefore
C     runs ONE case per invocation, selected by a list-directed read of the
C     case number from stdin, and the golden is the concatenation of the
C     six runs.  The pinned compile flags are used unchanged.
C
C     NASLNK: the pinned baseline applies patches/nastran95.patch, whose
C     only pexit.f hunk renames the gfortran intrinsic LINK to NASLNK.
C     The driver is built against that same reviewed source, so the stub
C     below is named NASLNK.
C
C     LE(17) is INTEGER in the oracle and is written with 17A4, i.e. each
C     word is transferred as its 4 stored characters.  The driver fills it
C     through a CHARACTER*68 overlay so the content is readable text.
C
C     Cases:
C       1  MACH=5, NMSG=0, ICPFLG=0, LE(1)/LE(2) not -1
C          -> header, then ' TOTAL CPU TIME' (MACH .LE. 5)
C       2  MACH=6  -> header, then ' TOTAL WALL CLOCK TIME' (MACH .GT. 5)
C       3  MACH=4, NOSBE=7 -> I = T (REAL->INTEGER), no CPU line, NASLNK
C       4  LE(1)=LE(2)=-1, LE(9) .GE. 0 -> J=3, 6A4 of LE(3..8)
C       5  LE(1)=LE(2)=-1, LE(9) .LT. 0 -> J=5, 4A4 of LE(5..8)
C       6  NMSG=3, ICPFLG=1 -> MSGWRT called and the dictionary line
C          written to IRDICT (unit 6 here)
      INTEGER       LE(17), DATE(3), HH, MM, SS
      CHARACTER*68  LECHR
      EQUIVALENCE   (LE(1), LECHR)
      INTEGER       MACH
      INTEGER       NMSG
      INTEGER       IRDICT
      INTEGER       ISYSTM(100), NOUT, NOSBE, ICPFLG
      EQUIVALENCE   (ISYSTM( 2),NOUT  ), (ISYSTM(76),NOSBE),
     1              (ISYSTM(82),ICPFLG),
     2              (ISYSTM(15),DATE  )
      COMMON / OUTPUT / LE
      COMMON / MACHIN / MACH
      COMMON / MSGX   / NMSG
      COMMON / RESDIC / IRDICT
      COMMON / SYSTEM / ISYSTM
      EXTERNAL PEXIT
      INTEGER K, I
C
      READ (5,*) K
C
C     FIXED PER-CASE INPUTS
C
      LECHR = 'JOB TITLE ONE   LINE TWO    LINE THREE  LINE FOUR   LINE FIVE   SIX '
      DO 10 I = 1, 100
        ISYSTM(I) = 0
   10 CONTINUE
      NOUT   = 6
      NOSBE  = 0
      ICPFLG = 0
      NMSG   = 0
      IRDICT = 6
      MACH   = 5
      DATE(1) = 95
      DATE(2) = 7
      DATE(3) = 4
C
      IF (K .EQ. 2) THEN
        MACH = 6
      ELSE IF (K .EQ. 3) THEN
        MACH  = 4
        NOSBE = 7
      ELSE IF (K .EQ. 4) THEN
        LE(1) = -1
        LE(2) = -1
        LE(9) = 0
      ELSE IF (K .EQ. 5) THEN
        LE(1) = -1
        LE(2) = -1
        LE(9) = -1
      ELSE IF (K .EQ. 6) THEN
        NMSG   = 3
        ICPFLG = 1
      END IF
C
      WRITE (6,900) K
      CALL PEXIT
      STOP
C
  900 FORMAT ('--- CASE ',I1,' BEGIN ---')
      END
C
      SUBROUTINE MSGWRT
C     Deterministic stand-in: proves the NMSG .GT. 0 branch was taken.
      WRITE (6,900)
  900 FORMAT ('MSGWRT CALLED')
      RETURN
      END
C
      SUBROUTINE WALTIM ( ITIME )
C     Deterministic stand-in for the wall clock: 3725 s = 1h 2m 5s.
      INTEGER ITIME
      ITIME = 3725
      RETURN
      END
C
      SUBROUTINE CPUTIM ( ITIME, T, IFLAG )
C     Deterministic stand-in for the CPU clock: 12345 s, T = 678.9.
      INTEGER ITIME, IFLAG
      REAL    T
      ITIME = 12345
      T     = 678.9
      RETURN
      END
C
      SUBROUTINE NASLNK ( I1, I2, I3 )
C     Deterministic stand-in: proves the MACH=4 / NOSBE .GT. 0 branch.
      INTEGER I1, I2, I3
      WRITE (6,900) I1, I2, I3
  900 FORMAT ('NASLNK CALLED ',3I4)
      RETURN
      END
C
      SUBROUTINE DBMSTF
C     Deterministic stand-in: proves the epilogue reached DBMSTF.
      WRITE (6,900)
  900 FORMAT ('DBMSTF CALLED')
      RETURN
      END
