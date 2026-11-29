      PROGRAM XCSADR
C     Fixed-input driver for XCSA ( mis/xcsa.f ).
C
C     XCSA reads and processes the NASTRAN executive control deck.  The
C     driver feeds a fixed seven-card deck through the real XRCARD parser
C     and the real XCSA, and records every control-file record XCSA writes
C     to the problem tape (unit 1) plus every echo line it writes to the
C     output tape (unit 6).  The output is deterministic: no dates, timing,
C     memory addresses or uninitialized values are printed.
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/xcsa_drv parity/drivers/xcsa.f \
C         vendor/nastran95/mis/xcsa.f build/nastran95/libnastran.a
      IMPLICIT INTEGER (A-Z)
      EXTERNAL XCSA
      COMMON /SYSTEM/ IBUFSZ,OUTTAP,XNOGO,INTAPE,SY5,SY6,LOGFL,SY8,
     1                NLPP,SY10,SY11,NLINES,SY13,SY14,IDATE(3),SY18,
     2                IECHO,SY20,APPRCH,SY22,SY23,ICFIAT,RFFLAG,
     3                SY26(11),LU,SY38,NBPC,NBPW,NCPW,SY42(13),PREC,
     4                SY56(13),ISUBS,SY70(9),SWITCH(3),ICPFLG,SY83(2),
     5                SY85,INTRA,SY87(5),LDICT
      COMMON /MACHIN/ MACH,IJHALF(3),MCHNAM
      COMMON /XMSSG / UFM,UWM,UIM,SFM
      COMMON /XECHOX/ DUM9(9),NOECHO
      COMMON /XRGDXX/ IRESTR,NSUBST
      COMMON /ALTRXX/ ALTFIL,NEWALT,ALNOGO
      COMMON /RESDIC/ IRDICT,IROPEN
      COMMON /XOLDPT/ ITOP,IBOT,LDIC,NRLFL,ISEQNO
      COMMON /BLANK / ZCOM,CARD(20)
      COMMON /STAPID/ TAPID(6),OTAPID(6)
      COMMON /STIME / TIME
      COMMON /L15 L8/ L15,L8,L13
      COMMON /XLINK / LXLINK,MAXLNK
      COMMON /OUTPUT/ PGHDG1(32),PGHDG2(32),PGHDG3(32),
     1                PGHDG4(32),PGHDG5(32),PGHDG6(32)
      COMMON /ZZZZZZ/ GBUFF(20000)
      COMMON /SEM   / MSKDUM(3),LINKS(15)
      COMMON /DRVREC/ NREC,NW(100),REC(20,100),RUN(100)
      COMMON /DRVECH/ NECH,ECH(80,100)
      COMMON /DRVMSG/ NMSG,MSGCOD(100),MSGVAL(100)
      COMMON /DRVDCK/ NDECK
C
C     --- system common ------------------------------------------------
      IBUFSZ  = 0
      OUTTAP  = 6
      XNOGO   = 0
      INTAPE  = 0
      LOGFL   = 0
      NLPP    = 60
      NLINES  = 0
      IDATE(1) = 1
      IDATE(2) = 1
      IDATE(3) = 80
      IECHO   = 0
      APPRCH  = 0
      RFFLAG  = 0
      LU      = 0
      NBPC    = 8
      NBPW    = 32
      NCPW    = 4
      PREC    = 0
      ISUBS   = 0
      SWITCH(1) = 0
      SWITCH(2) = 0
      SWITCH(3) = 0
      ICPFLG  = 0
      INTRA   = 0
      LDICT   = 0
C
      MACH    = 1
      MCHNAM  = 0
      UFM     = 0
      UWM     = 0
      UIM     = 0
      SFM     = 0
      NOECHO  = 1
      IRESTR  = 0
      NSUBST  = 0
      ALTFIL  = 301
      NEWALT  = 0
      ALNOGO  = 0
      IRDICT  = 0
      IROPEN  = 0
      ITOP    = 0
      IBOT    = 0
      LDIC    = 0
      NRLFL   = 0
      ISEQNO  = 0
      ZCOM    = 0
      TIME    = 0
      L15     = 0
      L8      = 0
      L13     = 0
      LXLINK  = 0
      MAXLNK  = 0
      NREC    = 0
      NECH    = 0
      NMSG    = 0
      NDECK   = 0
C
      CALL XCSA
C
C     --- dump the control-file records written to the problem tape ----
      WRITE (6,900) NREC
  900 FORMAT ('NREC ',I3)
      DO 20 I = 1,NREC
         WRITE (6,901) I,RUN(I),NW(I),(REC(J,I),J=1,NW(I))
  901    FORMAT ('REC ',I3,1X,I12,1X,I3,20(1X,I12))
   20 CONTINUE
C
C     --- dump the echo lines ------------------------------------------
      WRITE (6,902) NECH
  902 FORMAT ('NECH ',I3)
      DO 30 I = 1,NECH
         WRITE (6,903) I,(ECH(J,I),J=1,20)
  903    FORMAT ('ECH ',I3,20(1X,I12))
   30 CONTINUE
C
C     --- dump the messages --------------------------------------------
      WRITE (6,904) NMSG
  904 FORMAT ('NMSG ',I3)
      DO 40 I = 1,NMSG
         WRITE (6,905) I,MSGCOD(I),MSGVAL(I)
  905    FORMAT ('MSG ',I3,1X,I6,1X,I12)
   40 CONTINUE
      STOP
      END
C
C     --- XREAD: return the next card of the fixed deck ----------------
C
      SUBROUTINE XREAD (*,BUFX)
      IMPLICIT INTEGER (A-Z)
      DIMENSION BUFX(20)
      CHARACTER*80 DECK(7)
      CHARACTER*80 LINE
      CHARACTER*4 C4(20)
      INTEGER IBUF(20)
      EQUIVALENCE (C4(1),IBUF(1))
      COMMON /DRVDCK/ NDECK
      DATA DECK /
     1  'ID    TEST,ABC,1,1',
     2  'APP   DISP',
     3  'TIME  1',
     4  'DIAG  8,9',
     5  'PREC  1',
     6  'SOL   101',
     7  'CEND' /
      NDECK = NDECK + 1
      IF (NDECK .GT. 7) RETURN 1
      LINE = DECK(NDECK)
      DO 10 I = 1,20
         C4(I) = LINE(4*I-3:4*I)
   10 CONTINUE
      DO 20 I = 1,20
         BUFX(I) = IBUF(I)
   20 CONTINUE
      RETURN
      END
C
C     --- OPEN: always succeeds ----------------------------------------
C
      SUBROUTINE OPEN (*,UNIT,BUF,MODE)
      IMPLICIT INTEGER (A-Z)
      DIMENSION BUF(1)
      RETURN
      END
C
C     --- CLOSE: no-op -------------------------------------------------
C
      SUBROUTINE CLOSE (UNIT,MODE)
      IMPLICIT INTEGER (A-Z)
      RETURN
      END
C
C     --- EOF: no-op ---------------------------------------------------
C
      SUBROUTINE EOF (UNIT)
      IMPLICIT INTEGER (A-Z)
      RETURN
      END
C
C     --- SKPFIL: no-op ------------------------------------------------
C
      SUBROUTINE SKPFIL (UNIT,N)
      IMPLICIT INTEGER (A-Z)
      RETURN
      END
C
C     --- FWDREC: always succeeds --------------------------------------
C
      SUBROUTINE FWDREC (*,UNIT,N)
      IMPLICIT INTEGER (A-Z)
      RETURN
      END
C
C     --- PAGE: no-op --------------------------------------------------
C
      SUBROUTINE PAGE
      IMPLICIT INTEGER (A-Z)
      RETURN
      END
C
C     --- WALTIM: fixed wall-clock time --------------------------------
C
      SUBROUTINE WALTIM (TIMEW)
      IMPLICIT INTEGER (A-Z)
      TIMEW = 12345
      RETURN
      END
C
C     --- KORSZ: fixed open-core size ----------------------------------
C
      FUNCTION KORSZ (A)
      IMPLICIT INTEGER (A-Z)
      DIMENSION A(1)
      KORSZ = 20000
      RETURN
      END
C
C     --- TAPBIT: tape bit is set --------------------------------------
C
      LOGICAL FUNCTION TAPBIT (I)
      IMPLICIT INTEGER (A-Z)
      TAPBIT = .TRUE.
      RETURN
      END
C
C     --- SSWTCH: all sense switches off -------------------------------
C
      SUBROUTINE SSWTCH (NBIT,L)
      IMPLICIT INTEGER (A-Z)
      L = 0
      RETURN
      END
C
C     --- MESAGE: record the call --------------------------------------
C
      SUBROUTINE MESAGE (CODE,VAL,NAME)
      IMPLICIT INTEGER (A-Z)
      DIMENSION NAME(1)
      COMMON /DRVMSG/ NMSG,MSGCOD(100),MSGVAL(100)
      NMSG = NMSG + 1
      MSGCOD(NMSG) = CODE
      MSGVAL(NMSG) = VAL
      RETURN
      END
C
C     --- WRITE: record problem-tape records and echo lines ------------
C
      SUBROUTINE WRITE (UNIT,DATA,N,MODE)
      IMPLICIT INTEGER (A-Z)
      DIMENSION DATA(1)
      COMMON /DRVREC/ NREC,NW(100),REC(20,100),RUN(100)
      COMMON /DRVECH/ NECH,ECH(80,100)
      NREC = NREC + 1
      NW(NREC) = N
      RUN(NREC) = UNIT
      DO 10 I = 1,N
         REC(I,NREC) = DATA(I)
   10 CONTINUE
      RETURN
      END
C
C     --- READ: return zeroed data -------------------------------------
C
      SUBROUTINE READ (*,*,UNIT,DATA,N,MODE,FLAG)
      IMPLICIT INTEGER (A-Z)
      DIMENSION DATA(1)
      DO 10 I = 1,N
         DATA(I) = 0
   10 CONTINUE
      FLAG = 0
      RETURN
      END
C
C     --- XRGDFM: no-op ------------------------------------------------
C
      SUBROUTINE XRGDFM (SOLU,OSOLU,APPREC,IUFILE,DMAPBF,ISIZE,
     1                   NSCR,NOGO)
      IMPLICIT INTEGER (A-Z)
      DIMENSION SOLU(1),OSOLU(1),IUFILE(1),DMAPBF(1)
      RETURN
      END
C
C     --- DMPALT: no-op ------------------------------------------------
C
      SUBROUTINE DMPALT (ISIZE,DMAPBF,PTAP)
      IMPLICIT INTEGER (A-Z)
      DIMENSION DMAPBF(1)
      RETURN
      END
C
C     --- NSINFO: no-op ------------------------------------------------
C
      SUBROUTINE NSINFO (N)
      IMPLICIT INTEGER (A-Z)
      RETURN
      END
C
C     --- FACIL: report facility 1 -------------------------------------
C
      SUBROUTINE FACIL (UNIT,JJ)
      IMPLICIT INTEGER (A-Z)
      JJ = 1
      RETURN
      END
C
C     --- LOGFIL: no-op ------------------------------------------------
C
      SUBROUTINE LOGFIL (CARD)
      IMPLICIT INTEGER (A-Z)
      DIMENSION CARD(20)
      RETURN
      END
