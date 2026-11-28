      PROGRAM MESAGEDR
C
C     FIXED-INPUT UNIT DRIVER FOR MESAGE
C     PRINTS ONLY DETERMINISTIC FIXED-FORMAT TEXT
C
C     MESAGE QUEUES A MESSAGE AND, FOR A FATAL ONE, MAY PRINT A
C     SYSTEM-ERROR TRACEBACK BEFORE HANDING OFF TO MSGWRT/PEXIT.  ITS
C     EXTERNAL DEPENDENCIES ARE REPLACED BY DETERMINISTIC STUBS:
C       SSWTCH - RETURNS A FIXED DIAG 1 VALUE FROM /DIAG1/
C       MSGWRT - PRINTS A FIXED MARKER
C       PEXIT  - PRINTS A FIXED MARKER (DOES NOT TERMINATE)
C       ERRTRC - PRINTS A FIXED MARKER
C
      IMPLICIT INTEGER (A-Z)
      INTEGER         MSG(4,8), NAME(2), NOUT, LINKNO, IBUF, DUM(19)
      INTEGER         NO, PARM, K, I, J
      COMMON /SYSTEM/ IBUF,NOUT,DUM,LINKNO
      COMMON /MACHIN/ MACH
      COMMON /MSGX  / N,M,MSG
      COMMON /DIAG1 / JDIAG
C
      DO 400 K = 1, 20
C
C       FIXED BASE STATE
C
        NOUT   = 6
        LINKNO = 0
        MACH   = 5
        JDIAG  = 0
        N      = 0
        M      = 8
        DO 10 I = 1, 8
          MSG(1,I) = 0
          MSG(2,I) = 0
          MSG(3,I) = 0
          MSG(4,I) = 0
   10   CONTINUE
        NAME(1) = 4HABCD
        NAME(2) = 4HEFGH
        NO      = 1
        PARM    = 0
C
C       PER-CASE INPUTS
C
        IF (K .EQ.  1) THEN
          NO   = 5
          PARM = 7
        ELSE IF (K .EQ.  2) THEN
          N    = 8
          NO   = 5
          PARM = 7
        ELSE IF (K .EQ.  3) THEN
          NO   = -5
          PARM = 7
        ELSE IF (K .EQ.  4) THEN
          NO     = -5
          PARM   = 7
          JDIAG  = 1
          LINKNO = 4HNS01
        ELSE IF (K .EQ.  5) THEN
          NO    = -8
          PARM  = 7
          JDIAG = 1
        ELSE IF (K .EQ.  6) THEN
          NO    = -30
          PARM  = 142
          JDIAG = 1
        ELSE IF (K .EQ.  7) THEN
          NO    = -30
          PARM  = 234
          JDIAG = 1
        ELSE IF (K .EQ.  8) THEN
          NO    = -30
          PARM  = 999
          JDIAG = 1
        ELSE IF (K .EQ.  9) THEN
          NO    = -45
          PARM  = 7
          JDIAG = 1
        ELSE IF (K .EQ. 10) THEN
          NO    = -5
          PARM  = 7
          JDIAG = 1
          MACH  = 4
        ELSE IF (K .EQ. 11) THEN
          NO    = -30
          PARM  = 289
          JDIAG = 1
        ELSE IF (K .EQ. 12) THEN
          NO    = -30
          PARM  = 296
          JDIAG = 1
        ELSE IF (K .EQ. 13) THEN
          NO    = -30
          PARM  = 253
          JDIAG = 1
        ELSE IF (K .EQ. 14) THEN
          NO    = -30
          PARM  = 365
          JDIAG = 1
        ELSE IF (K .EQ. 15) THEN
          NO    = -30
          PARM  = 228
          JDIAG = 1
        ELSE IF (K .EQ. 16) THEN
          NO    = -119
          PARM  = 7
          JDIAG = 1
        ELSE IF (K .EQ. 17) THEN
          NO    = -50
          PARM  = 7
          JDIAG = 1
        ELSE IF (K .EQ. 18) THEN
C         THREE QUEUED MESSAGES, THEN A FATAL 30/999 TRACEBACK
          N        = 3
          MSG(1,1) = -1
          MSG(2,1) = 101
          MSG(1,2) = -30
          MSG(2,2) = 30
          MSG(1,3) = -2
          MSG(2,3) = 250
          NO       = -30
          PARM     = 999
          JDIAG    = 1
        ELSE IF (K .EQ. 19) THEN
C         QUEUED MESSAGE WITH A GINO UNIT IN 100..400
          N        = 2
          MSG(1,1) = -3
          MSG(2,1) = 200
          MSG(1,2) = -4
          MSG(2,2) = 99
          NO       = -30
          PARM     = 999
          JDIAG    = 1
        ELSE
C         QUEUED 30 WHOSE PARM IS 30: THE I.NE.30 TEST SEES THE PARM
          N        = 2
          MSG(1,1) = -30
          MSG(2,1) = 30
          MSG(1,2) = -7
          MSG(2,2) = 300
          NO       = -30
          PARM     = 999
          JDIAG    = 1
        END IF
C
        WRITE (6,900) K
        CALL MESAGE (NO,PARM,NAME)
        WRITE (6,910) K, N, M, MSG(1,1), MSG(2,1), MSG(3,1), MSG(4,1)
  400 CONTINUE
      STOP
C
  900 FORMAT ('--- CASE ',I2,' BEGIN ---')
  910 FORMAT ('--- CASE ',I2,' END N=',I2,' M=',I2,' MSG=',4I12)
      END
C
      SUBROUTINE SSWTCH (I,J)
C     DETERMINISTIC STAND-IN: DIAG 1 COMES FROM /DIAG1/.
      INTEGER I, J, JDIAG
      COMMON /DIAG1 / JDIAG
      J = JDIAG
      RETURN
      END
C
      SUBROUTINE MSGWRT
C     DETERMINISTIC STAND-IN: PROVES THE HANDOFF WAS TAKEN.
      WRITE (6,900)
  900 FORMAT ('MSGWRT CALLED')
      RETURN
      END
C
      SUBROUTINE PEXIT
C     DETERMINISTIC STAND-IN: PROVES THE HANDOFF WAS TAKEN.
      WRITE (6,900)
  900 FORMAT ('PEXIT CALLED')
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
