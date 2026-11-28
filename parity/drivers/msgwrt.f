      PROGRAM MSGWRTDR
C
C     FIXED-INPUT UNIT DRIVER FOR MSGWRT
C     PRINTS ONLY DETERMINISTIC FIXED-FORMAT TEXT
C
C     MSGWRT WALKS COMMON /MSGX/ AND PRINTS EACH QUEUED MESSAGE.  ITS
C     EXTERNAL DEPENDENCIES ARE REPLACED BY DETERMINISTIC STUBS SO THAT
C     THE GOLDEN CONTAINS NO PAGE HEADERS, DATES OR TIMING:
C       PAGE2  - PRINTS A FIXED MARKER (PAGING IS A SEPARATE MODULE)
C       FNAME  - RETURNS NAME(1)=4HABCD, NAME(2)=4HNAME
C       MSGUNI - PRINTS A FIXED MARKER
C       USRMSG - PRINTS A FIXED MARKER
C       ERRTRC - PRINTS A FIXED MARKER
C
C     SEVERAL FORMATS EDIT P1/P2 WITH AN A4/A2 DESCRIPTOR (A FORTRAN TYPE
C     MISMATCH IN THE ORIGINAL).  THOSE CASES ARE DRIVEN WITH 4-CHARACTER
C     HOLLERITH OPERANDS SO THE GOLDEN STAYS PRINTABLE ASCII.
C
C     XMSG IS THE REAL OVERLAY OF THE INTEGER MSG ARRAY (EQUIVALENCE IN
C     THE ORACLE), SO THE E-FORMAT MESSAGES ARE DRIVEN WITH EXACT BINARY
C     VALUES THAT ROUND-TRIP THROUGH E14.7 / E15.7.
C
      IMPLICIT INTEGER (A-Z)
      INTEGER         MSG(4,8), NAME(2), OUTTAP, MACH, SYSBUF
      REAL            XMSG(4,8)
      CHARACTER       UFM*23,UWM*25,UIM*29,SFM*25,SWM*27
      COMMON /XMSSG / UFM,UWM,UIM,SFM,SWM
      COMMON /MACHIN/ MACH
      COMMON /SYSTEM/ SYSBUF,OUTTAP
      COMMON /MSGX  / N,M,MSG
      EQUIVALENCE     (XMSG(1,1),MSG(1,1))
      INTEGER K, I
C
      DATA    UFM   / '0*** USER FATAL MESSAGE'        /
      DATA    UWM   / '0*** USER WARNING MESSAGE'      /
      DATA    UIM   / '0*** USER INFORMATION MESSAGE'  /
      DATA    SFM   / '0*** SYSTEM FATAL MESSAGE'      /
      DATA    SWM   / '0*** SYSTEM WARNING MESSAGE'    /
C
      DO 400 K = 1, 30
C
C       FIXED BASE STATE
C
        SYSBUF = 0
        OUTTAP = 6
        MACH   = 0
        N      = 1
        M      = 8
        DO 10 I = 1, 8
          MSG(1,I) = 0
          MSG(2,I) = 0
          MSG(3,I) = 0
          MSG(4,I) = 0
   10   CONTINUE
C
C       PER-CASE INPUTS
C
        IF (K .EQ.  1) THEN
          MSG(1,1) = 1
          MSG(2,1) = 101
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEF
        ELSE IF (K .EQ.  2) THEN
          MSG(1,1) = 2
          MSG(2,1) = 102
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
        ELSE IF (K .EQ.  3) THEN
          MSG(1,1) = 4
          MSG(2,1) = 104
        ELSE IF (K .EQ.  4) THEN
          MSG(1,1) = -7
          MSG(2,1) = 107
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
        ELSE IF (K .EQ.  5) THEN
          MACH     = 3
          MSG(1,1) = 8
          MSG(2,1) = 500
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
        ELSE IF (K .EQ.  6) THEN
          MSG(1,1) = 8
          MSG(2,1) = -500
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
        ELSE IF (K .EQ.  7) THEN
          MSG(1,1) = 17
        ELSE IF (K .EQ.  8) THEN
          MSG(1,1) = 17
          MSG(2,1) = 5
        ELSE IF (K .EQ.  9) THEN
          MSG(1,1) = 22
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
        ELSE IF (K .EQ. 10) THEN
          MSG(1,1) = 23
          MSG(2,1) = 9
          MSG(3,1) = 10
          MSG(4,1) = 11
        ELSE IF (K .EQ. 11) THEN
          MSG(1,1) = 30
          MSG(2,1) = 30
        ELSE IF (K .EQ. 12) THEN
          MSG(1,1) = 34
          XMSG(2,1) = 1.5
          XMSG(3,1) = -2.25
        ELSE IF (K .EQ. 13) THEN
          MSG(1,1) = 54
          MSG(2,1) = 12
          XMSG(3,1) = 3.5
        ELSE IF (K .EQ. 14) THEN
          MSG(1,1) = 58
          XMSG(2,1) = 0.125
          MSG(3,1) = 77
        ELSE IF (K .EQ. 15) THEN
          MSG(1,1) = 61
        ELSE IF (K .EQ. 16) THEN
          MSG(1,1) = 71
        ELSE IF (K .EQ. 17) THEN
          MSG(1,1) = 117
        ELSE IF (K .EQ. 18) THEN
          MSG(1,1) = 118
          MSG(2,1) = 1
          MSG(3,1) = 2
          MSG(4,1) = 3
        ELSE IF (K .EQ. 19) THEN
          MSG(1,1) = 0
        ELSE IF (K .EQ. 20) THEN
          MACH     = 3
          MSG(1,1) = 1200
        ELSE IF (K .EQ. 21) THEN
          N        = 2
          M        = 2
          MSG(1,1) = 1
          MSG(2,1) = 101
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
          MSG(1,2) = 2
          MSG(2,2) = 102
          MSG(3,2) = 4HIJKL
          MSG(4,2) = 4HMNPQ
        ELSE IF (K .EQ. 22) THEN
          MSG(1,1) = -1
          MSG(2,1) = 101
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEF
        ELSE IF (K .EQ. 23) THEN
          MSG(1,1) = 1
          MSG(2,1) = 101
          MSG(3,1) = 4H PAG
          MSG(4,1) = 4HEF
        ELSE IF (K .EQ. 24) THEN
          MSG(1,1) = 45
          MSG(2,1) = 123
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
        ELSE IF (K .EQ. 25) THEN
          MSG(1,1) = 52
          MSG(2,1) = 4HABCD
          MSG(3,1) = 123456789
          MSG(4,1) = 42
        ELSE IF (K .EQ. 26) THEN
          MSG(1,1) = 70
        ELSE IF (K .EQ. 27) THEN
          MSG(1,1) = 29
          MSG(2,1) = 1234
        ELSE IF (K .EQ. 28) THEN
          MSG(1,1) = 6
          MSG(2,1) = 678
          MSG(3,1) = 4HABCD
          MSG(4,1) = 4HEFGH
        ELSE IF (K .EQ. 29) THEN
          MSG(1,1) = 16
          MSG(2,1) = 4HABCD
          MSG(3,1) = 4HEFGH
          MSG(4,1) = 4HIJKL
        ELSE
          MSG(1,1) = 19
          MSG(2,1) = 4HABCD
          MSG(3,1) = 4HEFGH
          MSG(4,1) = 4HIJKL
        END IF
C
        WRITE (6,900) K
        CALL MSGWRT
        WRITE (6,910) K, N, M, MSG(1,1), MSG(2,1), MSG(3,1), MSG(4,1)
  400 CONTINUE
      STOP
C
  900 FORMAT ('--- CASE ',I2,' BEGIN ---')
  910 FORMAT ('--- CASE ',I2,' END N=',I2,' M=',I2,' MSG=',4I12)
      END
C
      SUBROUTINE PAGE2 (LINES)
C     DETERMINISTIC STAND-IN: PROVES THE PAGING HOOK WAS TAKEN.
      INTEGER LINES
      WRITE (6,900) LINES
  900 FORMAT ('PAGE2 CALLED LINES=',I4)
      RETURN
      END
C
      SUBROUTINE FNAME (FILE,NAME)
C     DETERMINISTIC STAND-IN: FIXED PRINTABLE DESCRIPTOR.
      INTEGER FILE, NAME(2)
      NAME(1) = 4HABCD
      NAME(2) = 4HNAME
      RETURN
      END
C
      SUBROUTINE MSGUNI (L)
C     DETERMINISTIC STAND-IN: PROVES THE MACH=3 GINO BRANCH WAS TAKEN.
      INTEGER L
      WRITE (6,900) L
  900 FORMAT ('MSGUNI CALLED L=',I6)
      RETURN
      END
C
      SUBROUTINE USRMSG (I)
C     DETERMINISTIC STAND-IN: PROVES MESSAGE 30 WAS DISPATCHED.
      INTEGER I
      WRITE (6,900) I
  900 FORMAT ('USRMSG CALLED I=',I4)
      RETURN
      END
C
      SUBROUTINE ERRTRC (NAME,L)
C     DETERMINISTIC STAND-IN: PROVES THE TRACEBACK HOOK WAS TAKEN.
      CHARACTER*8 NAME
      INTEGER L
      WRITE (6,900) NAME, L
  900 FORMAT ('ERRTRC CALLED NAME=',A8,' L=',I5)
      RETURN
      END
