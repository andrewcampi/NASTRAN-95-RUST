      PROGRAM DSRDMBDR
C     Fixed-input driver for DSRDMB.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSRDMB ( mds/dsrdmb.f ) copies NWORDS words out of the current
C     block into IDATA:
C
C         INTEGER           IDATA(2)
C         IRWORD = 0
C      10 LEN     = IAND( IBASE( INDCLR ) , MASKH2 )
C         IF ( LEN .EQ. 0 ) GO TO 40
C         IDIFF   = INDCBP - INDCLR
C         IWORDS  = LEN - IDIFF
C         IREQ    = IABS( NWORDS )
C         IF ( IREQ .GT. ( IWORDS+IRWORD ) ) GO TO 40
C         INUM    = IREQ - IRWORD
C         IF ( INUM .EQ. 0 ) GO TO 7000
C         IF ( NWORDS .LT. 0 ) GO TO 30
C         DO 20 K = 1, INUM
C         IDATA( IRWORD+K ) = IBASE( INDCBP+K )
C      20 CONTINUE
C      30 INDCBP = INDCBP + INUM
C         GO TO 7000
C      40 ID = IAND( IBASE( INDCLR+LEN+1 ), MASKQ2 )
C         IF ( LEN .EQ. 0 ) GO TO 65
C         IF ( NWORDS .LT. 0 ) GO TO 60
C         DO 50 K = 1, IWORDS
C         IDATA( IRWORD+K ) = IBASE( INDCBP+K )
C      50 CONTINUE
C      60 IRWORD = IRWORD + IWORDS
C      65 IF ( ID .EQ. IDSC ) GO TO 70
C         CALL DSRDNB
C         GO TO 10
C      70 IRETRN = 2
C         IEOR   = 1
C         M      = IRWORD
C     7000 RETURN
C
C     The dummy is declared IDATA(2) but the loops can write past that,
C     so the actual argument here is a 16-word array.  M is only assigned
C     on the label-70 path, so it is pre-set to -1 to keep the printout
C     deterministic.
C
C     Six cases cover every branch:
C
C       CASE 1: NWORDS > 0, fits in the block -> label 20/30, return
C       CASE 2: NWORDS > 0, does not fit -> label 40/50/60, IDSC -> 70
C       CASE 3: LEN = 0 -> label 40/65, IDSC -> 70 with IRWORD = 0
C       CASE 4: NWORDS < 0, fits -> label 30, no copy
C       CASE 5: INUM = 0 -> immediate return
C       CASE 6: NWORDS < 0, does not fit -> label 60, no copy, IDSC -> 70
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dsrdmb_drv parity/drivers/dsrdmb.f \
C         vendor/nastran95/mds/dsrdmb.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER CASE, K, J, IDATA(16), M, NDSRDNB
      COMMON / DRVTRC / NDSRDNB
C
      DO 5 K = 1, 700000
         IBASE( K ) = 0
    5 CONTINUE
C
      MASKQ2 = '00FF0000'X
      MASKH2 = '0000FFFF'X
      IDSC   = '000C0000'X
C
      DO 100 CASE = 1, 6
         NDSRDNB = 0
         DO 6 J = 1, 16
            IDATA( J ) = 0
    6    CONTINUE
         DO 7 K = 1000, 1100
            IBASE( K ) = 0
    7    CONTINUE
         INDCLR = 1000
         INDCBP = 1000
         IRETRN = 0
         IEOR = 0
         M = -1
C
C        ---- buffer contents per case --------------------------------
         IF ( CASE .EQ. 1 ) THEN
            IBASE( 1000 ) = 8
            DO 11 K = 1, 8
               IBASE( 1000+K ) = 100 + K
   11       CONTINUE
            NWORDS = 3
         END IF
         IF ( CASE .EQ. 2 ) THEN
            IBASE( 1000 ) = 4
            DO 21 K = 1, 4
               IBASE( 1000+K ) = 200 + K
   21       CONTINUE
            IBASE( 1005 ) = IDSC
            NWORDS = 9
         END IF
         IF ( CASE .EQ. 3 ) THEN
            IBASE( 1000 ) = 0
            IBASE( 1001 ) = IDSC
            NWORDS = 5
         END IF
         IF ( CASE .EQ. 4 ) THEN
            IBASE( 1000 ) = 8
            DO 41 K = 1, 8
               IBASE( 1000+K ) = 300 + K
   41       CONTINUE
            NWORDS = -3
         END IF
         IF ( CASE .EQ. 5 ) THEN
            IBASE( 1000 ) = 8
            NWORDS = 0
         END IF
         IF ( CASE .EQ. 6 ) THEN
            IBASE( 1000 ) = 4
            DO 61 K = 1, 4
               IBASE( 1000+K ) = 400 + K
   61       CONTINUE
            IBASE( 1005 ) = IDSC
            NWORDS = -9
         END IF
C
         WRITE(6,900) CASE, NWORDS, INDCLR, INDCBP
         CALL DSRDMB ( IDATA, M )
         WRITE(6,901) M, IRETRN, IEOR, INDCBP, NDSRDNB,
     *                ( IDATA( J ), J = 1, 8 )
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,I6,1X,I6,1X,I6)
  901 FORMAT('OUT ',5I8,1X,8I6)
      END
C
      SUBROUTINE DSRDNB
      INCLUDE 'DSIOF.COM'
      INTEGER NDSRDNB
      COMMON / DRVTRC / NDSRDNB
      NDSRDNB = NDSRDNB + 1
      IF ( NDSRDNB .GT. 8 ) THEN
         WRITE(6,910) NDSRDNB
         STOP
      END IF
      INDCLR = INDCLR + 1
      RETURN
  910 FORMAT('DSRDNB RUNAWAY',I4)
      END
