      PROGRAM XSEMDRV
C     Fixed-input driver for XSEM00 ( mis/xsem00.f ).
C
C     XSEM00 is the link-1 executive: it runs the preface, then loops
C     reading OSCAR entries from the POOL data block, builds the FIST and
C     the /BLANK/ parameter list for each entry, and dispatches to the
C     module named by the high half of OSCAR word 3.  It has no RETURN
C     statement - every path ends either in a dispatched module or in a
C     fatal MESAGE - so the driver runs one scenario per process and the
C     golden is the concatenation of the scenario runs.
C
C     Every callee is a deterministic stand-in that prints a fixed-format
C     trace line.  The three vendor support routines XSEM00 needs are
C     reproduced at the bottom of this file, so the driver links against
C     the vendor module alone and needs no other vendor object:
C       ANDF   - bitwise AND            (mapfns.f:  IAND(I,J))
C       KHRFN1 - BCD byte replacement   (khrfn1.f:  CHARACTER*4 equivalence)
C       BTSTRP - machine constants      (btstrp.f:  MACH = 7 values)
C
C     NOTE ON /SEM/ WORD 1.  btstrp.f declares the block as
C     COMMON /SEM / A, MASK2, MASK3, LNKNOS(15) and then assigns a LOCAL
C     variable named MASK, so the first word of /SEM/ is never written and
C     the pinned baseline runs with MASK = 0.  XSEM00 uses that word to
C     decode the OSCAR type code and the DMAP sequence number, so with the
C     baseline value both are always 0.  Scenario 1 therefore runs with the
C     untouched BTSTRP value, and scenarios 2..20 set MASK = 32767 (the
C     value the 1995 build carried) so that the type-O / type-F split and
C     the sequence-number extraction are actually exercised.
C
C     Build (the ticket's canonical driver command - self-contained):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -ffixed-line-length-none -o /tmp/xsem00_drv \
C         parity/drivers/xsem00.f vendor/nastran95/mis/xsem00.f
C     Run:
C       for i in 1 2 ... 22 ; do echo $i | /tmp/xsem00_drv ; done
C
      IMPLICIT INTEGER (A-Z)
      CHARACTER*4   W4(4)
      COMMON /MACHIN/ MACH
      COMMON /SEM   / MASK, MASK2, MASK3, LINKNM(15)
      COMMON /SYSTEM/ SYSBUF, XX(20), LINKNO, XXX(16), NBPC, NBPW, NCPW,
     1                XXXX(53), ISPERLNK
      COMMON /XLINK / LXLINK, MAXLNK, MXLINK(1)
      COMMON /XFIST / FIST(2)
      COMMON /XPFIST/ FSTRST
      COMMON /OSCENT/ INOSCR(200)
      COMMON /ZZZZZZ/ DATABF(2000)
      COMMON /BLANK / PARAM(100)
      COMMON /XVPS  / VPS(200)
      COMMON /MSGX  / NMSG, MMSG, MSG(4,1)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      EQUIVALENCE (W4(1), XX(1))
C
C     Read the scenario number from unit 5.
C
      READ (5,*) SCEN
      WRITE (6,900) SCEN
  900 FORMAT ('SCEN ',I3)
C
C     Machine constants, exactly as the baseline gets them.
C
      CALL BTSTRP
      WRITE (6,901) MASK, MASK2, MASK3, MACH, NBPC, NBPW, NCPW, SYSBUF
  901 FORMAT ('BTSTRP mask=',I12,' mask2=',I12,' mask3=',I12,' mach=',I4,
     1        ' nbpc=',I4,' nbpw=',I4,' ncpw=',I4,' sysbuf=',I6)
C
C     Reset the executive state.
C
      DO 10 I = 1, 200
        INOSCR(I) = 0
   10 CONTINUE
      DO 20 I = 1, 100
        PARAM(I) = 0
   20 CONTINUE
      DO 30 I = 1, 200
        VPS(I) = 0
   30 CONTINUE
      DO 40 I = 1, 24
        RRET(I) = 2
        GNM(I) = 0
        DO 35 J = 1, 200
          REC(J,I) = 0
   35   CONTINUE
   40 CONTINUE
      NRECS   = 0
      RPOS    = 0
      OPENALT = 0
      GNMX    = 0
      KORV    = 2000
      TMV     = 100
      SSV(1)  = 0
      SSV(2)  = 0
      SSV(3)  = 0
      SSV(4)  = 0
      FIST(1) = 0
      FIST(2) = 0
      FSTRST  = 0
      NMSG    = 0
      MMSG    = 1
      LINKNO  = 0
      ISPERLNK= 0
      LXLINK  = 0
      MAXLNK  = 1
      MXLINK(1) = 0
      DO 50 I = 1, 15
        LINKNM(I) = 0
   50 CONTINUE
C
C     /SYSTEM/ B(2) is NOUT (equivalenced to XX(1) in XSEM00) and
C     B(20) is PLOTF (equivalenced to XX(19)).  Send everything to unit 6.
C
      XX(1)  = 6
      XX(19) = 0
      XX(17) = 0
C
C     A small /XVPS/ table: entry 11 has length 3 and values 101,102,103;
C     entry 21 has length 2 and values 201,202.
C
      VPS(10) = 3
      VPS(11) = 101
      VPS(12) = 102
      VPS(13) = 103
      VPS(20) = 2
      VPS(21) = 201
      VPS(22) = 202
C
C     Every POOL record reads back normally (return code 2) unless a
C     scenario overrides it.
C
      DO 60 I = 1, 24
        RRET(I) = 2
   60 CONTINUE
C
      CALL SCENARIO
C
C     XSEM00 never returns; if it does, say so and stop.
C
      WRITE (6,902)
  902 FORMAT ('XSEM00 RETURNED')
      STOP
      END
C
C     ------------------------------------------------------------------
C     Record builders.
C
C     MKENT lays out one OSCAR entry in column K of REC and returns the
C     offset of the first parameter word in PP.  The layout is the one
C     XSEM00 walks: word 7 is the input-file count, then 3 words per
C     input file, then the output-file count, 3 words per output file,
C     then the scratch count, then the parameter count.
C     ------------------------------------------------------------------
      SUBROUTINE MKENT(K,MODNO,MPLER,MODX,N1,N2,ISEQ,NIN,NOUT,NSCR,NPAR)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      DO 10 I = 1, 200
        REC(I,K) = 0
   10 CONTINUE
      REC(1,K) = 0
      REC(2,K) = MODNO
      REC(3,K) = MPLER + MODX*65536
      REC(4,K) = N1
      REC(5,K) = N2
      REC(6,K) = ISEQ
      P = 7
      REC(P,K) = NIN
      P = P + 1 + 3*NIN
      REC(P,K) = NOUT
      P = P + 1 + 3*NOUT
      REC(P,K) = NSCR
      P = P + 1
      REC(P,K) = NPAR
      PP = P + 1
      RETURN
      END
C
C     SETFIL stores one 3-word file name at offset P of column K.
C
      SUBROUTINE SETFIL(K,P,N1,N2)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      REC(P,K)   = N1
      REC(P+1,K) = N2
      REC(P+2,K) = 0
      RETURN
      END
C
C     SETPAR stores one constant parameter (length L, then L values).
C
      SUBROUTINE SETPAR(K,P,L,V1,V2,V3)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      REC(P,K) = L
      IF (L .GE. 1) REC(P+1,K) = V1
      IF (L .GE. 2) REC(P+2,K) = V2
      IF (L .GE. 3) REC(P+3,K) = V3
      RETURN
      END
C
C     ------------------------------------------------------------------
C     One scenario per process.  Each builds the POOL record set and the
C     GNFIST / OPEN / READ behaviour, then hands control to XSEM00.
C     ------------------------------------------------------------------
      SUBROUTINE SCENARIO
      IMPLICIT INTEGER (A-Z)
      COMMON /SEM   / MASK, MASK2, MASK3, LINKNM(15)
      COMMON /SYSTEM/ SYSBUF, XX(20), LINKNO, XXX(16), NBPC, NBPW, NCPW,
     1                XXXX(53), ISPERLNK
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      INTEGER XCHK, XSAV, XEQU, XPUR, EXIT
      DATA XCHK /4HXCHK/, XSAV /4HXSAV/, XEQU /4HXEQU/, XPUR /4HXPUR/
      DATA EXIT /4HEXIT/
C
      IF (SCEN .EQ. 1) THEN
C       Baseline /SEM/ word 1 (BTSTRP leaves it 0).  Type F entry.
        MASK = 0
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,2,1,1,3)
        CALL SETFIL(1,8,4HGRID,4H    )
        CALL SETFIL(1,11,4HEDT ,4H    )
        CALL SETFIL(1,15,4HOUT1,4H    )
        CALL SETPAR(1,20,2,1,2,0)
        CALL SETPAR(1,23,1,7,0,0)
        REC(25,1) = IOR(11,ISHFT(1,31))
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 2) THEN
C       MASK = 32767, type F, same entry as scenario 1.
        MASK = 32767
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,2,1,1,3)
        CALL SETFIL(1,8,4HGRID,4H    )
        CALL SETFIL(1,11,4HEDT ,4H    )
        CALL SETFIL(1,15,4HOUT1,4H    )
        CALL SETPAR(1,20,2,1,2,0)
        CALL SETPAR(1,23,1,7,0,0)
        REC(25,1) = IOR(11,ISHFT(1,31))
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 3) THEN
C       Type O entry: the output-file pass is skipped (110 -> 120).
        MASK = 32767
        CALL MKENT(1,7,2,3,XCHK,4H    ,-5,1,0,0,0)
        CALL SETFIL(1,8,4HGRID,4H    )
        REC(11,1) = 2
        REC(12,1) = 1
        REC(13,1) = 1
        REC(14,1) = 9
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 4) THEN
C       TYPECD = 3 > 2: all file processing is skipped (-> 200).
        MASK = 32767
        CALL MKENT(1,7,3,3,XCHK,4H    ,-5,1,1,1,1)
        CALL SETFIL(1,8,4HGRID,4H    )
        CALL SETFIL(1,12,4HOUT1,4H    )
        CALL SETPAR(1,17,1,5,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 5) THEN
C       Execute flag off (sequence number 0): entry is skipped.
        MASK = 32767
        CALL MKENT(1,7,1,3,XCHK,4H    ,0,1,0,0,0)
        CALL SETFIL(1,8,4HGRID,4H    )
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 6) THEN
C       Execute flag off (sequence number positive): entry is skipped.
        MASK = 32767
        CALL MKENT(1,7,1,3,XCHK,4H    ,7,1,0,0,0)
        CALL SETFIL(1,8,4HGRID,4H    )
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 7) THEN
C       GNFIST returns a negative MODNO on the second input file, which
C       sends XSEM00 back to label 60 to rebuild the FIST from scratch.
        MASK = 32767
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,2,0,0,0)
        CALL SETFIL(1,8,4HGRID,4H    )
        CALL SETFIL(1,11,4HEDT ,4H    )
        GNMX = 2
        GNM(2) = 1
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 8) THEN
C       GNFIST returns MODNO = 0: message -18 and a fatal exit.
        MASK = 32767
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,1,0,0,0)
        CALL SETFIL(1,8,4HGRID,4H    )
        GNMX = 1
        GNM(1) = 2
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 9) THEN
C       MODX = 1 is one of the three reserved slots: link spec error 940.
        MASK = 32767
        CALL MKENT(1,7,1,1,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 1
C
      ELSE IF (SCEN .EQ. 10) THEN
C       MODX = 300 is past the end of the dispatch table: error 940.
        MASK = 32767
        CALL MKENT(1,7,1,300,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 1
C
      ELSE IF (SCEN .EQ. 11) THEN
C       MODX = 217 is the last table slot (NORMAL).
        MASK = 32767
        CALL MKENT(1,7,1,217,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE
        CALL SCEN2
      END IF
      CALL XSEM00
      RETURN
      END
C
C     Scenarios 12..22.
C
      SUBROUTINE SCEN2
      IMPLICIT INTEGER (A-Z)
      COMMON /SEM   / MASK, MASK2, MASK3, LINKNM(15)
      COMMON /SYSTEM/ SYSBUF, XX(20), LINKNO, XXX(16), NBPC, NBPW, NCPW,
     1                XXXX(53), ISPERLNK
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      INTEGER XCHK, XSAV, XEQU, XPUR, EXIT
      DATA XCHK /4HXCHK/, XSAV /4HXSAV/, XEQU /4HXEQU/, XPUR /4HXPUR/
      DATA EXIT /4HEXIT/
C
      MASK = 32767
      IF (SCEN .EQ. 12) THEN
C       XSAV: the "module began" CONMSG is suppressed on the next pass.
        CALL MKENT(1,7,1,3,XSAV,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 13) THEN
C       YCHK is the same word as XCHK, so the same suppression applies.
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 14) THEN
C       XEQU: the module name is replaced by EQUIV.
        CALL MKENT(1,7,1,3,XEQU,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 15) THEN
C       XPUR: the module name is replaced by PURGE.
        CALL MKENT(1,7,1,3,XPUR,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 16) THEN
C       EXIT with no time left: message -50 is suppressed.
        TMV = 0
        CALL MKENT(1,7,1,3,EXIT,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 17) THEN
C       Any other module with no time left: message -50 is fatal.
        TMV = 0
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 18) THEN
C       OPEN takes its alternate return: link spec error 270.
        OPENALT = 1
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 19) THEN
C       READ returns normally (record larger than the buffer): error 290.
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,0,0,0,0)
        RRET(1) = 0
        NRECS = 1
C
      ELSE IF (SCEN .EQ. 20) THEN
C       Twelve scratch files: exercises the two-digit SCRTCH name path.
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,0,0,12,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 21) THEN
C       No parameters at all: PARMN = 0 jumps straight to 200.
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE IF (SCEN .EQ. 22) THEN
C       Negative PLOTF is forced to 1 after IPLOT saves the old value.
        XX(19) = -3
        CALL MKENT(1,7,1,3,XCHK,4H    ,-5,0,0,0,0)
        NRECS = 2
        RRET(2) = 1
C
      ELSE
        WRITE (6,900) SCEN
  900   FORMAT ('UNKNOWN SCENARIO ',I3)
        STOP
      END IF
      RETURN
      END
C
C     ------------------------------------------------------------------
C     Self-contained replacements for the vendor support routines.
C
C     These three are the only non-intrinsic externals that XSEM00 and
C     this driver need.  They are reproduced here (rather than linked from
C     vendor/nastran95/mds) so that the driver builds with the ticket's
C     canonical command, which names only the driver and the module.
C     ------------------------------------------------------------------
      INTEGER FUNCTION ANDF (I,J)
C     Bitwise AND.  Identical to the ANDF entry of mds/mapfns.f.
      IMPLICIT INTEGER (A-Z)
      ANDF = IAND(I,J)
      RETURN
      END
C
      INTEGER FUNCTION KHRFN1 (WORD1,I,WORD2,J)
C     Replace byte I of WORD1 with byte J of WORD2 (bytes counted from
C     the left).  This is the "simplified version" of mds/khrfn1.f, which
C     is the code path the pinned baseline compiles: a CHARACTER*4 view of
C     each word, one character assignment, and the word read back.
      IMPLICIT INTEGER (A-Z)
      INTEGER      WORD1(1),WORD2(1),TEMP1,TEMP2
      CHARACTER*4  TEMPC1,TEMPC2
      EQUIVALENCE (TEMP1,TEMPC1), (TEMP2,TEMPC2)
      TEMP1 = WORD1(1)
      TEMP2 = WORD2(1)
      II = IABS(I)
      JJ = IABS(J)
      TEMPC1(II:II) = TEMPC2(JJ:JJ)
      KHRFN1 = TEMP1
      RETURN
      END
C
      SUBROUTINE BTSTRP
C     Machine-dependent constants, exactly as mds/btstrp.f computes them
C     for the machine it selects (MACH = 7, the SUN entry of MCONST).
C
C     Only the constants XSEM00 and this driver actually read are set:
C       /MACHIN/ MACH, /SYSTEM/ SYSBUF, NOUT, LINKNO, NBPC, NBPW, NCPW,
C       ISPERLNK, and /SEM/ MASK2, MASK3.
C     The remaining btstrp.f outputs (IDATE, /LHPWX/, /TWO/, /CHMACH/,
C     /XXREAD/, INTP, NLPP, IPREC, LPCH, LDICT) are not read by XSEM00 or
C     by this driver, so they are omitted.
C
C     /SEM/ word 1 is deliberately NOT written: btstrp.f assigns a local
C     variable named MASK instead of the common word, so the baseline
C     leaves it at zero.  See the note at the top of this file.
      IMPLICIT INTEGER (A-Z)
      COMMON /MACHIN/ MACH
      COMMON /SEM   / MASK, MASK2, MASK3, LINKNM(15)
      COMMON /SYSTEM/ SYSBUF, XX(20), LINKNO, XXX(16), NBPC, NBPW, NCPW,
     1                XXXX(53), ISPERLNK
C
C     MCONST(MACH) = 1028 -> SYSBUF.
C
      MACH   = 7
      SYSBUF = 1028
C
C     MCONST(MACH+NMACH) = 506 -> INTP = 5, OUTTAP = 6 (NOUT).
C
      XX(1) = 6
C
C     MCONST(MACH+3*NMACH) = 832 -> NBPC = 8, NBPW = 32.
C
      NBPC = 8
      NBPW = 32
C
C     NCPW = NBPW/NBPC.
C
      NCPW = NBPW/NBPC
C
C     MCONST(MACH+8*NMACH) = 1675 -> SPERLK (ISPERLNK).
C
      ISPERLNK = 1675
C
C     MASK2 = COMPLF(LSHIFT(2**NBPC-1, NBPW-4*NBPC))
C     MASK3 = RSHIFT(COMPLF(0),1)
C     with mapfns.f's COMPLF = NOT and RSHIFT = ISHFT(I,-J).
C
      MASK2 = NOT(ISHFT(2**NBPC-1, NBPW-4*NBPC))
      MASK3 = ISHFT(NOT(0),-1)
C
C     LINKNO = LNKNOS(1), the first word of /SEM/ after MASK3, which
C     btstrp.f never writes.
C
      LINKNO = LINKNM(1)
      RETURN
      END
C
C     ------------------------------------------------------------------
C     Deterministic stand-ins for everything XSEM00 calls.
C     ------------------------------------------------------------------
      SUBROUTINE TDATE (DATE)
      IMPLICIT INTEGER (A-Z)
      DATE = 0
      RETURN
      END
C
      SUBROUTINE CONMSG (MESAGE,NWORDS,IDUMMY)
      IMPLICIT INTEGER (A-Z)
      DIMENSION MESAGE(4)
      INTEGER W(4)
      CHARACTER*16 C
      EQUIVALENCE (W(1),C)
      DO 10 I = 1, 4
        W(I) = MESAGE(I)
   10 CONTINUE
      WRITE (6,900) NWORDS, IDUMMY, C
  900 FORMAT ('CONMSG nw=',I2,' id=',I7,' w=[',A16,']')
      RETURN
      END
C
      SUBROUTINE SEMINT (DEBUG1)
      IMPLICIT INTEGER (A-Z)
      WRITE (6,900) DEBUG1
  900 FORMAT ('SEMINT ',I3)
      RETURN
      END
C
      SUBROUTINE MSGWRT
      IMPLICIT INTEGER (A-Z)
      WRITE (6,900)
  900 FORMAT ('MSGWRT')
      RETURN
      END
C
      SUBROUTINE OPEN (*,NAMFIL,BUFF,OP)
      IMPLICIT INTEGER (A-Z)
      INTEGER BUFF(1)
      INTEGER W(2)
      CHARACTER*8 C
      EQUIVALENCE (W(1),C)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      W(1) = NAMFIL
      W(2) = 538976288
      WRITE (6,900) C, OP, OPENALT
  900 FORMAT ('OPEN name=[',A8,'] op=',I3,' alt=',I2)
      IF (OPENALT .NE. 0) RETURN 1
      RETURN
      END
C
      SUBROUTINE CLOSE (FILE,IOP)
      IMPLICIT INTEGER (A-Z)
      INTEGER W(2)
      CHARACTER*8 C
      EQUIVALENCE (W(1),C)
      W(1) = FILE
      W(2) = 538976288
      WRITE (6,900) C, IOP
  900 FORMAT ('CLOSE name=[',A8,'] op=',I3)
      RETURN
      END
C
      SUBROUTINE READ (*,*,FILE,IDATA,N,IEORFL,M)
      IMPLICIT INTEGER (A-Z)
      INTEGER IDATA(1)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      RPOS = RPOS + 1
      IF (RPOS .GT. NRECS) THEN
        WRITE (6,900) FILE, N, IEORFL, 1
        RETURN 1
      END IF
      IRET = RRET(RPOS)
      IF (IRET .EQ. 0) THEN
        WRITE (6,900) FILE, N, IEORFL, 0
        RETURN
      END IF
      DO 10 I = 1, N
        IDATA(I) = REC(I,RPOS)
   10 CONTINUE
      WRITE (6,900) FILE, N, IEORFL, 2
      RETURN 2
  900 FORMAT ('READ file=',I6,' n=',I4,' ieor=',I2,' ret=',I2)
      END
C
      SUBROUTINE GNFIST (FILENM,FISTNM,MODNO)
      IMPLICIT INTEGER (A-Z)
      INTEGER FILENM(2), W(2)
      CHARACTER*8 C
      EQUIVALENCE (W(1),C)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      COMMON /DRVC  / NCALL
      NCALL = NCALL + 1
      W(1) = FILENM(1)
      W(2) = FILENM(2)
      IF (NCALL .LE. GNMX) THEN
        IF (GNM(NCALL) .EQ. 1) MODNO = -MODNO
        IF (GNM(NCALL) .EQ. 2) MODNO = 0
      END IF
      WRITE (6,900) C, FISTNM, MODNO
  900 FORMAT ('GNFIST name=[',A8,'] fistnm=',I4,' modno=',I6)
      RETURN
      END
C
      SUBROUTINE TMTOGO (TOGO)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      TOGO = TMV
      WRITE (6,900) TOGO
  900 FORMAT ('TMTOGO ',I6)
      RETURN
      END
C
      SUBROUTINE SSWTCH (NBIT,L)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      IF (NBIT .GE. 1 .AND. NBIT .LE. 4) THEN
        L = SSV(NBIT)
      ELSE
        L = 0
      END IF
      WRITE (6,900) NBIT, L
  900 FORMAT ('SSWTCH bit=',I3,' val=',I2)
      RETURN
      END
C
      FUNCTION KORSZ (I)
      IMPLICIT INTEGER (A-Z)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      KORSZ = KORV
      WRITE (6,900) KORSZ
  900 FORMAT ('KORSZ ',I6)
      RETURN
      END
C
      SUBROUTINE MESAGE (NO,PARM,NAME)
      IMPLICIT INTEGER (A-Z)
      INTEGER NAME(2), W(2)
      CHARACTER*8 C
      EQUIVALENCE (W(1),C)
      COMMON /SYSTEM/ SYSBUF, XX(20), LINKNO, XXX(16), NBPC, NBPW, NCPW,
     1                XXXX(53), ISPERLNK
      COMMON /XFIST / FIST(2)
      COMMON /OSCENT/ INOSCR(200)
      COMMON /BLANK / PARAM(100)
      COMMON /MSGX  / NMSG, MMSG, MSG(4,1)
      COMMON /DRVR  / NRECS, RPOS, REC(200,24), RRET(24), OPENALT,
     1                GNMX, GNM(24), KORV, TMV, SSV(4), SCEN, PP
      W(1) = NAME(1)
      W(2) = NAME(2)
      WRITE (6,900) NO, PARM, C
  900 FORMAT ('MESAGE no=',I5,' parm=',I6,' name=[',A8,']')
      IF (NO .GE. 0) RETURN
C
C     Fatal: dump the executive state and stop, exactly as the baseline
C     terminates the run.
C
      WRITE (6,901) FIST(1), FIST(2), NMSG, XX(19), ISPERLNK, LINKNO
  901 FORMAT ('FINAL fist1=',I4,' fist2=',I4,' nmsg=',I3,' plotf=',I4,
     1        ' isperlnk=',I2,' linkno=',I4)
      WRITE (6,902) (PARAM(I),I=1,8)
  902 FORMAT ('FINAL param=',8I6)
      WRITE (6,903) (INOSCR(I),I=1,8)
  903 FORMAT ('FINAL inoscr=',8I12)
      WRITE (6,904) RPOS, NRECS
  904 FORMAT ('FINAL rpos=',I3,' nrecs=',I3)
      STOP
      END
C
C     ------------------------------------------------------------------
C     Stand-ins for the 188 modules in the XSEM00 dispatch table.  Each
C     entry prints its own name so the trace shows which module the
C     executive selected.
C     ------------------------------------------------------------------
      SUBROUTINE XSEMST
      IMPLICIT INTEGER (A-Z)
      RETURN
      ENTRY XCHK
      WRITE (6,900) 'XCHK'
      RETURN
      ENTRY XCEI
      WRITE (6,900) 'XCEI'
      RETURN
      ENTRY XSAVE
      WRITE (6,900) 'XSAVE'
      RETURN
      ENTRY XPURGE
      WRITE (6,900) 'XPURGE'
      RETURN
      ENTRY XEQUIV
      WRITE (6,900) 'XEQUIV'
      RETURN
      ENTRY DADD
      WRITE (6,900) 'DADD'
      RETURN
      ENTRY DADD5
      WRITE (6,900) 'DADD5'
      RETURN
      ENTRY AMG
      WRITE (6,900) 'AMG'
      RETURN
      ENTRY AMP
      WRITE (6,900) 'AMP'
      RETURN
      ENTRY APD
      WRITE (6,900) 'APD'
      RETURN
      ENTRY BMG
      WRITE (6,900) 'BMG'
      RETURN
      ENTRY CASE
      WRITE (6,900) 'CASE'
      RETURN
      ENTRY CYCT1
      WRITE (6,900) 'CYCT1'
      RETURN
      ENTRY CYCT2
      WRITE (6,900) 'CYCT2'
      RETURN
      ENTRY CEAD
      WRITE (6,900) 'CEAD'
      RETURN
      ENTRY CURV
      WRITE (6,900) 'CURV'
      RETURN
      ENTRY DDR
      WRITE (6,900) 'DDR'
      RETURN
      ENTRY DDR1
      WRITE (6,900) 'DDR1'
      RETURN
      ENTRY DDR2
      WRITE (6,900) 'DDR2'
      RETURN
      ENTRY DDRMM
      WRITE (6,900) 'DDRMM'
      RETURN
      ENTRY DDCOMP
      WRITE (6,900) 'DDCOMP'
      RETURN
      ENTRY DIAGON
      WRITE (6,900) 'DIAGON'
      RETURN
      ENTRY DPD
      WRITE (6,900) 'DPD'
      RETURN
      ENTRY DSCHK
      WRITE (6,900) 'DSCHK'
      RETURN
      ENTRY DSMG1
      WRITE (6,900) 'DSMG1'
      RETURN
      ENTRY DSMG2
      WRITE (6,900) 'DSMG2'
      RETURN
      ENTRY DUMOD1
      WRITE (6,900) 'DUMOD1'
      RETURN
      ENTRY DUMOD2
      WRITE (6,900) 'DUMOD2'
      RETURN
      ENTRY DUMOD3
      WRITE (6,900) 'DUMOD3'
      RETURN
      ENTRY DUMOD4
      WRITE (6,900) 'DUMOD4'
      RETURN
      ENTRY EMA1
      WRITE (6,900) 'EMA1'
      RETURN
      ENTRY EMG
      WRITE (6,900) 'EMG'
      RETURN
      ENTRY FA1
      WRITE (6,900) 'FA1'
      RETURN
      ENTRY FA2
      WRITE (6,900) 'FA2'
      RETURN
      ENTRY DFBS
      WRITE (6,900) 'DFBS'
      RETURN
      ENTRY FRLG
      WRITE (6,900) 'FRLG'
      RETURN
      ENTRY FRRD
      WRITE (6,900) 'FRRD'
      RETURN
      ENTRY GI
      WRITE (6,900) 'GI'
      RETURN
      ENTRY GKAD
      WRITE (6,900) 'GKAD'
      RETURN
      ENTRY GKAM
      WRITE (6,900) 'GKAM'
      RETURN
      ENTRY GP1
      WRITE (6,900) 'GP1'
      RETURN
      ENTRY GP2
      WRITE (6,900) 'GP2'
      RETURN
      ENTRY GP3
      WRITE (6,900) 'GP3'
      RETURN
      ENTRY GP4
      WRITE (6,900) 'GP4'
      RETURN
      ENTRY GPCYC
      WRITE (6,900) 'GPCYC'
      RETURN
      ENTRY GPFDR
      WRITE (6,900) 'GPFDR'
      RETURN
      ENTRY DUMOD5
      WRITE (6,900) 'DUMOD5'
      RETURN
      ENTRY GPWG
      WRITE (6,900) 'GPWG'
      RETURN
      ENTRY INPUT
      WRITE (6,900) 'INPUT'
      RETURN
      ENTRY INPTT1
      WRITE (6,900) 'INPTT1'
      RETURN
      ENTRY INPTT2
      WRITE (6,900) 'INPTT2'
      RETURN
      ENTRY INPTT3
      WRITE (6,900) 'INPTT3'
      RETURN
      ENTRY INPTT4
      WRITE (6,900) 'INPTT4'
      RETURN
      ENTRY MATGEN
      WRITE (6,900) 'MATGEN'
      RETURN
      ENTRY MATGPR
      WRITE (6,900) 'MATGPR'
      RETURN
      ENTRY MATPRN
      WRITE (6,900) 'MATPRN'
      RETURN
      ENTRY PRTINT
      WRITE (6,900) 'PRTINT'
      RETURN
      ENTRY MCE1
      WRITE (6,900) 'MCE1'
      RETURN
      ENTRY MCE2
      WRITE (6,900) 'MCE2'
      RETURN
      ENTRY MERGE1
      WRITE (6,900) 'MERGE1'
      RETURN
      ENTRY MODA
      WRITE (6,900) 'MODA'
      RETURN
      ENTRY MODACC
      WRITE (6,900) 'MODACC'
      RETURN
      ENTRY MODB
      WRITE (6,900) 'MODB'
      RETURN
      ENTRY MODC
      WRITE (6,900) 'MODC'
      RETURN
      ENTRY DMPYAD
      WRITE (6,900) 'DMPYAD'
      RETURN
      ENTRY MTRXIN
      WRITE (6,900) 'MTRXIN'
      RETURN
      ENTRY OFP
      WRITE (6,900) 'OFP'
      RETURN
      ENTRY OPTPR1
      WRITE (6,900) 'OPTPR1'
      RETURN
      ENTRY OPTPR2
      WRITE (6,900) 'OPTPR2'
      RETURN
      ENTRY OUTPT
      WRITE (6,900) 'OUTPT'
      RETURN
      ENTRY OUTPT1
      WRITE (6,900) 'OUTPT1'
      RETURN
      ENTRY OUTPT2
      WRITE (6,900) 'OUTPT2'
      RETURN
      ENTRY OUTPT3
      WRITE (6,900) 'OUTPT3'
      RETURN
      ENTRY OUTPT4
      WRITE (6,900) 'OUTPT4'
      RETURN
      ENTRY QPARAM
      WRITE (6,900) 'QPARAM'
      RETURN
      ENTRY PARAML
      WRITE (6,900) 'PARAML'
      RETURN
      ENTRY QPARMR
      WRITE (6,900) 'QPARMR'
      RETURN
      ENTRY PARTN1
      WRITE (6,900) 'PARTN1'
      RETURN
      ENTRY MRED1
      WRITE (6,900) 'MRED1'
      RETURN
      ENTRY MRED2
      WRITE (6,900) 'MRED2'
      RETURN
      ENTRY CMRD2
      WRITE (6,900) 'CMRD2'
      RETURN
      ENTRY PLA1
      WRITE (6,900) 'PLA1'
      RETURN
      ENTRY PLA2
      WRITE (6,900) 'PLA2'
      RETURN
      ENTRY PLA3
      WRITE (6,900) 'PLA3'
      RETURN
      ENTRY PLA4
      WRITE (6,900) 'PLA4'
      RETURN
      ENTRY DPLOT
      WRITE (6,900) 'DPLOT'
      RETURN
      ENTRY DPLTST
      WRITE (6,900) 'DPLTST'
      RETURN
      ENTRY PLTTRA
      WRITE (6,900) 'PLTTRA'
      RETURN
      ENTRY PRTMSG
      WRITE (6,900) 'PRTMSG'
      RETURN
      ENTRY PRTPRM
      WRITE (6,900) 'PRTPRM'
      RETURN
      ENTRY RANDOM
      WRITE (6,900) 'RANDOM'
      RETURN
      ENTRY RBMG1
      WRITE (6,900) 'RBMG1'
      RETURN
      ENTRY RBMG2
      WRITE (6,900) 'RBMG2'
      RETURN
      ENTRY RBMG3
      WRITE (6,900) 'RBMG3'
      RETURN
      ENTRY RBMG4
      WRITE (6,900) 'RBMG4'
      RETURN
      ENTRY REIG
      WRITE (6,900) 'REIG'
      RETURN
      ENTRY RMG
      WRITE (6,900) 'RMG'
      RETURN
      ENTRY SCALAR
      WRITE (6,900) 'SCALAR'
      RETURN
      ENTRY SCE1
      WRITE (6,900) 'SCE1'
      RETURN
      ENTRY SDR1
      WRITE (6,900) 'SDR1'
      RETURN
      ENTRY SDR2
      WRITE (6,900) 'SDR2'
      RETURN
      ENTRY SDR3
      WRITE (6,900) 'SDR3'
      RETURN
      ENTRY SDRHT
      WRITE (6,900) 'SDRHT'
      RETURN
      ENTRY SEEMAT
      WRITE (6,900) 'SEEMAT'
      RETURN
      ENTRY SETVAL
      WRITE (6,900) 'SETVAL'
      RETURN
      ENTRY SMA1
      WRITE (6,900) 'SMA1'
      RETURN
      ENTRY SMA2
      WRITE (6,900) 'SMA2'
      RETURN
      ENTRY SMA3
      WRITE (6,900) 'SMA3'
      RETURN
      ENTRY SMP1
      WRITE (6,900) 'SMP1'
      RETURN
      ENTRY SMP2
      WRITE (6,900) 'SMP2'
      RETURN
      ENTRY SMPYAD
      WRITE (6,900) 'SMPYAD'
      RETURN
      ENTRY SOLVE
      WRITE (6,900) 'SOLVE'
      RETURN
      ENTRY SSG1
      WRITE (6,900) 'SSG1'
      RETURN
      ENTRY SSG2
      WRITE (6,900) 'SSG2'
      RETURN
      ENTRY SSG3
      WRITE (6,900) 'SSG3'
      RETURN
      ENTRY SSG4
      WRITE (6,900) 'SSG4'
      RETURN
      ENTRY SSGHT
      WRITE (6,900) 'SSGHT'
      RETURN
      ENTRY TA1
      WRITE (6,900) 'TA1'
      RETURN
      ENTRY TABPCH
      WRITE (6,900) 'TABPCH'
      RETURN
      ENTRY TABFMT
      WRITE (6,900) 'TABFMT'
      RETURN
      ENTRY TABPT
      WRITE (6,900) 'TABPT'
      RETURN
      ENTRY TIMTST
      WRITE (6,900) 'TIMTST'
      RETURN
      ENTRY TRD
      WRITE (6,900) 'TRD'
      RETURN
      ENTRY TRHT
      WRITE (6,900) 'TRHT'
      RETURN
      ENTRY TRLG
      WRITE (6,900) 'TRLG'
      RETURN
      ENTRY DTRANP
      WRITE (6,900) 'DTRANP'
      RETURN
      ENTRY DUMERG
      WRITE (6,900) 'DUMERG'
      RETURN
      ENTRY DUPART
      WRITE (6,900) 'DUPART'
      RETURN
      ENTRY VDR
      WRITE (6,900) 'VDR'
      RETURN
      ENTRY VEC
      WRITE (6,900) 'VEC'
      RETURN
      ENTRY XYPLOT
      WRITE (6,900) 'XYPLOT'
      RETURN
      ENTRY XYPRPT
      WRITE (6,900) 'XYPRPT'
      RETURN
      ENTRY XYTRAN
      WRITE (6,900) 'XYTRAN'
      RETURN
      ENTRY COMB1
      WRITE (6,900) 'COMB1'
      RETURN
      ENTRY COMB2
      WRITE (6,900) 'COMB2'
      RETURN
      ENTRY EXIO
      WRITE (6,900) 'EXIO'
      RETURN
      ENTRY RCOVR
      WRITE (6,900) 'RCOVR'
      RETURN
      ENTRY EMFLD
      WRITE (6,900) 'EMFLD'
      RETURN
      ENTRY RCOVR3
      WRITE (6,900) 'RCOVR3'
      RETURN
      ENTRY REDUCE
      WRITE (6,900) 'REDUCE'
      RETURN
      ENTRY SGEN
      WRITE (6,900) 'SGEN'
      RETURN
      ENTRY SOFI
      WRITE (6,900) 'SOFI'
      RETURN
      ENTRY SOFO
      WRITE (6,900) 'SOFO'
      RETURN
      ENTRY SOFUT
      WRITE (6,900) 'SOFUT'
      RETURN
      ENTRY SUBPH1
      WRITE (6,900) 'SUBPH1'
      RETURN
      ENTRY PLTMRG
      WRITE (6,900) 'PLTMRG'
      RETURN
      ENTRY COPY
      WRITE (6,900) 'COPY'
      RETURN
      ENTRY SWITCH
      WRITE (6,900) 'SWITCH'
      RETURN
      ENTRY MPY3
      WRITE (6,900) 'MPY3'
      RETURN
      ENTRY DDCMPS
      WRITE (6,900) 'DDCMPS'
      RETURN
      ENTRY LODAPP
      WRITE (6,900) 'LODAPP'
      RETURN
      ENTRY GPSTGN
      WRITE (6,900) 'GPSTGN'
      RETURN
      ENTRY EQMCK
      WRITE (6,900) 'EQMCK'
      RETURN
      ENTRY ADR
      WRITE (6,900) 'ADR'
      RETURN
      ENTRY FRRD2
      WRITE (6,900) 'FRRD2'
      RETURN
      ENTRY GUST
      WRITE (6,900) 'GUST'
      RETURN
      ENTRY IFT
      WRITE (6,900) 'IFT'
      RETURN
      ENTRY LAMX
      WRITE (6,900) 'LAMX'
      RETURN
      ENTRY EMA
      WRITE (6,900) 'EMA'
      RETURN
      ENTRY ANISOP
      WRITE (6,900) 'ANISOP'
      RETURN
      ENTRY GENCOS
      WRITE (6,900) 'GENCOS'
      RETURN
      ENTRY DDAMAT
      WRITE (6,900) 'DDAMAT'
      RETURN
      ENTRY DDAMPG
      WRITE (6,900) 'DDAMPG'
      RETURN
      ENTRY NRLSUM
      WRITE (6,900) 'NRLSUM'
      RETURN
      ENTRY GENPAR
      WRITE (6,900) 'GENPAR'
      RETURN
      ENTRY CASEGE
      WRITE (6,900) 'CASEGE'
      RETURN
      ENTRY DESVEL
      WRITE (6,900) 'DESVEL'
      RETURN
      ENTRY PROLAT
      WRITE (6,900) 'PROLAT'
      RETURN
      ENTRY MAGBDY
      WRITE (6,900) 'MAGBDY'
      RETURN
      ENTRY COMUGV
      WRITE (6,900) 'COMUGV'
      RETURN
      ENTRY FLBMG
      WRITE (6,900) 'FLBMG'
      RETURN
      ENTRY GFSMA
      WRITE (6,900) 'GFSMA'
      RETURN
      ENTRY TRAIL
      WRITE (6,900) 'TRAIL'
      RETURN
      ENTRY SCAN
      WRITE (6,900) 'SCAN'
      RETURN
      ENTRY PTHBDY
      WRITE (6,900) 'PTHBDY'
      RETURN
      ENTRY VARIAN
      WRITE (6,900) 'VARIAN'
      RETURN
      ENTRY FVRST1
      WRITE (6,900) 'FVRST1'
      RETURN
      ENTRY FVRST2
      WRITE (6,900) 'FVRST2'
      RETURN
      ENTRY ALG
      WRITE (6,900) 'ALG'
      RETURN
      ENTRY APDB
      WRITE (6,900) 'APDB'
      RETURN
      ENTRY PROMPT
      WRITE (6,900) 'PROMPT'
      RETURN
      ENTRY OLPLOT
      WRITE (6,900) 'OLPLOT'
      RETURN
      ENTRY INPTT5
      WRITE (6,900) 'INPTT5'
      RETURN
      ENTRY OUTPT5
      WRITE (6,900) 'OUTPT5'
      RETURN
      ENTRY QPARMD
      WRITE (6,900) 'QPARMD'
      RETURN
      ENTRY GINOFL
      WRITE (6,900) 'GINOFL'
      RETURN
      ENTRY DBASE
      WRITE (6,900) 'DBASE'
      RETURN
      ENTRY NORMAL
      WRITE (6,900) 'NORMAL'
      RETURN
  900 FORMAT ('DISP ',A8)
      END
