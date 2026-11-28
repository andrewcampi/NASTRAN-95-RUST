      PROGRAM SSWTCHDR
C     Fixed-input driver for SSWTCH / PRESSW.  Prints deterministic,
C     fixed-format text only (no dates, timing, memory, or uninitialized
C     values).
C
C     SSWTCH (NBIT,L) sets L = 1 if sense switch bit NBIT is on, else 0.
C     PRESSW (NBIT,L) is the ENTRY point that sets up the diagnostic bits
C     for a link.  Both share the same local storage, so IRET persists
C     between calls; the driver therefore starts with PRESSW(RENTER),
C     which sets IRET = 0 and returns, so every later call is deterministic.
C
C     LSHIFT, RSHIFT and ANDF are machine bit routines in the oracle.  The
C     driver supplies them with ISHFT/IAND, which is what the pinned
C     baseline's machine layer does.
C
C     After every call the driver prints L and the three SWITCH words, so
C     the golden proves both the returned bit and the state transition.
      INTEGER       SWITCH(3), XSYS(78)
      COMMON / SYSTEM / XSYS, SWITCH
      INTEGER       LXLINK, MAXLNK
      COMMON / XLINK  / LXLINK, MAXLNK
      INTEGER       DUMMY(3), NS(23)
      COMMON / SEM    / DUMMY, NS
      EXTERNAL SSWTCH, PRESSW
      INTEGER       L, K, I, NBIT
      INTEGER       RENTER
      DATA          RENTER / 4HREEN /
C
C     FIXED INITIAL STATE
C
      MAXLNK = 8
      LXLINK = 0
      DO 5 I = 1, 3
        SWITCH(I) = 0
    5 CONTINUE
      DO 6 I = 1, 3
        DUMMY(I) = 0
    6 CONTINUE
      DO 7 I = 1, 23
        NS(I) = 0
    7 CONTINUE
C
C     NS(1..8) ARE THE LINK NAMES SEARCHED BY THE DO 20 LOOP; NS(16..23)
C     ARE THE SPECIAL-CASE NAMES.  DISTINCT VALUES SO A MATCH IS UNAMBIGUOUS.
C
      NS( 1) = 1001
      NS( 2) = 1002
      NS( 3) = 1003
      NS( 4) = 1004
      NS( 5) = 1005
      NS( 6) = 1006
      NS( 7) = 1007
      NS( 8) = 1008
      NS(16) = 2016
      NS(17) = 2017
      NS(18) = 2018
      NS(19) = 2019
      NS(20) = 2020
      NS(21) = 2021
      NS(22) = 2022
      NS(23) = 2023
C
C     STEP 1: PRESSW(RENTER) INITIALISES IRET = 0 AND RETURNS.
C
      L = -7
      CALL PRESSW ( RENTER, L )
      CALL SHOW ( 1, L )
C
C     STEP 2: SSWTCH(1) WITH SWITCH(1) BIT 0 SET -> L = 1
C
      SWITCH(1) = 1
      L = -7
      CALL SSWTCH ( 1, L )
      CALL SHOW ( 2, L )
C
C     STEP 3: SSWTCH(1) WITH SWITCH(1) BIT 0 CLEAR -> L = 0
C
      SWITCH(1) = 0
      L = -7
      CALL SSWTCH ( 1, L )
      CALL SHOW ( 3, L )
C
C     STEP 4: SSWTCH(31) READS SWITCH(1) BIT 30
C
      SWITCH(1) = 1073741824
      L = -7
      CALL SSWTCH ( 31, L )
      CALL SHOW ( 4, L )
C
C     STEP 5: SSWTCH(32) -> NBIT2 = 1, READS SWITCH(2) BIT 0
C
      SWITCH(2) = 1
      L = -7
      CALL SSWTCH ( 32, L )
      CALL SHOW ( 5, L )
C
C     STEP 6: SSWTCH(63) -> NBIT2 = 32, READS SWITCH(2) BIT 31
C
      SWITCH(2) = ISHFT ( 1, 31 )
      L = -7
      CALL SSWTCH ( 63, L )
      CALL SHOW ( 6, L )
C
C     STEP 7: PRESSW WITH SWITCH(3)+SWITCH(2) = 0 SETS IRET = 1
C
      SWITCH(2) = 0
      SWITCH(3) = 0
      L = -7
      CALL PRESSW ( 1001, L )
      CALL SHOW ( 7, L )
C
C     STEP 8: SSWTCH(1) NOW RETURNS 0 IMMEDIATELY BECAUSE IRET = 1,
C     EVEN THOUGH SWITCH(1) BIT 0 IS SET.
C
      SWITCH(1) = 1
      L = -7
      CALL SSWTCH ( 1, L )
      CALL SHOW ( 8, L )
C
C     STEP 9: PRESSW(RENTER) RESETS IRET = 0.
C
      L = -7
      CALL PRESSW ( RENTER, L )
      CALL SHOW ( 9, L )
C
C     STEP 10: PRESSW(NS(1)) WITH SWITCH(2) BIT 24 SET -> IRET STAYS 0,
C     SO SWITCH(1) IS OVERWRITTEN WITH SWITCH(3).
C
      SWITCH(2) = 16777216
      SWITCH(3) = 55
      SWITCH(1) = 0
      L = -7
      CALL PRESSW ( 1001, L )
      CALL SHOW ( 10, L )
C
C     STEP 11: PRESSW(NS(1)) WITH SWITCH(2) BIT 24 CLEAR -> IRET = 1,
C     SO SWITCH(1) IS LEFT ALONE.
C
      SWITCH(2) = 33554432
      SWITCH(3) = 66
      SWITCH(1) = 0
      L = -7
      CALL PRESSW ( 1001, L )
      CALL SHOW ( 11, L )
C
C     STEP 12: PRESSW(NS(16)) TAKES THE SPECIAL CASE I = 5, SO
C     NBIT2 = 5 + 31 - 8 = 28 AND SWITCH(2) BIT 28 DECIDES.
C
      SWITCH(2) = 268435456
      SWITCH(3) = 77
      SWITCH(1) = 0
      L = -7
      CALL PRESSW ( 2016, L )
      CALL SHOW ( 12, L )
C
C     STEP 13: PRESSW WITH A NAME THAT MATCHES NOTHING GOES TO LABEL 40
C     WITH IRET STILL 0, SO SWITCH(1) IS OVERWRITTEN WITH SWITCH(3).
C
      SWITCH(2) = 16777216
      SWITCH(3) = 88
      SWITCH(1) = 0
      L = -7
      CALL PRESSW ( 9999, L )
      CALL SHOW ( 13, L )
C
      STOP
      END
C
      SUBROUTINE SHOW ( K, L )
      INTEGER       SWITCH(3), XSYS(78)
      COMMON / SYSTEM / XSYS, SWITCH
      INTEGER       K, L
      WRITE (6,900) K, L, SWITCH(1), SWITCH(2), SWITCH(3)
  900 FORMAT ('STEP ',I2,' L=',I2,' SWITCH=',3I12)
      RETURN
      END
C
      INTEGER FUNCTION LSHIFT ( I, N )
C     Logical left shift, as the pinned baseline's machine layer does it.
      INTEGER I, N
      LSHIFT = ISHFT ( I, N )
      RETURN
      END
C
      INTEGER FUNCTION RSHIFT ( I, N )
C     Logical right shift.
      INTEGER I, N
      RSHIFT = ISHFT ( I, -N )
      RETURN
      END
C
      INTEGER FUNCTION ANDF ( I, J )
C     Bitwise AND.
      INTEGER I, J
      ANDF = IAND ( I, J )
      RETURN
      END
