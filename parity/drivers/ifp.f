      PROGRAM IFPDRV
C     Fixed-input driver for IFP ( mis/ifp.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     IFP is the bulk-data executive: it opens NPTP, locates the BULKDATA
C     record, decodes every card, routes it to the right GINO file and
C     finally writes the trailers.  Every callee is a separate module, so
C     the driver supplies deterministic stand-ins for all of them and
C     drives IFP through the control paths that do not need the 370-entry
C     card table that IFPMDC builds:
C
C       CASE 1  NOPEN < 0            -> label 40  (no open core)
C       CASE 2  OPEN(NPTP) fails     -> 130 -> 150 -> 1850
C       CASE 3  READ hits EOF        -> 1390 -> 1850
C       CASE 4  five non-BULKDATA    -> 120 -> 150 -> 1850
C       CASE 5  IAX, AXICCC=1        -> 1900 -> 1920 -> 1980
C       CASE 6  IAX, AXICCC=0        -> 1920 -> 1930 (msg 338)
C       CASE 7  AXIFCC=1             -> 1950 -> 1980
C       CASE 8  IAX and AXIFCC=1     -> 1900 (msg 337)
C       CASE 9  IAPP<0, restart flag -> 1980 sets IB(1) bit 19
C       CASE 10 IAPP<0, no flag      -> 1980 -> 1990
C       CASE 11 SSWTCH(27)=1         -> DIAG 27 table dump (2000/2010)
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/ifp_drv parity/drivers/ifp.f \
C         vendor/nastran95/mis/ifp.f
C
      IMPLICIT INTEGER (A-Z)
      LOGICAL         BADFOR,BADDAT,ABORT,EOFFLG,CF,CL,IAX,LHARM
      INTEGER         II(16),STATUS(16),JR(20),ITRL(7),NM(2),KAP(4)
      CHARACTER       UFM*23,UWM*25,UIM*29,SFM*25
      COMMON /XMSSG / UFM,UWM,UIM,SFM
      COMMON /BLANK / ENDARA(40)
      COMMON /SYSTEM/ N1,NOUT,ABORT,N2(17),IAPP,N3(5),AXICCC,JUNK(10),
     1                AXIFCC,DUM(30),ISUBS
      COMMON /TWO   / TWO(32)
      COMMON /IFPDTA/ ID,N,K,KX,KY,I(100),M(100),MF(100),M1(100),
     1                M1F(100),KN,BADDAT,BADFOR,NOPEN,NPARAM,IAX,NAX,
     2                IAXF,NAXF,LHARM,KNT,KSLOT1,KSLOT2,KSLOT3,KSLOT4,
     3                KSLOT5,GC(7),LL(6)
      COMMON /ZZZZZZ/ IBUFF(2000)
      COMMON /IFPX0 / LBD,LCC,IB(18)
      COMMON /IFPX1 / NCDS,T1(2,370)
      COMMON /IFPX2 / T3(2,370)
      COMMON /IFPX3 / T4(2,370)
      COMMON /IFPX4 / T5(2,370)
      COMMON /IFPX5 / T6(2,370)
      COMMON /IFPX6 / T7(2,370)
      COMMON /IFPX7 / F(1469)
      COMMON /DRVCTL/ KORSZV,OPENF,READM,SS34,SS27,SS42,EJECTV,NREAD
      EXTERNAL IFP
      INTEGER J,L,IS(31)
C
      DO 900 J = 1, 11
        CALL RESET
        IF (J .EQ. 1)  KORSZV = 10
        IF (J .EQ. 2)  OPENF  = 1
        IF (J .EQ. 3)  READM  = 0
        IF (J .EQ. 4)  READM  = 2
        IF (J .EQ. 5)  IAX    = .TRUE.
        IF (J .EQ. 5)  AXICCC = 1
        IF (J .EQ. 6)  IAX    = .TRUE.
        IF (J .EQ. 7)  AXIFCC = 1
        IF (J .EQ. 8)  IAX    = .TRUE.
        IF (J .EQ. 8)  AXIFCC = 1
        IF (J .EQ. 9)  IAPP   = -1
        IF (J .EQ. 9)  T4(2,91) = 1
        IF (J .EQ. 9)  IB(1)  = TWO(28)
        IF (J .EQ. 10) IAPP   = -1
        IF (J .EQ. 10) T4(2,91) = 1
        IF (J .EQ. 11) SS27   = 1
        IF (J .EQ. 11) CALL FILLTB
        WRITE (6,910) J
        CALL IFP
        IS( 1) = 0
        IF (ABORT)  IS( 1) = 1
        IS( 2) = 0
        IF (IAX)    IS( 2) = 1
        IS( 3) = NAX
        IS( 4) = IAXF
        IS( 5) = NAXF
        IS( 6) = 0
        IF (LHARM)  IS( 6) = 1
        IS( 7) = KN
        IS( 8) = NPARAM
        IS( 9) = NOPEN
        IS(10) = KNT
        IS(11) = 0
        IF (BADDAT) IS(11) = 1
        IS(12) = 0
        IF (BADFOR) IS(12) = 1
        IS(13) = KSLOT1
        IS(14) = KSLOT2
        IS(15) = KSLOT3
        IS(16) = KSLOT4
        IS(17) = KSLOT5
        IS(18) = IB(1)
        IS(19) = IB(2)
        IS(20) = IB(3)
        IS(21) = IB(4)
        IS(22) = IB(5)
        IS(23) = ID
        IS(24) = N
        IS(25) = K
        IS(26) = KX
        IS(27) = KY
        IS(28) = M(1)
        IS(29) = M(2)
        IS(30) = M(3)
        IS(31) = NREAD
        WRITE (6,920) (IS(L),L=1,31)
  900 CONTINUE
  910 FORMAT ('CASE ',I2)
  920 FORMAT ('STATE ',31I12)
      STOP
      END
C
C     Put every COMMON word IFP reads back to a fixed base state.
C
      SUBROUTINE RESET
      IMPLICIT INTEGER (A-Z)
      LOGICAL         BADFOR,BADDAT,ABORT,EOFFLG,CF,CL,IAX,LHARM
      CHARACTER       UFM*23,UWM*25,UIM*29,SFM*25
      COMMON /XMSSG / UFM,UWM,UIM,SFM
      COMMON /BLANK / ENDARA(40)
      COMMON /SYSTEM/ N1,NOUT,ABORT,N2(17),IAPP,N3(5),AXICCC,JUNK(10),
     1                AXIFCC,DUM(30),ISUBS
      COMMON /TWO   / TWO(32)
      COMMON /IFPDTA/ ID,N,K,KX,KY,I(100),M(100),MF(100),M1(100),
     1                M1F(100),KN,BADDAT,BADFOR,NOPEN,NPARAM,IAX,NAX,
     2                IAXF,NAXF,LHARM,KNT,KSLOT1,KSLOT2,KSLOT3,KSLOT4,
     3                KSLOT5,GC(7),LL(6)
      COMMON /ZZZZZZ/ IBUFF(2000)
      COMMON /IFPX0 / LBD,LCC,IB(18)
      COMMON /IFPX1 / NCDS,T1(2,370)
      COMMON /IFPX2 / T3(2,370)
      COMMON /IFPX3 / T4(2,370)
      COMMON /IFPX4 / T5(2,370)
      COMMON /IFPX5 / T6(2,370)
      COMMON /IFPX6 / T7(2,370)
      COMMON /IFPX7 / F(1469)
      COMMON /DRVCTL/ KORSZV,OPENF,READM,SS34,SS27,SS42,EJECTV,NREAD
      INTEGER J
C
      UFM = 'USER FATAL MESSAGE  '
      UWM = 'USER WARNING MESSAGE    '
      UIM = 'USER INFORMATION MESSAGE  '
      SFM = 'SYSTEM FATAL MESSAGE     '
      N1     = 10
      NOUT   = 6
      ABORT  = .FALSE.
      DO 10 J = 1, 17
        N2(J) = 0
   10 CONTINUE
      IAPP   = 0
      DO 20 J = 1, 5
        N3(J) = 0
   20 CONTINUE
      AXICCC = 0
      DO 30 J = 1, 10
        JUNK(J) = 0
   30 CONTINUE
      AXIFCC = 0
      DO 40 J = 1, 30
        DUM(J) = 0
   40 CONTINUE
      ISUBS  = 0
      DO 50 J = 1, 40
        ENDARA(J) = 0
   50 CONTINUE
      TWO(1) = 1
      DO 60 J = 2, 32
        TWO(J) = 2*TWO(J-1)
   60 CONTINUE
      ID = 0
      N  = 0
      K  = 0
      KX = 0
      KY = 0
      DO 70 J = 1, 100
        I(J)   = 0
        M(J)   = 0
        MF(J)  = 0
        M1(J)  = 0
        M1F(J) = 0
   70 CONTINUE
      KN     = 0
      BADDAT = .FALSE.
      BADFOR = .FALSE.
      NOPEN  = 0
      NPARAM = 0
      IAX    = .FALSE.
      NAX    = 0
      IAXF   = 0
      NAXF   = 0
      LHARM  = .FALSE.
      KNT    = 0
      KSLOT1 = 0
      KSLOT2 = 0
      KSLOT3 = 0
      KSLOT4 = 0
      KSLOT5 = 0
      DO 80 J = 1, 7
        GC(J) = 0
   80 CONTINUE
      DO 90 J = 1, 6
        LL(J) = 0
   90 CONTINUE
      DO 100 J = 1, 2000
        IBUFF(J) = 0
  100 CONTINUE
      LBD = 0
      LCC = 0
      DO 110 J = 1, 18
        IB(J) = 0
  110 CONTINUE
      NCDS = 0
      DO 120 J = 1, 370
        T1(1,J) = 0
        T1(2,J) = 0
        T3(1,J) = 0
        T3(2,J) = 0
        T4(1,J) = 0
        T4(2,J) = 0
        T5(1,J) = 0
        T5(2,J) = 0
        T6(1,J) = 0
        T6(2,J) = 0
        T7(1,J) = 0
        T7(2,J) = 0
  120 CONTINUE
      DO 130 J = 1, 1469
        F(J) = 0
  130 CONTINUE
      KORSZV = 2000
      OPENF  = 0
      READM  = 1
      SS34   = 1
      SS27   = 0
      SS42   = 0
      EJECTV = 0
      NREAD  = 0
      RETURN
      END
C
C     A small, fixed slice of the card table IFPMDC would build, so the
C     DIAG 27 dump exercises both the blank and the named branches.
C
      SUBROUTINE FILLTB
      IMPLICIT INTEGER (A-Z)
      COMMON /IFPX1 / NCDS,T1(2,370)
      COMMON /IFPX2 / T3(2,370)
      COMMON /IFPX3 / T4(2,370)
      COMMON /IFPX4 / T5(2,370)
      COMMON /IFPX5 / T6(2,370)
      COMMON /IFPX6 / T7(2,370)
      INTEGER J
C
      DO 5 J = 1, 370
        T1(1,J) = 4H    
        T1(2,J) = 4H    
    5 CONTINUE
      NCDS = 3
      T1(1,1) = 4HGRID
      T1(2,1) = 4H    
      T3(1,1) = 1
      T3(2,1) = 1
      T4(1,1) = 0
      T4(2,1) = 0
      T5(1,1) = 3
      T5(2,1) = 9
      T6(1,1) = 1
      T6(2,1) = 1
      T7(1,1) = 1
      T7(2,1) = 1
      T1(1,2) = 4HCONM
      T1(2,2) = 4H2   
      T3(1,2) = 2
      T3(2,2) = 0
      T4(1,2) = 1
      T4(2,2) = 0
      T5(1,2) = 2
      T5(2,2) = 4
      T6(1,2) = 2
      T6(2,2) = 0
      T7(1,2) = 2
      T7(2,2) = 2
      T1(1,3) = 4HMAT1
      T1(2,3) = 4H    
      T3(1,3) = 3
      T3(2,3) = 1
      T4(1,3) = 0
      T4(2,3) = 1
      T5(1,3) = 1
      T5(2,3) = 8
      T6(1,3) = 3
      T6(2,3) = 1
      T7(1,3) = 3
      T7(2,3) = 3
      RETURN
      END
C
C     ==================== deterministic stand-ins ====================
C
      SUBROUTINE CIFSDD
      WRITE (6,900)
  900 FORMAT ('CIFSDD')
      RETURN
      END
C
      SUBROUTINE CONMSG (MESAGE,NWORDS,IDUMMY)
      IMPLICIT INTEGER (A-Z)
      INTEGER MESAGE(16)
      WRITE (6,900) MESAGE(1),MESAGE(2),NWORDS,IDUMMY
  900 FORMAT ('CONMSG ',2A4,1X,I2,1X,I2)
      RETURN
      END
C
      SUBROUTINE PAGE1
      WRITE (6,900)
  900 FORMAT ('PAGE1')
      RETURN
      END
C
      SUBROUTINE PAGE2 (LINES)
      IMPLICIT INTEGER (A-Z)
      WRITE (6,900) LINES
  900 FORMAT ('PAGE2 ',I2)
      RETURN
      END
C
      SUBROUTINE SSWTCH (NBIT,L)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVCTL/ KORSZV,OPENF,READM,SS34,SS27,SS42,EJECTV,NREAD
      IF (NBIT .EQ. 42) L = SS42
      IF (NBIT .EQ. 34) L = SS34
      IF (NBIT .EQ. 27) L = SS27
      IF (NBIT .NE. 42 .AND. NBIT .NE. 34 .AND. NBIT .NE. 27) L = 0
      WRITE (6,900) NBIT,L
  900 FORMAT ('SSWTCH ',I2,1X,I2)
      RETURN
      END
C
      INTEGER FUNCTION EJECT (LINES)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVCTL/ KORSZV,OPENF,READM,SS34,SS27,SS42,EJECTV,NREAD
      EJECT = EJECTV
      RETURN
      END
C
      FUNCTION KORSZ (I)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVCTL/ KORSZV,OPENF,READM,SS34,SS27,SS42,EJECTV,NREAD
      KORSZ = KORSZV
      RETURN
      END
C
      INTEGER FUNCTION ORF (I,J)
      IMPLICIT INTEGER (A-Z)
      ORF = IOR(I,J)
      RETURN
      END
C
      INTEGER FUNCTION ANDF (I,J)
      IMPLICIT INTEGER (A-Z)
      ANDF = IAND(I,J)
      RETURN
      END
C
      SUBROUTINE READ (*,*,FILE,BUF,N,FLAG,KDUM)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVCTL/ KORSZV,OPENF,READM,SS34,SS27,SS42,EJECTV,NREAD
      INTEGER BUF(2)
      NREAD = NREAD + 1
      WRITE (6,900) FILE,N,FLAG,NREAD
  900 FORMAT ('READ ',I12,1X,I3,1X,I2,1X,I3)
      IF (READM .EQ. 0) RETURN 1
      IF (READM .EQ. 2) THEN
        BUF(1) = 4HJUNK
        BUF(2) = 4HJUNK
        RETURN
      END IF
      IF (NREAD .GT. 1) RETURN 1
      BUF(1) = 4HBULK
      BUF(2) = 4HDATA
      RETURN
      END
C
      SUBROUTINE OPEN (*,FILE,BUF,STATUS)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVCTL/ KORSZV,OPENF,READM,SS34,SS27,SS42,EJECTV,NREAD
      INTEGER BUF(1)
      WRITE (6,900) FILE,STATUS
  900 FORMAT ('OPEN ',I12,1X,I3)
      IF (OPENF .EQ. 1) RETURN 1
      RETURN
      END
C
      SUBROUTINE CLOSE (FILE,MODE)
      IMPLICIT INTEGER (A-Z)
      WRITE (6,900) FILE,MODE
  900 FORMAT ('CLOSE ',I12,1X,I2)
      RETURN
      END
C
      SUBROUTINE WRITE (FILE,BUF,N,FLAG)
      IMPLICIT INTEGER (A-Z)
      INTEGER BUF(1)
      WRITE (6,900) FILE,N,FLAG
  900 FORMAT ('WRITE ',I12,1X,I3,1X,I2)
      RETURN
      END
C
      SUBROUTINE SKPFIL (FILE,N)
      IMPLICIT INTEGER (A-Z)
      WRITE (6,900) FILE,N
  900 FORMAT ('SKPFIL ',I12,1X,I2)
      RETURN
      END
C
      SUBROUTINE MESAGE (NO,PARM,NAME)
      IMPLICIT INTEGER (A-Z)
      INTEGER NAME(2)
      WRITE (6,900) NO,PARM,NAME(1),NAME(2)
  900 FORMAT ('MESAGE ',I4,1X,I12,1X,2A4)
      RETURN
      END
C
      SUBROUTINE EOF (FILE)
      IMPLICIT INTEGER (A-Z)
      WRITE (6,900) FILE
  900 FORMAT ('EOF ',I12)
      RETURN
      END
C
      SUBROUTINE GOPEN (FILE,BUFFER,OPTION)
      IMPLICIT INTEGER (A-Z)
      INTEGER BUFFER(1)
      WRITE (6,900) FILE,OPTION
  900 FORMAT ('GOPEN ',I12,1X,I2)
      RETURN
      END
C
      SUBROUTINE SORT (IDUM,JDUM,NR,KEYWD,Z,NWDS)
      IMPLICIT INTEGER (A-Z)
      INTEGER Z(1)
      WRITE (6,900) NR,KEYWD,NWDS
  900 FORMAT ('SORT ',I4,1X,I2,1X,I4)
      RETURN
      END
C
      SUBROUTINE RCARD (OUT,FMT,NFLAG,IN)
      IMPLICIT INTEGER (A-Z)
      INTEGER OUT(100),FMT(100),IN(20)
      CALL DECODE (OUT,FMT,NFLAG,IN)
      RETURN
      END
C
      SUBROUTINE RCARD2 (OUT,FMT,NFLAG,IN)
      IMPLICIT INTEGER (A-Z)
      INTEGER OUT(100),FMT(100),IN(20)
      CALL DECODE (OUT,FMT,NFLAG,IN)
      RETURN
      END
C
      SUBROUTINE DECODE (OUT,FMT,NFLAG,IN)
      IMPLICIT INTEGER (A-Z)
      INTEGER OUT(100),FMT(100),IN(20)
      INTEGER J
      DO 10 J = 1, 100
        OUT(J) = 0
        FMT(J) = 0
   10 CONTINUE
      OUT(1) = IN(1)
      OUT(2) = IN(2)
      OUT(3) = IN(3)
      NFLAG  = 3
      WRITE (6,900) OUT(1),OUT(2),OUT(3),NFLAG
  900 FORMAT ('RCARD ',3A4,1X,I3)
      RETURN
      END
C
      SUBROUTINE BCKREC (FILE)
      IMPLICIT INTEGER (A-Z)
      WRITE (6,900) FILE
  900 FORMAT ('BCKREC ',I12)
      RETURN
      END
C
      SUBROUTINE IFPMDC
      WRITE (6,900)
  900 FORMAT ('IFPMDC')
      RETURN
      END
C
      SUBROUTINE IFPPAR
      WRITE (6,900)
  900 FORMAT ('IFPPAR')
      RETURN
      END
C
      SUBROUTINE IFS1P (*,*,*)
      WRITE (6,900)
  900 FORMAT ('IFS1P')
      RETURN
      END
C
      SUBROUTINE IFS2P (*,*,*)
      WRITE (6,900)
  900 FORMAT ('IFS2P')
      RETURN
      END
C
      SUBROUTINE IFS3P (*,*,*)
      WRITE (6,900)
  900 FORMAT ('IFS3P')
      RETURN
      END
C
      SUBROUTINE IFS4P (*,*,*)
      WRITE (6,900)
  900 FORMAT ('IFS4P')
      RETURN
      END
C
      SUBROUTINE IFS5P (*,*,*)
      WRITE (6,900)
  900 FORMAT ('IFS5P')
      RETURN
      END
C
      SUBROUTINE WRTTRL (FILBLK)
      IMPLICIT INTEGER (A-Z)
      INTEGER FILBLK(7)
      WRITE (6,900) FILBLK(1),FILBLK(2),FILBLK(3),FILBLK(4),FILBLK(5),
     1              FILBLK(6),FILBLK(7)
  900 FORMAT ('WRTTRL ',7I6)
      RETURN
      END
C
      SUBROUTINE RDTRL (FILBLK)
      IMPLICIT INTEGER (A-Z)
      INTEGER FILBLK(7)
      DO 10 J = 1, 7
        FILBLK(J) = 0
   10 CONTINUE
      WRITE (6,900)
  900 FORMAT ('RDTRL')
      RETURN
      END
C
      SUBROUTINE PIDCK (PFILE,GEOM2,NOPID,Z)
      IMPLICIT INTEGER (A-Z)
      INTEGER Z(1)
      WRITE (6,900) PFILE,GEOM2,NOPID
  900 FORMAT ('PIDCK ',I12,1X,I12,1X,I12)
      RETURN
      END
C
      SUBROUTINE MATCK (MFILE,PFILE,A,Z)
      IMPLICIT INTEGER (A-Z)
      INTEGER Z(1)
      WRITE (6,900) MFILE,PFILE,A
  900 FORMAT ('MATCK ',I12,1X,I12,1X,I12)
      RETURN
      END
C
      SUBROUTINE CIDCK (Z,BUF,NOPEN)
      IMPLICIT INTEGER (A-Z)
      INTEGER Z(1),BUF(1)
      WRITE (6,900) NOPEN
  900 FORMAT ('CIDCK ',I12)
      RETURN
      END
C
      SUBROUTINE IFPPVC (*,IPVS,JR)
      IMPLICIT INTEGER (A-Z)
      INTEGER JR(20)
      WRITE (6,900) IPVS
  900 FORMAT ('IFPPVC ',I12)
      RETURN
      END
C
      SUBROUTINE CPYFIL (INFILE,OUFILE,AREA,N,COUNT)
      IMPLICIT INTEGER (A-Z)
      INTEGER AREA(1)
      WRITE (6,900) INFILE,OUFILE,N,COUNT
  900 FORMAT ('CPYFIL ',4I12)
      RETURN
      END
