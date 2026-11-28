C     parity/drivers/close.f -- fixed-input driver for mds/close.f
C
C     Exercises every branch of SUBROUTINE CLOSE(FILE,IOP) with
C     deterministic, fixed-format output only.
C
C     Build (from the repo root):
C       gfortran -O0 -ffp-contract=off -fno-fast-math -std=legacy -fdec \
C         -fallow-invalid-boz -ffixed-line-length-none \
C         -I vendor/nastran95/mds \
C         -o /tmp/close_drv parity/drivers/close.f \
C         vendor/nastran95/mds/close.f \
C         vendor/nastran95/mds/dssdcb.f
C
C     DSSDCB is the real module linked from the pinned baseline.  DSGEFL,
C     DSMSG, DSEFWR, DBMMGR, DSXFSZ, DSBRC1 and DSSKRC are separate modules
C     and are stubbed below as separate program units, exactly as the Rust
C     port models them with the CloseCalls trait.  Each stub records its
C     arguments so the driver can prove which arm of CLOSE ran and in what
C     order.
C
C     Cases:
C       1  IFILEX=0 -> the label-50 RETURN, IRETRN stays 77
C       2  IOP=1, IPRVOP=0 -> the label-10 arm
C       3  IOP=1, IPRVOP<>0, INDCLR-INDBAS=5 -> the label-5 skip
C       4  IOP=1, IPRVOP<>0, INDCLR-INDBAS<>5 -> the DBMMGR(4) arm
C       5  IOP=0, IPRVOP=0, INDCBP=INDCLR -> the label-35 skip of DSSKRC
C       6  IOP=0, IPRVOP=0, INDCBP<>INDCLR -> DSSKRC
C       7  IOP=0, IPRVOP<>0, IOP<>-2 -> DSBRC1 taken
C       8  IOP=-2, IPRVOP<>0 -> DSBRC1 skipped
C       9  NAME=200 -> IUNIT(100) cleared
C      10  NAME=400 -> IUNIT left alone
C      11  IDIAG bit 2**14 set -> DSMSG(2)
C
      PROGRAM CLOSRV
      INCLUDE 'DSIOF.COM'
      INCLUDE 'XNSTRN.COM'
      INTEGER*2         IUNIT
      COMMON / DSUNIT / IUNIT( 220 )
      COMMON / SYSTEM / ISYSBF, DUM1( 77 ), IDIAG, DUM2( 21 )
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  CASE, I, J, FILE, IOP

      DO 950 CASE = 1, 11

C       ---- reset the /DBM/, /FCB/, /DSIO/ and /DSUNIT/ state ------------
      DO 5 I = 1, 700000
         IBASE( I ) = 0
5     CONTINUE
      DO 6 I = 1, 17
         DO 6 J = 1, 89
            FCB( I, J ) = 0
6     CONTINUE
      DO 7 I = 1, 220
         IUNIT( I ) = 0
7     CONTINUE
      DO 8 I = 1, 8
         MGR( I ) = 0
8     CONTINUE
      DO 9 I = 1, 4
         MSGID( I ) = 0
9     CONTINUE
      NGET  = 0
      NMSG  = 0
      NEFW  = 0
      NMGR  = 0
      NFSZ  = 0
      NBRC  = 0
      NSKR  = 0
      MGRN  = 0
      MSGN  = 0

      ISYSBF = 1000
      IDIAG  = 0
      IFILEX = 1
      INDBAS = 201
      INDCLR = 206
      INDCBP = 206
      NBLOCK = 3
      IPRVOP = 0
      LASNAM = 0
      NAME   = 0
      IRETRN = 0
      FCB( 2, 1 )  = 201
      FCB( 12, 1 ) = 201
      IUNIT( 100 ) = 7
      IUNIT( 200 ) = 9

      FILE = 200
      IOP  = 0

      IF ( CASE .EQ. 1 ) THEN
         IFILEX = 0
         IOP = 1
      END IF
      IF ( CASE .EQ. 2 ) THEN
         IOP = 1
         IPRVOP = 0
      END IF
      IF ( CASE .EQ. 3 ) THEN
         IOP = 1
         IPRVOP = 1
         INDCLR = 206
         INDCBP = 206
      END IF
      IF ( CASE .EQ. 4 ) THEN
         IOP = 1
         IPRVOP = 1
         INDCLR = 210
         INDCBP = 210
      END IF
      IF ( CASE .EQ. 5 ) THEN
         IOP = 0
         IPRVOP = 0
         INDCBP = 206
      END IF
      IF ( CASE .EQ. 6 ) THEN
         IOP = 0
         IPRVOP = 0
         INDCBP = 204
      END IF
      IF ( CASE .EQ. 7 ) THEN
         IOP = 0
         IPRVOP = 1
         INDCLR = 210
         INDCBP = 210
      END IF
      IF ( CASE .EQ. 8 ) THEN
         IOP = -2
         IPRVOP = 1
         INDCLR = 210
         INDCBP = 210
      END IF
      IF ( CASE .EQ. 9 ) THEN
         IOP = 0
         IPRVOP = 0
         FILE = 200
      END IF
      IF ( CASE .EQ. 10 ) THEN
         IOP = 0
         IPRVOP = 0
         FILE = 400
      END IF
      IF ( CASE .EQ. 11 ) THEN
         IOP = 0
         IPRVOP = 0
         IDIAG = 16384
      END IF

      CALL CLOSE ( FILE, IOP )

      WRITE( 6, 900 ) CASE, IRETRN, IFILEX, NBLOCK, INDCLR, INDCBP,
     &                INDBAS, LASNAM, NAME
      WRITE( 6, 901 ) NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      WRITE( 6, 902 ) ( MGR( J ), J = 1, 8 )
      WRITE( 6, 903 ) ( MSGID( J ), J = 1, 4 )
      WRITE( 6, 904 ) FCB( 2, 1 ), FCB( 3, 1 ), FCB( 4, 1 ),
     &                FCB( 12, 1 )
      WRITE( 6, 905 ) IBASE( 202 ), IBASE( 203 ), IBASE( 205 )
      WRITE( 6, 906 ) IUNIT( 100 ), IUNIT( 200 )

900   FORMAT('CASE',I3,1X,8I8)
901   FORMAT('CNT ',7I8)
902   FORMAT('MGR ',8I8)
903   FORMAT('MSG ',4I8)
904   FORMAT('FCB ',4I8)
905   FORMAT('IB  ',3I8)
906   FORMAT('UNI ',2I8)

950   CONTINUE
      STOP
      END

C     ---- stub for DSGEFL -----------------------------------------------
      SUBROUTINE DSGEFL
      INCLUDE 'DSIOF.COM'
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      INTEGER  MGR, MGRN, MSGID, MSGN
      NGET = NGET + 1
      RETURN
      END

C     ---- stub for DSMSG ------------------------------------------------
      SUBROUTINE DSMSG ( MSG )
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      INTEGER  MGR, MGRN, MSGID, MSGN
      INTEGER MSG
      NMSG = NMSG + 1
      MSGN = MSGN + 1
      IF ( MSGN .LE. 4 ) MSGID( MSGN ) = MSG
      RETURN
      END

C     ---- stub for DSEFWR -----------------------------------------------
      SUBROUTINE DSEFWR
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      INTEGER  MGR, MGRN, MSGID, MSGN
      NEFW = NEFW + 1
      RETURN
      END

C     ---- stub for DBMMGR -----------------------------------------------
      SUBROUTINE DBMMGR ( IOP )
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      INTEGER  MGR, MGRN, MSGID, MSGN
      INTEGER IOP
      NMGR = NMGR + 1
      MGRN = MGRN + 1
      IF ( MGRN .LE. 8 ) MGR( MGRN ) = IOP
      RETURN
      END

C     ---- stub for DSXFSZ -----------------------------------------------
      SUBROUTINE DSXFSZ
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      INTEGER  MGR, MGRN, MSGID, MSGN
      NFSZ = NFSZ + 1
      RETURN
      END

C     ---- stub for DSBRC1 -----------------------------------------------
      SUBROUTINE DSBRC1
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      INTEGER  MGR, MGRN, MSGID, MSGN
      NBRC = NBRC + 1
      RETURN
      END

C     ---- stub for DSSKRC -----------------------------------------------
      SUBROUTINE DSSKRC
      COMMON / DRVCL / NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR,
     &                 MGR( 8 ), MGRN, MSGID( 4 ), MSGN
      INTEGER  NGET, NMSG, NEFW, NMGR, NFSZ, NBRC, NSKR
      INTEGER  MGR, MGRN, MSGID, MSGN
      NSKR = NSKR + 1
      RETURN
      END
