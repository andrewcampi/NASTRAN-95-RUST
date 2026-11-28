      PROGRAM PAGE2DR
C     Fixed-input driver for PAGE2 / PAGE3.  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     PAGE2 (LINES) is the master paging routine.  PAGE3 (LINES) is its
C     ENTRY point: it prints a 3-line header with no blank lines after it.
C
C     MESAGE is a system routine, so the driver supplies a deterministic
C     stand-in that prints a fixed marker.
C
C     CRDATE(3) is written into AHEAD with FORMAT (A2), i.e. the first two
C     stored characters of the INTEGER word.  The driver uses the realistic
C     A2 date word 4H95, so the two characters are '9' and '5'.
C
C     Every case resets the whole state to the same fixed base, so the
C     printed state after each call isolates that call's effect.
      IMPLICIT INTEGER (A-Z)
      INTEGER       TITLEX(18), NAME(2), FCHAR
      CHARACTER     MONTH(12)*3, AHEAD*30, MCHNAM*11, MACHOS*7
      COMMON /CHMACH/ MCHNAM, MACHOS
      COMMON /MACHIN/ MACH(4)
      COMMON /SYSTEM/ IBUF,NOUT,DUM6(6),SYM,ST,PAGE,LINE,TLINE,MAXLIN,
     1                DATE(3),DUM15(15),OFP,DUM8(8),CRDATE(3)
      COMMON /OUTPUT/ TITLE(32),SUBTIT(32),LABEL(32),HEAD1(32),
     1                HEAD2(32),HEAD3(32)
      EQUIVALENCE     (TITLEX(1),TITLE(1))
      CHARACTER*128   TITLEC, SUBTITC, LABELC, HEAD1C, HEAD2C, HEAD3C
      EQUIVALENCE     (TITLE(1),TITLEC),  (SUBTIT(1),SUBTITC),
     1                (LABEL(1),LABELC),  (HEAD1(1),HEAD1C),
     2                (HEAD2(1),HEAD2C),  (HEAD3(1),HEAD3C)
      EXTERNAL PAGE2, PAGE3
      INTEGER K, I
C
      DO 400 K = 1, 8
C
C       FIXED BASE STATE
C
        NOUT   = 6
        SYM    = 60
        ST     = 0
        PAGE   = 0
        LINE   = 0
        TLINE  = 0
        MAXLIN = 1000
        OFP    = 0
        DATE(1) = 7
        DATE(2) = 4
        DATE(3) = 95
        CRDATE(1) = 0
        CRDATE(2) = 0
        CRDATE(3) = 4H95
        DO 10 I = 1, 4
          MACH(I) = 0
   10   CONTINUE
        MCHNAM = 'IBM 3090   '
        MACHOS = 'NOS 2.1'
        TITLEC = 'TITLE WORD 01   TITLE WORD 02   TITLE WORD 03   TITLE WORD 04   TITLE WORD 05   TITLE WORD 06   TITLE WORD 07   TITLE WORD 08   '
        SUBTITC = 'SUBTITLE WORD 01SUBTITLE WORD 02SUBTITLE WORD 03SUBTITLE WORD 04SUBTITLE WORD 05SUBTITLE WORD 06SUBTITLE WORD 07SUBTITLE WORD 08'
        LABELC = 'LABEL WORD 01   LABEL WORD 02   LABEL WORD 03   LABEL WORD 04   LABEL WORD 05   LABEL WORD 06   LABEL WORD 07   LABEL WORD 08   '
        HEAD1C = 'HEAD1 WORD 01   HEAD1 WORD 02   HEAD1 WORD 03   HEAD1 WORD 04   HEAD1 WORD 05   HEAD1 WORD 06   HEAD1 WORD 07   HEAD1 WORD 08   '
        HEAD2C = 'HEAD2 WORD 01   HEAD2 WORD 02   HEAD2 WORD 03   HEAD2 WORD 04   HEAD2 WORD 05   HEAD2 WORD 06   HEAD2 WORD 07   HEAD2 WORD 08   '
        HEAD3C = 'HEAD3 WORD 01   HEAD3 WORD 02   HEAD3 WORD 03   HEAD3 WORD 04   HEAD3 WORD 05   HEAD3 WORD 06   HEAD3 WORD 07   HEAD3 WORD 08   '
C
C       PER-CASE INPUTS
C
        IF (K .EQ. 1) THEN
          LINE = 0
        ELSE IF (K .EQ. 2) THEN
          LINE = 0
        ELSE IF (K .EQ. 3) THEN
          LINE = 58
        ELSE IF (K .EQ. 4) THEN
          LINE = 58
        ELSE IF (K .EQ. 5) THEN
          LINE = 0
          OFP  = 1
        ELSE IF (K .EQ. 6) THEN
          LINE  = 58
          TLINE = 999
        ELSE IF (K .EQ. 7) THEN
          LINE = 58
        ELSE
          LINE = 58
        END IF
C
        WRITE (6,900) K
        IF (K .EQ. 1) THEN
          CALL PAGE2 ( 0 )
        ELSE IF (K .EQ. 2) THEN
          CALL PAGE2 ( 5 )
        ELSE IF (K .EQ. 3) THEN
          CALL PAGE2 ( 5 )
        ELSE IF (K .EQ. 4) THEN
          CALL PAGE2 ( -5 )
        ELSE IF (K .EQ. 5) THEN
          CALL PAGE2 ( 5 )
        ELSE IF (K .EQ. 6) THEN
          CALL PAGE2 ( 5 )
        ELSE IF (K .EQ. 7) THEN
          CALL PAGE3 ( 5 )
        ELSE
          CALL PAGE3 ( -5 )
        END IF
        WRITE (6,910) K, PAGE, LINE, TLINE, MAXLIN, OFP
  400 CONTINUE
      STOP
C
  900 FORMAT ('--- CASE ',I1,' BEGIN ---')
  910 FORMAT ('--- CASE ',I1,' END PAGE=',I4,' LINE=',I4,' TLINE=',I6,
     1        ' MAXLIN=',I6,' OFP=',I2)
      END
C
      SUBROUTINE MESAGE ( CODE, VALUE, NAME )
C     Deterministic stand-in: proves the MAXLIN-exceeded branch was taken.
      INTEGER CODE, VALUE, NAME(2)
      WRITE (6,900) CODE, VALUE, NAME(1), NAME(2)
  900 FORMAT ('MESAGE CALLED ',I4,I8,2I12)
      RETURN
      END
