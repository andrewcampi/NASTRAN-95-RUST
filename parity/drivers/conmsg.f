      PROGRAM CONMSGDR
C     Fixed-input driver for CONMSG.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     CONMSG (MESAGE, NWORDS, IDUMMY) writes one line of the job log,
C     preceded by a page header and a column header the first time.
C
C     NASTIM is a system routine, so the driver supplies a deterministic
C     stand-in: it returns a fixed wall clock and a CPU time taken from a
C     counter in COMMON /NAST/, so successive calls show a real increment.
C
C     The /SYSTEM/ words CONMSG reads are set through the same EQUIVALENCE
C     chain the oracle uses.  CPUSTR, CPUTIM and OLDCPU are implicitly typed
C     REAL words of /SYSTEM/, so each aliases exactly one INTEGER word.
      INTEGER       MESAGE(16)
      INTEGER       NWORDS, IDUMMY
      CHARACTER     CTIME*8, AHEAD*41, MCHNAM*11, MACHOS*7
      DIMENSION     ICRDAT(3)
      DIMENSION     IDATE(3), ITIME(3)
      COMMON /CHMACH/ MCHNAM, MACHOS
      COMMON /LOGOUT/ LOUT
      COMMON /SYSTEM/ ISYSTM(175)
      EQUIVALENCE (ISYSTM( 15), IDATE(1)),
     *            (ISYSTM( 18), CPUSTR),
     *            (ISYSTM( 42), ICRDAT),
     *            (ISYSTM( 75), CPUTIM),
     *            (ISYSTM(151), NLLOG ),
     *            (ISYSTM(152), LOGLIN),
     *            (ISYSTM(159), LOGPAG),
     *            (ISYSTM(160), OLDCPU)
      COMMON /NAST/ NCOUNT, NCPUTM
      EXTERNAL CONMSG
      INTEGER K, I
C
      DO 400 K = 1, 8
C
C       FIXED BASE STATE
C
        DO 10 I = 1, 175
          ISYSTM(I) = 0
   10   CONTINUE
        LOUT   = 6
        MCHNAM = 'IBM 3090   '
        MACHOS = 'NOS 2.1'
        IDATE(1) = 95
        IDATE(2) = 7
        IDATE(3) = 4
        ICRDAT(1) = 0
        ICRDAT(2) = 0
        ICRDAT(3) = 4H95
        CPUSTR = 0.0
        CPUTIM = 10.0
        OLDCPU = 0.0
        NLLOG  = 50
        LOGLIN = 0
        LOGPAG = 0
        NCOUNT = 0
        NCPUTM = 0
C
C       MESSAGE TEXT: 16 A4 WORDS, SO NWORDS UP TO 15 IS EXERCISED.
C
        MESAGE( 1) = 4HSTEP
        MESAGE( 2) = 4H 1 0
        MESAGE( 3) = 4H0 LO
        MESAGE( 4) = 4HAD 1
        MESAGE( 5) = 4H 2 0
        MESAGE( 6) = 4H0 LO
        MESAGE( 7) = 4HAD 2
        MESAGE( 8) = 4H 3 0
        MESAGE( 9) = 4H0 LO
        MESAGE(10) = 4HAD 3
        MESAGE(11) = 4H 4 0
        MESAGE(12) = 4H0 LO
        MESAGE(13) = 4HAD 4
        MESAGE(14) = 4H 5 0
        MESAGE(15) = 4H0 LO
        MESAGE(16) = 4HAD 5
C
        NWORDS = 4
        IDUMMY = 0
C
C       PER-CASE INPUTS
C
        IF (K .EQ. 1) THEN
C         FIRST LINE: HEADERS THEN THE MESSAGE
          LOGLIN = 0
        ELSE IF (K .EQ. 2) THEN
C         SUBSEQUENT LINE: NO HEADERS
          LOGLIN = 5
        ELSE IF (K .EQ. 3) THEN
C         A ONE-WORD DSMS MESSAGE IS SWALLOWED AFTER THE HEADERS
          LOGLIN = 0
          MESAGE(1) = 4HDSMS
          NWORDS = 1
        ELSE IF (K .EQ. 4) THEN
C         IDUMMY = 111111 -> IMODTM = 1, MODTIM RESET THEN SET
          LOGLIN = 5
          IDUMMY = 111111
        ELSE IF (K .EQ. 5) THEN
C         IDUMMY = 222222 -> IMODTM = 2, FORMAT 2110 WITH MODTIM
          LOGLIN = 5
          IDUMMY = 222222
        ELSE IF (K .EQ. 6) THEN
C         NWORDS ABOVE 15 IS CLAMPED TO 15
          LOGLIN = 5
          NWORDS = 20
        ELSE IF (K .EQ. 7) THEN
C         LOGLIN AT NLLOG IS NOT BELOW IT, SO THE HEADERS PRINT AGAIN
          LOGLIN = 50
        ELSE
C         A ONE-WORD WRTT MESSAGE IS SWALLOWED AFTER THE HEADERS
          LOGLIN = 0
          MESAGE(1) = 4HWRTT
          NWORDS = 1
        END IF
C
        WRITE (6,900) K
        CALL CONMSG ( MESAGE, NWORDS, IDUMMY )
        WRITE (6,910) K, LOGLIN, CPUTIM
  400 CONTINUE
      STOP
C
  900 FORMAT ('--- CASE ',I1,' BEGIN ---')
  910 FORMAT ('--- CASE ',I1,' END LOGLIN=',I4,' CPUTIM=',F10.3)
      END
C
      SUBROUTINE NASTIM ( IH, IM, IS, CPUTMM )
C     Deterministic stand-in: fixed wall clock 1:02:05 and a CPU time
C     that advances by 5.5 s on every call.
      INTEGER IH, IM, IS
      REAL    CPUTMM
      COMMON /NAST/ NCOUNT, NCPUTM
      IH = 1
      IM = 2
      IS = 5
      NCOUNT = NCOUNT + 1
      NCPUTM = NCPUTM + 1
      CPUTMM = 20.0 + 5.5 * NCPUTM
      RETURN
      END
