      PROGRAM FNAMEDR
C     Fixed-input driver for FNAME ( mis/fname.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     FNAME ( mis/fname.f ) has two dummy arguments:
C
C       SUBROUTINE FNAME (FILE,NAME)
C       INTEGER FIAT,FILE,FIST,NAME(2)
C       COMMON /XFIST / FIST(2)
C       COMMON /XFIAT / FIAT(1)
C       DATA    NBLANK/ 4H    /
C       DATA    NON1  , NON2  / 4H (NO,4HNE) /
C       N = FIST(2)*2 + 2
C       DO 10 J=3,N,2
C       IF (FILE .EQ. FIST(J)) GO TO 20
C    10 CONTINUE
C       NAME(1) = NON1
C       NAME(2) = NON2
C       RETURN
C    20 K = FIST(J+1)
C       IF (K) 21,21,30
C    21 CONTINUE
C       NAME(1) = FILE
C       NAME(2) = NBLANK
C       RETURN
C    30 IX = FIST(J+1) + 2
C       NAME(1) = FIAT(IX  )
C       NAME(2) = FIAT(IX+1)
C       RETURN
C
C     The driver declares the two COMMON blocks larger than FNAME does so
C     the FIST entries and the FIAT descriptors can be seeded.  The cases
C     cover every arm: file absent from FIST, FIST entry zero, FIST entry
C     negative, and FIST entry positive (the FIAT descriptor path).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/fname_drv \
C         parity/drivers/fname.f vendor/nastran95/mis/fname.f
      INTEGER FIST(40), FIAT(40), NAME(2), FILE, K, CASE
      COMMON /XFIST / FIST
      COMMON /XFIAT / FIAT
      EXTERNAL FNAME
C
C     ---- seed the FIST: four files, one per FIST-entry arm ------------
C     FIST(2) is the file count, so N = FIST(2)*2 + 2 = 10.
      DO 5 K = 1, 40
         FIST(K) = 0
         FIAT(K) = 0
    5 CONTINUE
      FIST(2)  = 4
      FIST(3)  = 101
      FIST(4)  = 0
      FIST(5)  = 102
      FIST(6)  = -3
      FIST(7)  = 103
      FIST(8)  = 5
      FIST(9)  = 104
      FIST(10) = 7
C
C     ---- seed the FIAT descriptors the positive arm reads -------------
C     File 103 -> IX = 5 + 2 = 7, file 104 -> IX = 7 + 2 = 9.
      FIAT(7)  = 4HABCD
      FIAT(8)  = 4HEFGH
      FIAT(9)  = 4HIJKL
      FIAT(10) = 4HMNOP
C
      DO 100 CASE = 1, 6
         IF (CASE .EQ. 1) FILE = 101
         IF (CASE .EQ. 2) FILE = 102
         IF (CASE .EQ. 3) FILE = 103
         IF (CASE .EQ. 4) FILE = 104
         IF (CASE .EQ. 5) FILE = 999
         IF (CASE .EQ. 6) FILE = 105
         NAME(1) = -1
         NAME(2) = -1
         CALL FNAME (FILE, NAME)
         WRITE(6,900) CASE, FILE, NAME(1), NAME(2), NAME(1), NAME(2)
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,I6,2(1X,I12),2(1X,Z8.8))
      END
