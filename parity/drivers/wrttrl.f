      PROGRAM WRTTRLDR
C     Fixed-input driver for WRTTRL / RDTRL.  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     WRTTRL ( mis/wrttrl.f ) has one dummy argument:
C
C       FILBLK (in/out)  7-word trailer
C
C     and the ENTRY RDTRL (FILBK) unpacks the same trailer back out of
C     the FIAT.  Both read COMMON /XFIST/ FIST(2), /XFIAT/ FIAT(3),
C     /XSORTX/ ISAV(6), /L15 L8/ L15,L8, /SYSTEM/ SYSTEM(175) and
C     /LOGOUT/ LOUT.  MESAGE and SSWTCH are stubbed here; FNAME is the
C     real module, linked alongside.
C
C     FIAT layout (from mis/gnfist.f): FIAT(3) is the entry count and
C     entry j starts at FIAT(4+(j-1)*ICFIAT).  FIST stores the FIAT name
C     position minus two, i.e. 3+(j-1)*ICFIAT.
C
C     The driver runs two passes, one with ICFIAT=8 (packed 16-bit
C     trailer) and one with ICFIAT=11 (trailer stored directly), and
C     exercises: a plain trailer, a matrix trailer that is converted to
C     a density percentage, the 199 -> 101 rewrite, the 100-series
C     MESAGE(-40) warning, the MESAGE(-11) missing-file path, the
C     DIAG-8 trailer echo, the mis-labelled square/symm warning, the
C     equivalenced-file copy loop and the file-301 ISAV save.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -o /tmp/wrttrl_drv parity/drivers/wrttrl.f \
C         vendor/nastran95/mis/wrttrl.f vendor/nastran95/mis/fname.f \
C         vendor/nastran95/mds/mapfns.f
      INTEGER FIST(200), FIAT(200), FILBLK(7), FILBK(7), ISAV(6)
      INTEGER SYSTEM(175), L15, L8, LOUT, MACH
      COMMON / XFIST / FIST
      COMMON / XFIAT / FIAT
      COMMON / XSORTX / ISAV
      COMMON / L15 L8 / L15, L8
      COMMON / SYSTEM / SYSTEM
      COMMON / LOGOUT / LOUT
      COMMON / MACHIN / MACH
      CHARACTER UFM*23, UWM*25, UIM*29, SFM*25, SWM*27
      COMMON / XMSSG / UFM, UWM, UIM, SFM, SWM
      INTEGER ICF, K, J
      EXTERNAL WRTTRL, RDTRL
C
      UFM = ' '
      UWM = ' '
      UIM = ' '
      SFM = ' '
      SWM = 'MIS-LABELLED MATRIX WARNING'
      MACH = 1
      LOUT = 6
      SYSTEM( 2) = 6
      SYSTEM(40) = 32
C
C     ---- pass 1: ICFIAT = 8, DIAG 8 and 15 off ------------------------
      ICF = 8
      CALL SETUP ( ICF )
      L8  = 0
      L15 = 0
      CALL CASE ( 1, 101, 10, 20, 1, 5, 0, 0, ICF )
      CALL CASE ( 2, 301, 10, 20, 1, 5, 0, 1073742824, ICF )
      CALL CASE ( 3, 199,  3,  4, 2, 1, 0, 0, ICF )
      CALL CASE ( 4, 150,  1,  2, 3, 4, 5, 6, ICF )
      CALL CASE ( 5, 999,  1,  2, 3, 4, 5, 6, ICF )
C
C     ---- pass 2: ICFIAT = 11, DIAG 8 and 15 on ------------------------
      ICF = 11
      CALL SETUP ( ICF )
      L8  = 1
      L15 = 1
      CALL CASE ( 6, 101, 10, 20, 1, 5, 0, 0, ICF )
      CALL CASE ( 7, 101, 10, 20, 1, 1, 0, 1073742824, ICF )
      CALL CASE ( 8, 301,  7,  8, 6, 9, 0, 0, ICF )
C     type 5 is outside 1..4, so the density conversion is skipped
      CALL CASE ( 9, 150,  1,  2, 3, 5, 0, 1073742824, ICF )
C
C     ---- RDTRL round trip ---------------------------------------------
      L8  = 0
      L15 = 0
      DO 20 K = 1, 4
         FILBK( 1 ) = 0
         IF (K .EQ. 1) FILBK(1) = 101
         IF (K .EQ. 2) FILBK(1) = 301
         IF (K .EQ. 3) FILBK(1) = 150
         IF (K .EQ. 4) FILBK(1) = 999
         DO 10 J = 2, 7
            FILBK( J ) = -777
   10    CONTINUE
         CALL RDTRL ( FILBK )
         WRITE ( 6, 900 ) K, FILBK(1), (FILBK(J),J=2,7)
   20 CONTINUE
C
C     ---- ISAV after the file-301 save ---------------------------------
      WRITE ( 6, 910 ) (ISAV(J),J=1,6)
      STOP
  900 FORMAT ( 'RDTRL ', I1, ' FILE=', I5, ' TRL=', 6I12 )
  910 FORMAT ( 'ISAV=', 6I8 )
      END
C
      SUBROUTINE SETUP ( ICF )
C     Seed FIST/FIAT for the given ICFIAT.  Three entries:
C       file 101 -> entry 1, UCB -5   (equivalenced with file 150)
C       file 301 -> entry 2, UCB  7
C       file 150 -> entry 3, UCB -5
      INTEGER FIST(200), FIAT(200), SYSTEM, ICF, K, B
      COMMON / XFIST / FIST
      COMMON / XFIAT / FIAT
      COMMON / SYSTEM / SYSTEM(175)
      SYSTEM(24) = ICF
      DO 5 K = 1, 200
         FIST( K ) = 0
         FIAT( K ) = 0
    5 CONTINUE
      FIST( 2 ) = 3
      FIST( 3 ) = 101
      FIST( 4 ) = 3
      FIST( 5 ) = 301
      FIST( 6 ) = 3 + ICF
      FIST( 7 ) = 150
      FIST( 8 ) = 3 + 2*ICF
      FIAT( 3 ) = 3
C     entry 1: UCB, name, trailer
      B = 4
      FIAT( B     ) = -5
      FIAT( B + 1 ) = Z'43415345'
      FIAT( B + 2 ) = Z'20202020'
C     entry 2
      B = 4 + ICF
      FIAT( B     ) = 7
      FIAT( B + 1 ) = Z'31524353'
      FIAT( B + 2 ) = Z'20202020'
C     entry 3
      B = 4 + 2*ICF
      FIAT( B     ) = -5
      FIAT( B + 1 ) = Z'314D4154'
      FIAT( B + 2 ) = Z'20202020'
      RETURN
      END
C
      SUBROUTINE CASE ( N, IFIL, A2, A3, A4, A5, A6, A7, ICF )
      INTEGER N, IFIL, A2, A3, A4, A5, A6, A7, ICF, K, B, J
      INTEGER FILBLK(7), FIAT(200)
      COMMON / XFIAT / FIAT
      EXTERNAL WRTTRL
      FILBLK( 1 ) = IFIL
      FILBLK( 2 ) = A2
      FILBLK( 3 ) = A3
      FILBLK( 4 ) = A4
      FILBLK( 5 ) = A5
      FILBLK( 6 ) = A6
      FILBLK( 7 ) = A7
      CALL WRTTRL ( FILBLK )
      WRITE ( 6, 900 ) N, IFIL, (FILBLK(K),K=1,7)
      IF (IFIL .EQ. 999) RETURN
      J = 1
      IF (IFIL .EQ. 301) J = 2
      IF (IFIL .EQ. 150) J = 3
      B = 4 + (J-1)*ICF
      WRITE ( 6, 910 ) (FIAT(K),K=B,B+ICF-1)
      RETURN
  900 FORMAT ( 'CASE ', I1, ' IN=', I5, ' OUT=', 7I11 )
  910 FORMAT ( '  FIAT=', 11I11 )
      END
C
      SUBROUTINE MESAGE ( NO, PARM, NAME )
      INTEGER NO, PARM, NAME(2)
      WRITE ( 6, 900 ) NO, PARM, NAME(1), NAME(2)
  900 FORMAT ( '  MESAGE NO=', I5, ' PARM=', I6, ' NAME=', Z8.8, 1X, Z8.8 )
      RETURN
      END
C
      SUBROUTINE SSWTCH ( NBIT, L )
      INTEGER NBIT, L
      L = 0
      RETURN
      END
