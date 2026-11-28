      PROGRAM DBMRELDR
C     Fixed-input driver for DBMREL.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DBMREL ( mds/dbmrel.f ) has no dummy arguments.  It reads
C     COMMON /DBM/ (IDBFRE, IFILEX), /FCB/, /ZZZZZZ/ MEM and /SYSTEM/,
C     and it calls DBMDMP and MESAGE on the error path.  Both are
C     stubbed below so the golden records that they were reached.
C
C     Five cases cover every branch:
C       1  FCB(9)=0            -> error path 701
C       2  FCB(10)=0           -> error path 701
C       3  IDBFRE=0            -> the freed chain becomes the free chain
C       4  IDBFRE<>0, 9<>10    -> splice in front of the existing chain
C       5  IDBFRE<>0, 9=10     -> single-block file
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dbmrel_drv parity/drivers/dbmrel.f \
C         vendor/nastran95/mds/dbmrel.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'ZZZZZZ.COM'
      COMMON / SYSTEM / ISYSBF, IWR
      INTEGER K, J
      INTEGER F9(5), F10(5), FRE(5)
      DATA F9  / 0, 5, 5, 5, 5 /
      DATA F10 / 7, 0, 7, 7, 5 /
      DATA FRE / 0, 0, 0, 3, 3 /
      EXTERNAL DBMREL
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      ISYSBF = 0
      IFILEX = 1
C
C     ---- calls under test ----------------------------------------------
      DO 20 K = 1, 5
         DO 5 J = 1, 10
            MEM( J ) = 0
    5    CONTINUE
C        Sentinels so a wrong offset shows up in the golden.
         MEM( 1 ) = 101
         MEM( 2 ) = 102
         MEM( 3 ) = 103
         MEM( 4 ) = 104
         MEM( 5 ) = 105
         MEM( 6 ) = 106
         MEM( 7 ) = 107
         MEM( 8 ) = 108
         MEM( 9 ) = 109
         MEM( 10 ) = 110
         DO 6 J = 1, 17
            FCB( J, 1 ) = 0
    6    CONTINUE
         FCB( 9, 1 )  = F9( K )
         FCB( 10, 1 ) = F10( K )
         FCB( 11, 1 ) = 999
         IDBFRE = FRE( K )
         WRITE(6,900) K, F9( K ), F10( K ), FRE( K )
         CALL DBMREL
         WRITE(6,901) IDBFRE, FCB( 9,1 ), FCB( 10,1 ), FCB( 11,1 )
         WRITE(6,902) ( MEM( J ), J = 1, 10 )
   20 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' IN  F9=',I3,' F10=',I3,' IDBFRE=',I3)
  901 FORMAT('  OUT IDBFRE=',I3,' F9=',I3,' F10=',I3,' F11=',I3)
  902 FORMAT('  MEM=',10(1X,I4))
      END
C
C     ---- stub for DBMDMP -----------------------------------------------
      SUBROUTINE DBMDMP
      WRITE(6,900)
  900 FORMAT('  DBMDMP CALLED')
      RETURN
      END
C
C     ---- stub for MESAGE -----------------------------------------------
      SUBROUTINE MESAGE ( NO, PARM, NAME )
      INTEGER NO, PARM, NAME
      WRITE(6,900) NO, PARM, NAME
  900 FORMAT('  MESAGE NO=',I5,' PARM=',I3,' NAME=',I3)
      RETURN
      END
