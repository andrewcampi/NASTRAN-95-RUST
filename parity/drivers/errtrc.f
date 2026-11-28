      PROGRAM ERRTRCDR
C     Fixed-input driver for ERRTRC.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     ERRTRC ( NAME, IVAL ) is a diagnostic trace:
C
C       WRITE ( NOUT, * ) ' ERRTRC CALLED'
C       WRITE ( NOUT, * ) ' NAME=',NAME
C       WRITE ( NOUT, * ) ' IVAL=',IVAL
C
C     NOUT is taken from COMMON /SYSTEM/ and is set to 6 (stdout) here.
C     The cases exercise a short name, a name that exactly fills the
C     CHARACTER*(*) dummy, a longer name, and positive/negative/zero IVAL.
      CHARACTER *12 NAME12
      CHARACTER *4  NAME4
      CHARACTER *1  NAME1
      INTEGER       ISYSBF, NOUT, IVAL
      COMMON / SYSTEM / ISYSBF, NOUT
      EXTERNAL ERRTRC
C
      NOUT   = 6
      ISYSBF = 0
C
      NAME12 = 'ALPHA'
      IVAL   = 7
      CALL ERRTRC ( NAME12, IVAL )
C
      NAME4  = 'BETA'
      IVAL   = -3
      CALL ERRTRC ( NAME4, IVAL )
C
      NAME1  = 'Z'
      IVAL   = 0
      CALL ERRTRC ( NAME1, IVAL )
C
      NAME12 = 'GAMMA-DELTA'
      IVAL   = 123456
      CALL ERRTRC ( NAME12, IVAL )
C
      STOP
      END
