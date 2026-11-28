      PROGRAM FREADDR
C     Fixed-input driver for FREAD ( mis/fread.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     FREAD ( mis/fread.f ) has four dummy arguments:
C
C       SUBROUTINE FREAD (FILE,BLOCK,N,EOR)
C       INTEGER FILE,EOR
C       REAL BLOCK(1),SUBNAM(2)
C       DATA SUBNAM / 4H FRE,4HAD  /
C       CALL READ (*100,*101,FILE,BLOCK,N,EOR,K)
C       RETURN
C     100 K = -2
C       GO TO 110
C     101 K = -3
C     110 CALL MESAGE (K,FILE,SUBNAM)
C       GO TO 110
C
C     READ ( mds/read.f ) and MESAGE ( mis/mesage.f ) are separate modules
C     and are not part of this ticket, so both are stubbed below as separate
C     program units.  The READ stub records the arguments FREAD handed it and
C     takes the alternate return selected by the file number, which is the
C     only input FREAD's own logic depends on.
C
C     CASE 1: READ returns normally.  The stub fills BLOCK and sets EOR, so
C             the golden pins the argument order (FILE, BLOCK, N, EOR) and
C             the fact that FREAD returns without touching them.
C     CASE 2: READ takes alternate return 1.  FREAD sets K = -2, calls
C             MESAGE(-2, FILE, ' FRE' 'AD  ') and never returns; the MESAGE
C             stub prints the message and stops the run, exactly as the real
C             MESAGE does for a negative (fatal) code.
C
C     Alternate return 2 (K = -3) is the symmetric arm and is covered by the
C     Rust unit test, because the Fortran cannot reach it in the same run:
C     the first fatal MESAGE ends the program.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -fno-automatic -ffixed-line-length-none \
C         -o /tmp/fread_drv parity/drivers/fread.f vendor/nastran95/mis/fread.f
      INTEGER FILE, EOR, I, NCALL, ARGSEEN(3)
      REAL    BLOCK(8)
      COMMON / DRVREAD / NCALL, ARGSEEN
      EXTERNAL FREAD
C
      NCALL = 0
      DO 5 I = 1, 8
         BLOCK(I) = -1.0
    5 CONTINUE
      EOR  = -9
      FILE = 201
      CALL FREAD( FILE, BLOCK, 4, EOR )
      WRITE(6,900) 1, FILE, EOR, NCALL, ARGSEEN(1), ARGSEEN(2),
     1             ARGSEEN(3), (BLOCK(I), I=1,5)
C
      NCALL = 0
      FILE  = 202
      CALL FREAD( FILE, BLOCK, 4, EOR )
      WRITE(6,900) 2, FILE, EOR, NCALL, ARGSEEN(1), ARGSEEN(2),
     1             ARGSEEN(3), (BLOCK(I), I=1,5)
  900 FORMAT('CASE ',I1,1X,I4,1X,I4,1X,I2,3(1X,I4),5(1X,F6.1))
      STOP
      END
C
      SUBROUTINE READ ( *, *, FILE, IDATA, N, IEORFL, M )
C     Test double for mds/read.f.  FREAD passes a REAL array for IDATA.
      INTEGER FILE, N, IEORFL, M
      REAL    IDATA(4)
      INTEGER NCALL, ARGSEEN(3)
      COMMON / DRVREAD / NCALL, ARGSEEN
      NCALL      = NCALL + 1
      ARGSEEN(1) = FILE
      ARGSEEN(2) = N
      ARGSEEN(3) = IEORFL
      M = 4
      IF (FILE .EQ. 202) RETURN 1
      IF (FILE .EQ. 203) RETURN 2
      IDATA(1) = 1.5
      IDATA(2) = 2.5
      IDATA(3) = 3.5
      IDATA(4) = 4.5
      IEORFL   = 1
      RETURN
      END
C
      SUBROUTINE MESAGE (NO, PARM, NAME)
C     Test double for mis/mesage.f.  A negative code is fatal in the real
C     routine, so the stub prints the queued message and stops the run.
      INTEGER NO, PARM, NAME(2)
      WRITE(6,900) NO, PARM, NAME(1), NAME(2)
  900 FORMAT('MESAGE ',I4,1X,I6,1X,2A4)
      STOP
      END
