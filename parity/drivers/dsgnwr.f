      PROGRAM DSGNWRDR
C     Fixed-input driver for DSGNWR.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSGNWR ( mds/dsgnwr.f ) has no dummy arguments.  It walks the
C     MDSFCB chain to find the dataset that owns NBLOCK, allocating a new
C     dataset when the chain runs out, then writes the buffer and
C     advances the last-block counter.
C
C     DSMSG, DSCLOS, DSOPEN and DSWRIT are stubbed below as separate
C     program units so the linker resolves the external references from
C     dsgnwr.f to them.  Each stub appends to a call log, and DSWRIT
C     takes its ICCERR from a scripted queue so the driver can drive the
C     success and failure paths.
C
C     MDSFCB(3,J) packs the chain: the high half is the previous dataset
C     (MDSFCB(3,J)/MULQ2) and the low half the next one
C     (IAND(MDSFCB(3,J),MASKH2)).
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none -I vendor/nastran95/mds \
C         -o /tmp/dsgnwr_drv parity/drivers/dsgnwr.f \
C         vendor/nastran95/mds/dsgnwr.f
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INCLUDE 'GINOX.COM'
      INTEGER ISYBUF, IWR
      COMMON / SYSTEM / ISYBUF, IWR
      INTEGER I, J, K, N
      INTEGER NLOG, LOGK( 40 ), LOGV( 40 )
      INTEGER NICC, ICCQ( 8 )
      COMMON / DRVLOG / NLOG, LOGK, LOGV, NICC, ICCQ
      EXTERNAL DSGNWR
C
C     ---- fixed input ---------------------------------------------------
      IWR    = 6
      ISYBUF = 0
      MULQ2  = 2**16
      MASKH1 = 'FFFF0000'X
      MASKH2 = '0000FFFF'X
      MAXDSN = MAXFCB
      NBUFF  = 8
      INDBAS = 1
      IFILEX = 1
      NUMDEV = 2
      DEV( 1 ) = 'AA'
      DEV( 2 ) = 'BB'
C
C     ---- eight cases under test ----------------------------------------
      DO 200 K = 1, 8
C
C        RESET THE WHOLE STATE
C
         DO 5 I = 1, 700000
            IBASE( I ) = 0
    5    CONTINUE
         DO 6 I = 1, MAXFCB
            DO 7 J = 1, 17
               FCB( J,I ) = 0
    7       CONTINUE
            DO 8 J = 1, 3
               MDSFCB( J,I ) = 0
    8       CONTINUE
            MDSNAM( I ) = ' '
    6    CONTINUE
         DO 9 I = 1, 8
            ICCQ( I ) = 0
    9    CONTINUE
         NLOG = 0
         NICC = 0
         IOBLK = 0
C
C        IBASE(INDBAS) IS THE CBUFF WORD; SEED IT WITH A SENTINEL.
C
         IBASE( 1 ) = '11111111'X
C
C        ---- per-case setup -------------------------------------------
         IF ( K .EQ. 1 ) THEN
C           SIMPLE WRITE: NBLOCK INSIDE THE CURRENT DATASET, LASBLK < NBLOCK
            MDSFCB( 2,1 ) = 5
            FCB( 5,5 ) = 1
            FCB( 7,5 ) = 100
            FCB( 6,5 ) = 0
            NBLOCK = 3
         ELSE IF ( K .EQ. 2 ) THEN
C           LASBLK >= NBLOCK: THE COUNTER IS NOT ADVANCED
            MDSFCB( 2,1 ) = 5
            FCB( 5,5 ) = 1
            FCB( 7,5 ) = 100
            FCB( 6,5 ) = 10
            NBLOCK = 3
         ELSE IF ( K .EQ. 3 ) THEN
C           NBLOCK < ISTRB: FOLLOW THE PREVIOUS POINTER TO DATASET 6
            MDSFCB( 2,1 ) = 5
            MDSFCB( 3,5 ) = 6 * MULQ2
            FCB( 5,5 ) = 10
            FCB( 7,5 ) = 100
            FCB( 5,6 ) = 1
            FCB( 7,6 ) = 100
            FCB( 6,6 ) = 0
            NBLOCK = 3
         ELSE IF ( K .EQ. 4 ) THEN
C           NBLOCK > IALLOC+ISTRB-1 WITH A NEXT POINTER: FOLLOW IT
            MDSFCB( 2,1 ) = 5
            MDSFCB( 3,5 ) = 6
            FCB( 5,5 ) = 1
            FCB( 7,5 ) = 2
            FCB( 5,6 ) = 1
            FCB( 7,6 ) = 100
            FCB( 6,6 ) = 0
            NBLOCK = 5
         ELSE IF ( K .EQ. 5 ) THEN
C           NBLOCK > IALLOC+ISTRB-1 WITH NO NEXT POINTER: ALLOCATE
            MDSFCB( 2,1 ) = 5
            FCB( 5,5 ) = 1
            FCB( 7,5 ) = 2
            DO 10 I = 81, 89
               MDSFCB( 3,I ) = 1
   10       CONTINUE
            MDSFCB( 3,83 ) = 0
            FCB( 7,83 ) = 100
            NBLOCK = 5
         ELSE IF ( K .EQ. 6 ) THEN
C           WRITE FAILS WITH ICCER = 5 ON A LOW DATASET: MESSAGE 902
            MDSFCB( 2,1 ) = 5
            FCB( 5,5 ) = 1
            FCB( 7,5 ) = 100
            NBLOCK = 3
            ICCQ( 1 ) = 5
         ELSE IF ( K .EQ. 7 ) THEN
C           WRITE FAILS WITH ICCER = 28: NO MESSAGE 101, STILL 902
            MDSFCB( 2,1 ) = 5
            FCB( 5,5 ) = 1
            FCB( 7,5 ) = 100
            NBLOCK = 3
            ICCQ( 1 ) = 28
         ELSE
C           WRITE FAILS ON A HIGH DATASET: RESTART THE WALK
            MDSFCB( 2,1 ) = 30
            FCB( 5,30 ) = 1
            FCB( 7,30 ) = 100
            FCB( 6,30 ) = 0
            NBLOCK = 3
            ICCQ( 1 ) = 5
            ICCQ( 2 ) = 0
         END IF
C
C        ---- the call under test --------------------------------------
         CALL DSGNWR
C
C        ---- report ---------------------------------------------------
         WRITE(6,900) K, NBLOCK, IOBLK
         WRITE(6,901) MDSFCB( 2,1 ), FCB( 6,5 ), FCB( 6,6 ), FCB( 6,30 )
         WRITE(6,902) FCB( 5,83 ), FCB( 6,83 ), MDSFCB( 3,83 )
         WRITE(6,903) MDSFCB( 1,5 ), MDSFCB( 1,6 ), MDSFCB( 1,30 )
         WRITE(6,904) IBASE( 1 )
         WRITE(6,905) NLOG
         DO 20 I = 1, NLOG
            WRITE(6,906) LOGK( I ), LOGV( I )
   20    CONTINUE
  200 CONTINUE
      STOP
  900 FORMAT('CASE ',I1,' NBLOCK=',I4,' IOBLK=',I4)
  901 FORMAT('IDSN ',4I8)
  902 FORMAT('ALLOC',3I8)
  903 FORMAT('MDS1 ',3(1X,Z8.8))
  904 FORMAT('CBUF ',1X,Z8.8)
  905 FORMAT('NLOG ',I3)
  906 FORMAT('  LOG ',I3,I8)
      END
C
C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( IFLAG )
      INTEGER IFLAG
      INTEGER NLOG, LOGK( 40 ), LOGV( 40 )
      INTEGER NICC, ICCQ( 8 )
      COMMON / DRVLOG / NLOG, LOGK, LOGV, NICC, ICCQ
      NLOG = NLOG + 1
      LOGK( NLOG ) = 1
      LOGV( NLOG ) = IFLAG
      RETURN
      END
C
C     ---- stub for DSCLOS -----------------------------------------------
      SUBROUTINE DSCLOS ( IUNIT )
      INTEGER IUNIT
      INTEGER NLOG, LOGK( 40 ), LOGV( 40 )
      INTEGER NICC, ICCQ( 8 )
      COMMON / DRVLOG / NLOG, LOGK, LOGV, NICC, ICCQ
      NLOG = NLOG + 1
      LOGK( NLOG ) = 2
      LOGV( NLOG ) = IUNIT
      RETURN
      END
C
C     ---- stub for DSOPEN -----------------------------------------------
      SUBROUTINE DSOPEN ( DSNAME, IUNIT, IOP )
      CHARACTER*72 DSNAME
      INTEGER IUNIT, IOP
      INTEGER NLOG, LOGK( 40 ), LOGV( 40 )
      INTEGER NICC, ICCQ( 8 )
      COMMON / DRVLOG / NLOG, LOGK, LOGV, NICC, ICCQ
      NLOG = NLOG + 1
      LOGK( NLOG ) = 3
      LOGV( NLOG ) = IUNIT
      NLOG = NLOG + 1
      LOGK( NLOG ) = 4
      LOGV( NLOG ) = IOP
      RETURN
      END
C
C     ---- stub for DSWRIT -----------------------------------------------
C     ICCERR comes from the scripted queue; the log records the unit,
C     the record number and the first buffer word.
      SUBROUTINE DSWRIT ( IUNIT, BUFF, LEN, IREC, ICCERR )
      INTEGER LEN, IREC, ICCERR
      INTEGER BUFF( LEN )
      INTEGER IUNIT
      INTEGER NLOG, LOGK( 40 ), LOGV( 40 )
      INTEGER NICC, ICCQ( 8 )
      COMMON / DRVLOG / NLOG, LOGK, LOGV, NICC, ICCQ
      NLOG = NLOG + 1
      LOGK( NLOG ) = 5
      LOGV( NLOG ) = IUNIT
      NLOG = NLOG + 1
      LOGK( NLOG ) = 6
      LOGV( NLOG ) = IREC
      NLOG = NLOG + 1
      LOGK( NLOG ) = 7
      LOGV( NLOG ) = LEN
      NLOG = NLOG + 1
      LOGK( NLOG ) = 8
      LOGV( NLOG ) = BUFF( 1 )
      NICC = NICC + 1
      ICCERR = ICCQ( NICC )
      RETURN
      END
