      PROGRAM DSXFSZDR
C     Fixed-input driver for DSXFSZ.  Prints deterministic, fixed-format
C     text only (no dates, timing, memory, or uninitialized values).
C
C     DSXFSZ ( mds/dsxfsz.f ) has no dummy arguments.  It walks the
C     MDSFCB chain from IFILEX, accumulates block counts, stores the
C     per-file totals in IFIAT, then accumulates the global I/O usage
C     statistics into MAXBLK / MAXDSK:
C
C         IDSN   = IFILEX
C         NUN    = 0
C         ITOTAL = 0
C      10 LASBLK = FCB( 6,IDSN )
C         IFRBLK = FCB( 5,IDSN )
C         NUMBLK = LASBLK - IFRBLK + 1
C         IF ( IDSN .EQ. IFILEX ) GO TO 20
C         NUN    = NUN + 1
C         ITOTAL = ITOTAL + NUMBLK
C         GO TO 40
C      20 IPBLKS = NUMBLK
C         IF ( FCB( 10, IFILEX ) .EQ. 0 ) GO TO 40
C         INDEX  = FCB( 10, IFILEX )
C         LBLOCK = MEM( INDEX+3 )
C         IPBLKS = IPBLKS + LBLOCK
C      40 IDSN   = IAND( MDSFCB( 3,IDSN ), MASKH2 )
C         IF ( IDSN .NE. 0 ) GO TO 10
C         LIM    = 2 * NFIST
C         DO 50 I = 1,LIM,2
C         IF ( NAME .NE. IFIST( I ) ) GO TO 50
C         IF ( IFIST( I+1 ) .LE. 0 ) GO TO 70
C         INDX   = IFIST( I+1 )
C         IFIAT( INDX+7 ) = IPBLKS * 2**16 + NUN * 2**8
C         IFIAT( INDX+8 ) = ITOTAL * 2**16
C         GO TO 70
C      50 CONTINUE
C      70 CONTINUE
C         MAXUSM = 0
C         MAXUSD = 0
C         DO 100 I = 1, 80
C         IF ( I .EQ. 7 ) GO TO 100
C         ITOTL1 = 0
C         ITOTL2 = 0
C         IF ( FCB( 4, I ) .EQ. 0 ) GO TO 100
C         NEXBLK  = FCB( 10, I )
C         IF ( NEXBLK .NE. 0 ) ITOTL1 = MEM( NEXBLK+3 )
C         IF ( FCB( 5, I ) .NE. 0 )
C        &   ITOTL2 = FCB( 6, I ) - FCB( 5, I ) + 1
C         MAXUSM = MAXUSM + ITOTL1
C         MAXUSD = MAXUSD + ITOTL2
C     100 CONTINUE
C         IF ( MAXBLK .LT. MAXUSM ) MAXBLK = MAXUSM
C         IF ( MAXDSK .LT. MAXUSD ) MAXDSK = MAXUSD
C
C     Four cases cover every branch:
C
C       CASE 1: NAME matches, IFIST(I+1) > 0, MAXBLK/MAXDSK grow
C       CASE 2: NAME matches, MAXBLK/MAXDSK already larger
C       CASE 3: NAME matches, IFIST(I+1) = 0 -> skip the IFIAT store
C       CASE 4: NAME matches nothing -> DO 50 runs to completion
C
C     Build:
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/dsxfsz_drv parity/drivers/dsxfsz.f \
C         vendor/nastran95/mds/dsxfsz.f
C
      INCLUDE 'DSIOF.COM'
      INCLUDE 'GINOX.COM'
      COMMON / XFIST / LFIST, NFIST, IFIST( 100 )
      COMMON / XFIAT / IFIAT( 643 )
      COMMON / ZZZZZZ/ MEM( 400 )
      INTEGER CASE, K, J, IPBLKS, NUN, ITOTAL, MAXUSM, MAXUSD
C
      DO 5 K = 1, 400
         MEM( K ) = 0
    5 CONTINUE
      DO 6 K = 1, 643
         IFIAT( K ) = 0
    6 CONTINUE
      DO 7 K = 1, 100
         IFIST( K ) = 0
    7 CONTINUE
      DO 8 J = 1, MAXFCB
         DO 8 K = 1, 17
            FCB( K, J ) = 0
    8 CONTINUE
      DO 9 J = 1, NUMFCB
         DO 9 K = 1, 3
            MDSFCB( K, J ) = 0
    9 CONTINUE
C
      MASKH2 = '0000FFFF'X
C
C     ---- the MDSFCB chain 1 -> 2 -> 3 -> 0 ---------------------------
      MDSFCB( 3, 1 ) = 2
      MDSFCB( 3, 2 ) = 3
      MDSFCB( 3, 3 ) = 0
C
C     ---- block counts along the chain --------------------------------
      FCB( 5, 1 ) = 1
      FCB( 6, 1 ) = 10
      FCB( 10, 1 ) = 100
      MEM( 103 ) = 7
      FCB( 5, 2 ) = 5
      FCB( 6, 2 ) = 9
      FCB( 5, 3 ) = 20
      FCB( 6, 3 ) = 24
C
C     ---- the open-file table used by the DO 100 loop ----------------
      FCB( 4, 1 ) = 1
      FCB( 4, 2 ) = 1
      FCB( 4, 3 ) = 1
      FCB( 4, 5 ) = 1
      FCB( 4, 7 ) = 1
      FCB( 5, 5 ) = 2
      FCB( 6, 5 ) = 2
      FCB( 10, 5 ) = 200
      MEM( 203 ) = 11
C
      DO 100 CASE = 1, 4
         IFILEX = 1
         NAME = 42
         NFIST = 2
         IFIST( 1 ) = 42
         IFIST( 2 ) = 10
         MAXBLK = 0
         MAXDSK = 0
         IFIAT( 17 ) = 0
         IFIAT( 18 ) = 0
         IF ( CASE .EQ. 2 ) THEN
            MAXBLK = 100
            MAXDSK = 100
         END IF
         IF ( CASE .EQ. 3 ) IFIST( 2 ) = 0
         IF ( CASE .EQ. 4 ) IFIST( 1 ) = 43
C
         WRITE(6,900) CASE, IFILEX, NAME, NFIST, IFIST( 1 ), IFIST( 2 ),
     *                MAXBLK, MAXDSK
         CALL DSXFSZ
         WRITE(6,901) IFIAT( 17 ), IFIAT( 18 ), MAXBLK, MAXDSK
  100 CONTINUE
      STOP
  900 FORMAT('CASE',I2,1X,6I6,1X,2I8)
  901 FORMAT('OUT ',2I10,1X,2I8)
      END
