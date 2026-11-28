      PROGRAM SORTDRV
C     Fixed-input driver for SORT ( mis/sort.f ).
C
C       SUBROUTINE SORT (IDUM,JDUM,NR,KEYWD,Z,NWDS)
C
C     Exercises the in-core integer sort path (ISORT=1, KEYWD>=0) and
C     the NWDS=0 early return.  Prints deterministic, fixed-format text
C     only (no dates, timing, memory, or uninitialized values).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/sort_drv parity/drivers/sort.f \
C         vendor/nastran95/mis/sort.f vendor/nastran95/mds/khrfn1.f
      COMMON /SYSTEM/ IBUF, NOUT, DM37(37), NBPW
      COMMON /MACHIN/ MACH, IJHLF(2), LQRO
      COMMON /TWO   / TWO(16)
      INTEGER Z( 64 )
      INTEGER NR, KEYWD, NWDS, I
      EXTERNAL SORT
C
      IBUF = 0
      NOUT = 6
      NBPW = 32
      MACH = 1
      LQRO = 0
      DO 5 I = 1, 16
         TWO( I ) = 2**( I - 1 )
    5 CONTINUE
C
C     CASE 1: 3 rows x 3 columns, sort by row 1.
      NR = 3
      NWDS = 9
      KEYWD = 1
      Z( 1 ) = 3
      Z( 2 ) = 30
      Z( 3 ) = 300
      Z( 4 ) = 1
      Z( 5 ) = 10
      Z( 6 ) = 100
      Z( 7 ) = 2
      Z( 8 ) = 20
      Z( 9 ) = 200
      CALL SORT( 0, 0, NR, KEYWD, Z, NWDS )
      WRITE(6,900) 1, NR, NWDS, KEYWD
      WRITE(6,901) ( Z( I ), I = 1, NWDS )
C
C     CASE 2: 2 rows x 3 columns, sort by row 2.
      NR = 2
      NWDS = 6
      KEYWD = 2
      Z( 1 ) = 5
      Z( 2 ) = 50
      Z( 3 ) = 4
      Z( 4 ) = 40
      Z( 5 ) = 6
      Z( 6 ) = 60
      CALL SORT( 0, 0, NR, KEYWD, Z, NWDS )
      WRITE(6,900) 2, NR, NWDS, KEYWD
      WRITE(6,901) ( Z( I ), I = 1, NWDS )
C
C     CASE 3: NWDS = 0 -> immediate return.
      NR = 3
      NWDS = 0
      KEYWD = 1
      CALL SORT( 0, 0, NR, KEYWD, Z, NWDS )
      WRITE(6,900) 3, NR, NWDS, KEYWD
      WRITE(6,901) ( Z( I ), I = 1, 3 )
C
C     CASE 4: 4 rows x 2 columns, sort by row 1, duplicates.
      NR = 4
      NWDS = 8
      KEYWD = 1
      Z( 1 ) = 2
      Z( 2 ) = 20
      Z( 3 ) = 21
      Z( 4 ) = 11
      Z( 5 ) = 1
      Z( 6 ) = 10
      Z( 7 ) = 12
      Z( 8 ) = 13
      CALL SORT( 0, 0, NR, KEYWD, Z, NWDS )
      WRITE(6,900) 4, NR, NWDS, KEYWD
      WRITE(6,901) ( Z( I ), I = 1, NWDS )
      STOP
  900 FORMAT('CASE ',I1,' NR=',I3,' NWDS=',I3,' KEYWD=',I3)
  901 FORMAT('Z ',8I6)
      END
