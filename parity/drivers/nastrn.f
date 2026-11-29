C     Fixed-input driver for NASTRN ( mds/nastrn.f ).  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     NASTRN ( mds/nastrn.f ) is the NASTRAN main program, not a subroutine:
C
C       PROGRAM NASTRN
C       CHARACTER*80    VALUE
C       CHARACTER*5     TMP
C       INTEGER         SPERLK
C       REAL            SYSTM(94)
C       COMMON / LSTADD / LASTAD
C       COMMON / SYSTEM / ISYSTM(94),SPERLK
C       COMMON / SOFDSN / SDSN(10)
C       COMMON / LOGOUT / LOUT
C       COMMON / RESDIC / IRDICT, IROPEN
C       COMMON / ZZZZZZ / IZ(14000000)
C       COMMON / DBM    / IDBBAS, ... LENOPC
C       INCLUDE 'NASNAMES.COM'
C       ...
C       CALL XSEM00
C       STOP
C       END
C
C     To exercise it from a driver the reference text is compiled with the
C     C preprocessor renaming the two program-unit keywords, so the same
C     source text becomes a callable subroutine:
C
C       -cpp -DPROGRAM=SUBROUTINE -DSTOP=RETURN
C
C     Nothing in the reference corpus is edited; the rename happens on the
C     command line.  The driver itself therefore contains no PROGRAM or STOP
C     statement: it is an implicit main program that falls off its END.
C
C     The routines NASTRN calls out to are separate modules and are not part
C     of this ticket, so each is stubbed below as its own program unit:
C
C       BTSTRP, DBMINT, XSEM00   - no arguments, recorded in the call trace
C       SECOND ( SYSTM(18) )     - fixed CPU time 12.5
C       WALTIM ( ISYSTM(32) )    - fixed wall clock 3600
C       MESAGE ( -61, 0, 0 )     - recorded, returns (does not terminate)
C       LOCFX  ( IZ(I) )         - identity, so the golden shows exactly
C                                  which open-core word was addressed
C       GETENV ( NAME, VALUE )   - fixed environment table, see below
C
C     SECOND and GETENV are GNU Fortran extension intrinsics, so a plain
C     -std=legacy build would bind the calls to libgfortran and the stubs
C     would never run (SECOND would return a real CPU time and GETENV the
C     real environment, neither of which is deterministic).  Building the
C     reference with -std=f95 disables those extensions, which turns both
C     calls into ordinary externals that the stubs below satisfy.  The
C     reference source itself needs no change for that: it is standard
C     Fortran 77 apart from the two extension intrinsics.
C
C     The fixed environment table the GETENV stub serves:
C
C       DBMEM=1000 OCMEM=500|14000001 RFDIR=/tmp/rf DIRCTY=/tmp/scratch
C       LOGNM=/dev/null OPTPNM=none NPTPNM=none
C       FTN11..FTN21=none PLTNM=none DICTNM=none PUNCHNM=none
C       SOF1..SOF10=sof1..sof10
C
C     Two cases are run in one process, selected by the case counter the
C     GETENV stub reads from COMMON /DRVCAS/:
C
C       CASE 1  OCMEM = 500, so the open core fits and the MESAGE branch is
C               not taken.  IDBLEN is non-zero, so it is rewritten to
C               LENOPC - IOCMEM and IDBADR is set from IZ(IOCMEM+1).
C       CASE 2  OCMEM = 14000001, one word past LENOPC, so the
C               LARGEST VALUE FOR OPEN CORE ALLOWED IS message and
C               MESAGE ( -61, 0, 0 ) are reached.  IDBLEN is rewritten to
C               LENOPC - IOCMEM = -1, which is still non-zero, so IDBADR is
C               set from IZ(IOCMEM+1).
C
C     IZ is declared ten words longer here than in the reference so that the
C     CASE 2 address IZ(14000002) stays inside the block; the linker gives
C     the common block the larger of the two sizes.
C
C     DSNAMES is declared with a trailing guard word.  The reference loop
C     writes DSNAMES(1..90) into COMMON /DSNAME/ DSNAMES(89), so the 90th
C     write runs one word past the end of the block.  The guard makes that
C     overflow deterministic and visible in the golden instead of letting it
C     land in whatever the linker put next.
C
C     Build (from the repository root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=f95 \
C         -ffixed-line-length-none -cpp -DPROGRAM=SUBROUTINE -DSTOP=RETURN \
C         -I vendor/nastran95/mds -o /tmp/nastrn_drv parity/drivers/nastrn.f \
C         vendor/nastran95/mds/nastrn.f
C
C     Run:
C       /tmp/nastrn_drv > parity/golden/nastrn.txt
C
      COMMON / DOSNAM / DIRTRY, RFDIR, INPUT, OUTPUT, LOG , PUNCH
     &,                 PLOT,   NPTP , DIC  , OPTP  , RDIC, IN12, OUT11
     &,                 INP1,   INP2
      CHARACTER * 72    DIRTRY, RFDIR, INPUT, OUTPUT, LOG , PUNCH
      CHARACTER * 72    PLOT  , NPTP , DIC  , OPTP  , RDIC, IN12, OUT11
      CHARACTER * 72    INP1,   INP2
      COMMON /DSNAME/ DSNAMES(89), DSGUARD(20)
      CHARACTER*80 DSNAMES
      INTEGER SPERLK
      COMMON / SYSTEM / ISYSTM(94),SPERLK
      REAL SYSTM(94)
      EQUIVALENCE ( ISYSTM, SYSTM )
      COMMON / LSTADD / LASTAD
      COMMON / SOFDSN / SDSN(10)
      CHARACTER*80 SDSN
      COMMON / LOGOUT / LOUT
      COMMON / RESDIC / IRDICT, IROPEN
      COMMON / ZZZZZZ / IZ(14000010)
      COMMON / DBM    / IDBBAS, IDBFRE, IDBDIR, INDBAS, INDCLR, INDCBP
     &,                 NBLOCK, LENALC, IOCODE, IFILEX, NAME,   MAXALC
     &,                 MAXBLK, MAXDSK, IDBLEN, IDBADR, IBASBF, INDDIR
     &,                 NUMOPN, NUMCLS, NUMWRI, NUMREA, LENOPC
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      INTEGER KCASE
      COMMON / DRVCAS / KCASE
      INTEGER I, K
C
C     Two cases, one NASTRN call each.  The open core words NASTRN
C     addresses are seeded with sentinels that identify them.
C
      DO 100 KCASE = 1, 2
         NTRACE = 0
         NLOC   = 0
         DO 5 I = 1, 20
            TRACE(I)  = 0
            LOCARG(I) = 0
    5    CONTINUE
         IF ( KCASE .EQ. 1 ) THEN
            IZ(500)      = 111
            IZ(501)      = 222
         ELSE
            IZ(14000001) = 333
            IZ(14000002) = 444
         END IF
         CALL NASTRN
C
C        The /DBM/ and /SYSTEM/ words NASTRN is responsible for.
C
         WRITE(6,900) KCASE, IDBLEN, LENOPC, LASTAD, IDBADR, LOUT,
     &                IRDICT, SPERLK, ISYSTM(11), SYSTM(18),
     &                ISYSTM(32)
  900    FORMAT('CASE ',I1,1X,'IDBLEN',I12,1X,'LENOPC',I12,1X,'LASTAD',
     &           I12,1X,'IDBADR',I12,1X,'LOUT',I3,1X,'IRDICT',I3,1X,
     &           'SPERLK',I3,1X,'ISYSTM11',I3,1X,'SYSTM18',ES16.8,1X,
     &           'ISYSTM32',I12)
C
C        The dataset names: the ones NASTRN overwrites from the
C        environment, the untouched scratch names around them, and the
C        90th scratch name that overflows into the guard word.
C
         DO 20 I = 1, 22
            WRITE(6,901) I, DSNAMES(I)
   20    CONTINUE
         WRITE(6,901) 89, DSNAMES(89)
         WRITE(6,901) 90, DSNAMES(90)
  901    FORMAT('DSNAME ',I2,1X,A80)
C
C        The /SOFDSN/ names.
C
         DO 30 I = 1, 10
            WRITE(6,902) I, SDSN(I)
   30    CONTINUE
  902    FORMAT('SOFDSN ',I2,1X,A80)
C
C        The call trace and the LOCFX arguments, in call order.
C
         WRITE(6,903) NTRACE, ( TRACE(K), K = 1, NTRACE )
  903    FORMAT('TRACE ',I2,20(1X,I2))
         WRITE(6,904) NLOC, ( LOCARG(K), K = 1, NLOC )
  904    FORMAT('LOCFX ',I2,20(1X,I12))
  100 CONTINUE
      END
C
      SUBROUTINE BTSTRP
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      NTRACE = NTRACE + 1
      TRACE(NTRACE) = 1
      RETURN
      END
C
      SUBROUTINE DBMINT
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      NTRACE = NTRACE + 1
      TRACE(NTRACE) = 2
      RETURN
      END
C
      SUBROUTINE XSEM00
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      NTRACE = NTRACE + 1
      TRACE(NTRACE) = 3
      RETURN
      END
C
      SUBROUTINE SECOND ( X )
C     Fixed CPU time standing in for the machine dependent clock.
      REAL X
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      NTRACE = NTRACE + 1
      TRACE(NTRACE) = 4
      X = 12.5
      RETURN
      END
C
      SUBROUTINE WALTIM ( W )
C     Fixed wall clock standing in for the machine dependent clock.
      INTEGER W
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      NTRACE = NTRACE + 1
      TRACE(NTRACE) = 5
      W = 3600
      RETURN
      END
C
      SUBROUTINE MESAGE ( NO, PARM, NAME )
C     Records the message and returns; the real MESAGE would terminate.
C     NASTRN calls MESAGE ( -61, 0, 0 ), so only NAME(1) is defined; the
C     second word of the dummy array is not printed.
      INTEGER NO, PARM, NAME(2)
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      NTRACE = NTRACE + 1
      TRACE(NTRACE) = 6
      WRITE(6,905) NO, PARM, NAME(1)
  905 FORMAT('MESAGE ',I4,1X,I4,1X,I12)
      RETURN
      END
C
      FUNCTION LOCFX ( I )
C     Identity, so the golden shows exactly which word was addressed.
      INTEGER I
      INTEGER NTRACE, TRACE(20), NLOC, LOCARG(20)
      COMMON / DRVTRC / TRACE, NTRACE, LOCARG, NLOC
      NLOC = NLOC + 1
      LOCARG(NLOC) = I
      LOCFX = I
      RETURN
      END
C
      SUBROUTINE GETENV ( NAME, VALUE )
C     Fixed environment table standing in for the gfortran GETENV
C     intrinsic.  A name that is not in the table leaves VALUE untouched,
C     which is what the intrinsic does for an unset variable.
      CHARACTER*(*) NAME, VALUE
      INTEGER NENV
      PARAMETER ( NENV = 30 )
      CHARACTER*80 EKEY(NENV), EVAL(NENV)
      INTEGER KCASE, I
      COMMON / DRVCAS / KCASE
      DATA EKEY /
     & 'DBMEM', 'RFDIR', 'DIRCTY', 'LOGNM', 'OPTPNM', 'NPTPNM',
     & 'FTN11', 'FTN12', 'FTN13', 'FTN14', 'FTN15', 'FTN16',
     & 'FTN17', 'FTN18', 'FTN19', 'FTN20', 'FTN21',
     & 'PLTNM', 'DICTNM', 'PUNCHNM',
     & 'SOF1', 'SOF2', 'SOF3', 'SOF4', 'SOF5',
     & 'SOF6', 'SOF7', 'SOF8', 'SOF9', 'SOF10' /
      DATA EVAL /
     & '1000', '/tmp/rf', '/tmp/scratch', '/dev/null', 'none', 'none',
     & 'none', 'none', 'none', 'none', 'none', 'none',
     & 'none', 'none', 'none', 'none', 'none',
     & 'none', 'none', 'none',
     & 'sof1', 'sof2', 'sof3', 'sof4', 'sof5',
     & 'sof6', 'sof7', 'sof8', 'sof9', 'sof10' /
C
C     OCMEM is the one name the two cases disagree on.
C
      IF ( NAME .EQ. 'OCMEM' ) THEN
         IF ( KCASE .EQ. 1 ) THEN
            VALUE = '500'
         ELSE
            VALUE = '14000001'
         END IF
         RETURN
      END IF
      DO 10 I = 1, NENV
         IF ( NAME .EQ. EKEY(I) ) THEN
            VALUE = EVAL(I)
            RETURN
         END IF
   10 CONTINUE
      RETURN
      END
