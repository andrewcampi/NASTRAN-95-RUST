C     WRTTRL / RDTRL parity driver.  Fixed input, fixed-format output only.
C
C     MESAGE and SSWTCH are stubbed; FNAME and ERRTRC are the real vendor
C     routines.  LSHIFT/RSHIFT/ANDF/ORF are the machine-dependent bit
C     primitives, supplied here with ISHFT/IAND/IOR.
C
      PROGRAM WRTDRV
      INTEGER FILBLK(7), FILBK(7)
      INTEGER FIAT(200), FIST(200), ISAV(6), SYSTEM(175)
      INTEGER L15, L8, LOUT, MACH
      CHARACTER UFM*23,UWM*25,UIM*29,SFM*25,SWM*27
      COMMON /XMSSG / UFM,UWM,UIM,SFM,SWM
      COMMON /MACHIN/ MACH
      COMMON /XFIAT / FIAT
      COMMON /XFIST / FIST
      COMMON /XSORTX/ ISAV
      COMMON /L15 L8/ L15,L8
      COMMON /SYSTEM/ SYSTEM
      COMMON /LOGOUT/ LOUT
      INTEGER K, I
C
      SYSTEM(2)  = 6
      SYSTEM(24) = 8
      SYSTEM(40) = 32
      LOUT = 6
      SFM  = ' '
      SWM  = ' '
C
C     Case 1: ICFIAT=8, pack the trailer into three FIAT words.
C
      K = 1
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 201, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 2: ICFIAT=11, store the six trailer words unpacked.
C
      K = 2
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 11
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 201, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 3: density conversion -- FILBLK(7) has the next-to-sign bit.
C
      K = 3
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 201, 10, 10, 1, 1, 0, 1073742824)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 4: density conversion skipped -- FILBLK(5) is out of 1..4.
C
      K = 4
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 201, 10, 10, 1, 5, 0, 1073742824)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 5: FIAT(INDEX) negative -- copy to the equivalenced file.
C
      K = 5
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      FIAT(3) = 2
      FIAT(9) = -5
      FIAT(4) = -5
      FIAT(12) = 0
      CALL TRL(FILBLK, 201, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 6: file 199 is remapped to 101.
C
      K = 6
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 199, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 7: DIAG 8 and 15 on -- the mis-labelled square diagnostic.
C
      K = 7
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 1
      L15 = 1
      CALL TRL(FILBLK, 201, 10, 20, 1, 1, 0, 1073741824)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 8: a 100-series file is rejected with MESAGE(-40).
C
      K = 8
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 150, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 9: RDTRL unpacks an 8-word FIAT entry.
C
      K = 9
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      FIAT(12) = 655360 + 10
      FIAT(13) = 1310720 + 20
      FIAT(14) = 1966080 + 30
      CALL TRL(FILBK, 201, 0, 0, 0, 0, 0, 0)
      CALL RDTRL(FILBK)
      CALL SHOW(K, FILBK, FIAT, ISAV)
C
C     Case 10: RDTRL reads an 11-word FIAT entry directly.
C
      K = 10
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 11
      FIAT(12) = 11
      FIAT(13) = 22
      FIAT(14) = 33
      FIAT(17) = 44
      FIAT(18) = 55
      FIAT(19) = 66
      CALL TRL(FILBK, 201, 0, 0, 0, 0, 0, 0)
      CALL RDTRL(FILBK)
      CALL SHOW(K, FILBK, FIAT, ISAV)
C
C     Case 11: RDTRL on a file that is not in the FIST.
C
      K = 11
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      CALL TRL(FILBK, 777, 0, 0, 0, 0, 0, 0)
      CALL RDTRL(FILBK)
      CALL SHOW(K, FILBK, FIAT, ISAV)
C
C     Case 12: file 301 -- the trailer is also saved in ISAV.
C
      K = 12
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 301, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 13: file 301 with ICFIAT=11 -- ISAV(4..6) are filled too.
C
      K = 13
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 11
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 301, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
C
C     Case 14: WRTTRL on a file that is not in the FIST -- MESAGE(-11)
C     is fatal, so this case is last.
C
      K = 14
      CALL RESET(FIAT, FIST, ISAV)
      SYSTEM(24) = 8
      L8 = 0
      L15 = 0
      CALL TRL(FILBLK, 777, 10, 20, 1, 1, 0, 0)
      CALL WRTTRL(FILBLK)
      CALL SHOW(K, FILBLK, FIAT, ISAV)
      STOP
      END
C
      SUBROUTINE TRL(FILBLK, I1, I2, I3, I4, I5, I6, I7)
      INTEGER FILBLK(7), I1, I2, I3, I4, I5, I6, I7
      FILBLK(1) = I1
      FILBLK(2) = I2
      FILBLK(3) = I3
      FILBLK(4) = I4
      FILBLK(5) = I5
      FILBLK(6) = I6
      FILBLK(7) = I7
      RETURN
      END
C
      SUBROUTINE RESET(FIAT, FIST, ISAV)
      INTEGER FIAT(200), FIST(200), ISAV(6), I
      DO 10 I = 1,200
      FIAT(I) = 0
      FIST(I) = 0
   10 CONTINUE
      DO 20 I = 1,6
      ISAV(I) = 0
   20 CONTINUE
C     Five files: 201 at FIAT entry 9, 202 at 17, 150 at 25, 101 at 33,
C     301 at 41.
      FIST(2) = 5
      FIST(3) = 201
      FIST(4) = 8
      FIST(5) = 202
      FIST(6) = 16
      FIST(7) = 150
      FIST(8) = 24
      FIST(9) = 101
      FIST(10) = 32
      FIST(11) = 301
      FIST(12) = 40
      FIAT(3) = 5
      FIAT(10) = 4HGRID
      FIAT(11) = 4HSET1
      FIAT(18) = 4HLOAD
      FIAT(19) = 4HSET2
      FIAT(26) = 4HSPCF
      FIAT(27) = 4HSET3
      FIAT(34) = 4HMPC
      FIAT(35) = 4HSET4
      FIAT(42) = 4HSCR1
      FIAT(43) = 4HSET5
      RETURN
      END
C
      SUBROUTINE SHOW(K, FILBLK, FIAT, ISAV)
      INTEGER K, FILBLK(7), FIAT(200), ISAV(6), I
      WRITE (6,900) K
  900 FORMAT ('CASE',I3)
      WRITE (6,901) (FILBLK(I),I=1,7)
  901 FORMAT (' TRL',7I12)
      WRITE (6,902) (FIAT(I),I=1,30)
  902 FORMAT (' FIA',30I12)
      WRITE (6,903) (ISAV(I),I=1,6)
  903 FORMAT (' SAV',6I12)
      RETURN
      END
C
      SUBROUTINE MESAGE (NO, PARM, NAME)
      INTEGER NO, PARM, NAME(2)
      WRITE (6,900) NO, PARM, NAME(1), NAME(2)
  900 FORMAT ('MESAGE',2I8,2I12)
      IF (NO .EQ. -11) STOP
      RETURN
      END
C
      SUBROUTINE SSWTCH (NBIT, N)
      INTEGER NBIT, N
      N = 0
      RETURN
      END
C
      INTEGER FUNCTION LSHIFT (I, N)
      INTEGER I, N
      LSHIFT = ISHFT(I, N)
      RETURN
      END
C
      INTEGER FUNCTION RSHIFT (I, N)
      INTEGER I, N
      RSHIFT = ISHFT(I, -N)
      RETURN
      END
C
      INTEGER FUNCTION ANDF (I, J)
      INTEGER I, J
      ANDF = IAND(I, J)
      RETURN
      END
C
      INTEGER FUNCTION ORF (I, J)
      INTEGER I, J
      ORF = IOR(I, J)
      RETURN
      END
