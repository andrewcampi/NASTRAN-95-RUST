//! Port of `mds/qopen.f` — open a GINO file on a caller-supplied buffer.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE QOPEN ( *, NAMFIL, BUFF, IOP )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         COMMON / SYSTEM / ISYSBF, DUM1(77), IDIAG, DUM2(21)
//!         INTEGER           BUFF(10), DNAME(2), ITRL(7)
//!         DATA     INIT   / 0 /
//!         NAME   = NAMFIL
//!         IOCODE = IOP
//!         IF ( INIT .NE. 0 ) GO TO 10
//!         IBASBF = LOCFX( IBASE )
//!         CALL DSIODD
//!         NBUFF  = ISYSBF - 4
//!         NBFZ   = 1
//!         IF ( LENWPB .NE. 0 ) NBFZ   = NBUFF / LENWPB + .1
//!         INIT   = 1
//!    10   IF ( IAND( IDIAG, 2**14 ) .NE. 0 ) CALL DSMSG ( 1 )
//!         LOCBUF = LOCFX( BUFF )
//!         INDBAS = LOCBUF - IBASBF + 1
//!         IF ( MOD( INDBAS,2 ) .EQ. 0 ) INDBAS = INDBAS + 1
//!         IF ( FCB( 2, IFILEX ) .EQ. 0 ) GO TO 20
//!         CALL DSMSG( 5 )
//!    20   DO 30 I =1, MAXPRI
//!         IBASTS = FCB( 2, I )
//!         IF ( IBASTS .EQ. 0 ) GO TO 30
//!         IBASHI = IBASTS + ISYSBF - 2
//!         IBASLO = IBASTS - ISYSBF
//!         IF( INDBAS .LE. IBASLO .OR. INDBAS .GT. IBASHI ) GO TO 30
//!         CALL DSMSG( 3 )
//!    30   CONTINUE
//!         IBASE( INDBAS )  = NAMFIL
//!         FCB( 2, IFILEX ) = INDBAS
//!         FCB(12, IFILEX ) = INDBAS
//!         CALL DBMNAM ( NAME, DNAME, IFILEX )
//!         IF( IOCODE .LE. 1 ) GO TO 40
//!         IF( FCB( 13, IFILEX ) .EQ. DNAME( 1 ) .AND.
//!      &      FCB( 14, IFILEX ) .EQ. DNAME( 2 ) ) GO TO 35
//!         ITRL(1) = NAME
//!         CALL RDTRL( ITRL )
//!         DO 32 I = 2, 7
//!         IF ( ITRL(I) .NE. 0 ) GO TO 35
//!    32   CONTINUE
//!         IF ( IOCODE .EQ. 3 ) IOCODE = 1
//!         IF ( IOCODE .EQ. 2 ) IOCODE = 0
//!         GO TO 40
//!    35   CONTINUE
//!         NBLOCK = FCB( 4,IFILEX )
//!         IF ( NBLOCK .EQ. 0 ) GO TO 40
//!         CALL DBMMGR ( 1 )
//!         INDCLR = FCB( 3, IFILEX ) + INDBAS - 1
//!         INDCBP = INDCLR
//!         GO TO 60
//!    40   NBLOCK = 1
//!         FCB( 13, IFILEX ) = DNAME( 1 )
//!         FCB( 14, IFILEX ) = DNAME( 2 )
//!         CALL DBMMGR ( 1 )
//!         INDCLR = INDBAS + 5
//!         INDCBP = INDCLR
//!         IF( IOCODE .EQ. 0 ) GO TO 60
//!         IBASE( INDBAS+3 ) = 1
//!         IBASE( INDBAS+4 ) = 0
//!         FCB( 8, IFILEX )  = 0
//!    60   IF ( NBLOCK .EQ. IBASE( INDBAS+3 ) ) GO TO 70
//!         CALL DSMSG ( 102 )
//!    70   CALL DSSDCB
//!         RETURN
//!         END
//! ```
//!
//! The `COMMON` blocks (`/DSIO/` and `/DBM/` from `DSIOF.COM`, `/ZZZZZZ/`
//! from `XNSTRN.COM`, `/SYSTEM/` from the routine itself) are *not* ported
//! as globals. The `/DBM/` and `/ZZZZZZ/` words live in [`DsiofState`]; the
//! `/DSIO/` words `QOPEN` reads and writes are carried in [`QopenState`];
//! `/SYSTEM/` is carried in [`QopenSystem`]. The seven routines `QOPEN`
//! calls are separate modules and are modelled as the [`QopenCalls`] trait.
//!
//! Three details are load-bearing and are reproduced exactly:
//!
//! * `INIT` is a `DATA`-initialised local, so it is static across calls:
//!   `DSIODD` runs once per program, and `IBASBF` is captured on that first
//!   call only. The Rust port carries the same latch in [`QopenState`].
//! * `INDBAS` is forced odd by the `MOD(INDBAS,2)` test, so the buffer base
//!   is always an odd `/ZZZZZZ/` index.
//! * The label-`40` arm writes `IBASE(INDBAS+3) = 1` only when `IOCODE` is
//!   non-zero, so the label-`60` consistency check can legitimately fire on
//!   a read-mode open.
//!
//! The Fortran remains the oracle; `parity/golden/qopen.txt` is captured
//! from `parity/drivers/qopen.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;

/// Number of `INTEGER` words in the Fortran `BUFF(10)` dummy argument.
pub const BUFF_LEN: usize = 10;

/// Number of `INTEGER` words in the Fortran `DNAME(2)` local.
pub const DNAME_LEN: usize = 2;

/// Number of `INTEGER` words in the Fortran `ITRL(7)` local.
pub const ITRL_LEN: usize = 7;

/// `PARAMETER ( MAXPRI = 80 )` from `DSIOF.COM` — the `FCB` column bound
/// the overlap scan runs over.
pub const MAXPRI: i32 = 80;

/// 0-based index of the 1-based Fortran element `i` of `IBASE`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON /DSIO/` words `QOPEN` reads and writes.
///
/// Only the fields the routine actually touches are modelled; the rest of
/// `/DSIO/` is irrelevant here. All values are `i32` because the Fortran
/// variables are default `INTEGER`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QopenState {
    /// `COMMON /DSIO/ LENWPB` — words per block, set by `DSIODD`.
    pub lenwpb: i32,
    /// `COMMON /DSIO/ NBUFF` — the buffer length in words.
    pub nbuf: i32,
    /// `COMMON /DSIO/ NBFZ` — the number of buffers.
    pub nbfz: i32,
    /// `COMMON /DSIO/ IOCODE` — the I/O mode, assigned from `IOP`.
    pub iocode: i32,
    /// `DATA INIT / 0 /` — the one-shot initialisation latch.
    pub init: i32,
    /// `IBASBF` — the saved `LOCFX(IBASE)` from the first call.
    pub ibasbf: i32,
}

impl QopenState {
    /// A `/DSIO/` image with every word zeroed, matching the Fortran
    /// `DATA INIT / 0 /` and the zeroed `COMMON`.
    pub fn new() -> Self {
        Self {
            lenwpb: 0,
            nbuf: 0,
            nbfz: 0,
            iocode: 0,
            init: 0,
            ibasbf: 0,
        }
    }
}

impl Default for QopenState {
    fn default() -> Self {
        Self::new()
    }
}

/// The `COMMON /SYSTEM/` words `QOPEN` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QopenSystem {
    /// `COMMON /SYSTEM/ ISYSBF` — the system buffer size in words.
    pub isysbf: i32,
    /// `COMMON /SYSTEM/ IDIAG` — the diagnostic bit mask.
    pub idiag: i32,
}

impl QopenSystem {
    /// A `/SYSTEM/` image with the two words `QOPEN` reads.
    pub fn new(isysbf: i32, idiag: i32) -> Self {
        Self { isysbf, idiag }
    }
}

/// The seven routines `QOPEN` calls, in source order.
pub trait QopenCalls {
    /// `LOCFX( IBASE )` — the address of the `/ZZZZZZ/` base.
    fn locfx_ibase(&mut self) -> i32;
    /// `CALL DSIODD` — initialise the `/DSIO/` words.
    fn dsiodd(&mut self, qs: &mut QopenState);
    /// `CALL DSMSG( IFLAG )` — emit a DSIOF diagnostic.
    fn dsmsg(&mut self, st: &mut DsiofState, iflag: i32);
    /// `LOCFX( BUFF )` — the address of the caller's buffer.
    fn locfx_buff(&mut self) -> i32;
    /// `CALL DBMNAM( NAME, DNAME, IFILEX )` — resolve the DMAP file name.
    fn dbmnam(&mut self, st: &mut DsiofState, dname: &mut [i32; DNAME_LEN]);
    /// `CALL RDTRL( ITRL )` — read the trailer of the named data block.
    fn rdtrl(&mut self, itrl: &mut [i32; ITRL_LEN]);
    /// `CALL DBMMGR( OPCODE )` — the data-base block manager.
    fn dbmmgr(&mut self, st: &mut DsiofState, qs: &mut QopenState, opcode: i32);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE QOPEN ( *, NAMFIL, BUFF, IOP )`.
///
/// Opens the GINO file `namfil` on the caller-supplied buffer `buff`,
/// establishing `INDBAS`, `INDCLR`, `INDCBP` and `NBLOCK` in `/DBM/`.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state (`INDBAS`, `INDCLR`, `INDCBP`,
///   `NBLOCK`, `IFILEX`, `NAME`, `FCB`, `IBASE`).
/// * `qs` — the `/DSIO/` words and the `INIT`/`IBASBF` latch.
/// * `sys` — the `/SYSTEM/` words `ISYSBF` and `IDIAG`.
/// * `namfil` — the `NAMFIL` dummy argument, assigned to `NAME`.
/// * `buff` — the `INTEGER BUFF(10)` dummy argument, 0-based here. Only its
///   address is used, through [`QopenCalls::locfx_buff`].
/// * `iop` — the `IOP` dummy argument, assigned to `IOCODE`.
/// * `calls` — the seven callees, supplied by the caller.
///
/// The alternate-return specifier `*` in the Fortran argument list is never
/// used: the routine contains no `RETURN 1`, so the port has no alternate
/// return either.
///
/// The statements are in the exact source order of `mds/qopen.f`; the
/// `INIT` latch, the `MOD(INDBAS,2)` odd-forcing and the `IOCODE`-guarded
/// `IBASE(INDBAS+3)` write are preserved verbatim.
pub fn qopen<S: QopenCalls>(
    st: &mut DsiofState,
    qs: &mut QopenState,
    sys: &QopenSystem,
    namfil: i32,
    buff: &[i32; BUFF_LEN],
    iop: i32,
    calls: &mut S,
) {
    // Only the address of BUFF is used; keep the argument live and honest.
    let _ = buff;

    // NAME   = NAMFIL
    st.name = namfil;
    // IOCODE = IOP
    qs.iocode = iop;

    // IF ( INIT .NE. 0 ) GO TO 10
    if qs.init == 0 {
        // IBASBF = LOCFX( IBASE )
        qs.ibasbf = calls.locfx_ibase();
        // CALL DSIODD
        calls.dsiodd(qs);
        // NBUFF  = ISYSBF - 4
        qs.nbuf = sys.isysbf - 4;
        // NBFZ   = 1
        qs.nbfz = 1;
        // IF ( LENWPB .NE. 0 ) NBFZ = NBUFF / LENWPB + .1
        //
        // NBUFF and LENWPB are both INTEGER, so the division is integer
        // division; the `+ .1` then promotes to default REAL and the
        // assignment truncates back to INTEGER.
        if qs.lenwpb != 0 {
            let q = qs.nbuf / qs.lenwpb;
            qs.nbfz = (q as f32 + 0.1_f32) as i32;
        }
        // INIT   = 1
        qs.init = 1;
    }

    // 10 IF ( IAND( IDIAG, 2**14 ) .NE. 0 ) CALL DSMSG ( 1 )
    if sys.idiag & 16384 != 0 {
        calls.dsmsg(st, 1);
    }

    // LOCBUF = LOCFX( BUFF )
    let locbuf = calls.locfx_buff();
    // INDBAS = LOCBUF - IBASBF + 1
    st.indbas = locbuf - qs.ibasbf + 1;
    // IF ( MOD( INDBAS,2 ) .EQ. 0 ) INDBAS = INDBAS + 1
    if st.indbas % 2 == 0 {
        st.indbas += 1;
    }

    // IF ( FCB( 2, IFILEX ) .EQ. 0 ) GO TO 20
    if st.fcb(2, st.ifilex) != 0 {
        // CALL DSMSG( 5 )
        calls.dsmsg(st, 5);
    }

    // 20 DO 30 I = 1, MAXPRI
    for i in 1..=MAXPRI {
        // IBASTS = FCB( 2, I )
        let ibasts = st.fcb(2, i);
        // IF ( IBASTS .EQ. 0 ) GO TO 30
        if ibasts == 0 {
            continue;
        }
        // IBASHI = IBASTS + ISYSBF - 2
        let ibashi = ibasts + sys.isysbf - 2;
        // IBASLO = IBASTS - ISYSBF
        let ibaslo = ibasts - sys.isysbf;
        // IF( INDBAS .LE. IBASLO .OR. INDBAS .GT. IBASHI ) GO TO 30
        if st.indbas <= ibaslo || st.indbas > ibashi {
            continue;
        }
        // CALL DSMSG( 3 )
        calls.dsmsg(st, 3);
    }

    // IBASE( INDBAS )  = NAMFIL
    st.set_ibase(st.indbas, namfil);
    // FCB( 2, IFILEX ) = INDBAS
    st.set_fcb(2, st.ifilex, st.indbas);
    // FCB(12, IFILEX ) = INDBAS
    st.set_fcb(12, st.ifilex, st.indbas);

    // CALL DBMNAM ( NAME, DNAME, IFILEX )
    let mut dname = [0_i32; DNAME_LEN];
    calls.dbmnam(st, &mut dname);

    // IF( IOCODE .LE. 1 ) GO TO 40
    if qs.iocode > 1 {
        // IF( FCB( 13, IFILEX ) .EQ. DNAME( 1 ) .AND.
        // &   FCB( 14, IFILEX ) .EQ. DNAME( 2 ) ) GO TO 35
        let reuse = st.fcb(13, st.ifilex) == dname[0] && st.fcb(14, st.ifilex) == dname[1];
        if !reuse {
            // ITRL(1) = NAME
            let mut itrl = [0_i32; ITRL_LEN];
            itrl[0] = st.name;
            // CALL RDTRL( ITRL )
            calls.rdtrl(&mut itrl);
            // DO 32 I = 2, 7
            // IF ( ITRL(I) .NE. 0 ) GO TO 35
            let mut found = false;
            for i in 2..=7 {
                if itrl[at(i)] != 0 {
                    found = true;
                    break;
                }
            }
            if !found {
                // IF ( IOCODE .EQ. 3 ) IOCODE = 1
                if qs.iocode == 3 {
                    qs.iocode = 1;
                }
                // IF ( IOCODE .EQ. 2 ) IOCODE = 0
                if qs.iocode == 2 {
                    qs.iocode = 0;
                }
                // GO TO 40
                return qopen_label_40(st, qs, sys, &dname, calls);
            }
        }

        // ---- label 35: reuse the existing file entry -------------------
        // NBLOCK = FCB( 4,IFILEX )
        st.nblock = st.fcb(4, st.ifilex);
        // IF ( NBLOCK .EQ. 0 ) GO TO 40
        if st.nblock != 0 {
            // CALL DBMMGR ( 1 )
            calls.dbmmgr(st, qs, 1);
            // INDCLR = FCB( 3, IFILEX ) + INDBAS - 1
            st.indclr = st.fcb(3, st.ifilex) + st.indbas - 1;
            // INDCBP = INDCLR
            st.indcbp = st.indclr;
            // GO TO 60
            return qopen_label_60(st, calls);
        }
    }

    // ---- label 40: create a fresh file entry ---------------------------
    qopen_label_40(st, qs, sys, &dname, calls);
}

/// The label-`40` arm of `QOPEN`: create a fresh file entry.
///
/// Split out only so the two `GO TO 40` sites share one transcription; the
/// statements and their order are unchanged.
fn qopen_label_40<S: QopenCalls>(
    st: &mut DsiofState,
    qs: &mut QopenState,
    sys: &QopenSystem,
    dname: &[i32; DNAME_LEN],
    calls: &mut S,
) {
    let _ = sys;
    // 40 NBLOCK = 1
    st.nblock = 1;
    // FCB( 13, IFILEX ) = DNAME( 1 )
    st.set_fcb(13, st.ifilex, dname[0]);
    // FCB( 14, IFILEX ) = DNAME( 2 )
    st.set_fcb(14, st.ifilex, dname[1]);
    // CALL DBMMGR ( 1 )
    calls.dbmmgr(st, qs, 1);
    // INDCLR = INDBAS + 5
    st.indclr = st.indbas + 5;
    // INDCBP = INDCLR
    st.indcbp = st.indclr;
    // IF( IOCODE .EQ. 0 ) GO TO 60
    if qs.iocode != 0 {
        // IBASE( INDBAS+3 ) = 1
        st.set_ibase(st.indbas + 3, 1);
        // IBASE( INDBAS+4 ) = 0
        st.set_ibase(st.indbas + 4, 0);
        // FCB( 8, IFILEX )  = 0
        st.set_fcb(8, st.ifilex, 0);
    }
    // 60 ...
    qopen_label_60(st, calls);
}

/// The label-`60` tail of `QOPEN`: the consistency check and `DSSDCB`.
fn qopen_label_60<S: QopenCalls>(st: &mut DsiofState, calls: &mut S) {
    // 60 IF ( NBLOCK .EQ. IBASE( INDBAS+3 ) ) GO TO 70
    if st.nblock != st.ibase[at(st.indbas + 3)] {
        // CALL DSMSG ( 102 )
        calls.dsmsg(st, 102);
    }
    // 70 CALL DSSDCB
    calls.dssdcb(st);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `LOCFX` / `DSMSG` / `DBMNAM` / `RDTRL` / `DBMMGR` stubs from
    /// `parity/drivers/qopen.f`, plus the real `DSIODD` and `DSSDCB`.
    struct DriverCalls {
        msg: Vec<i32>,
        nmgr: i32,
        dname: [i32; DNAME_LEN],
        itrlv: [i32; ITRL_LEN],
    }

    impl DriverCalls {
        fn new() -> Self {
            Self {
                msg: Vec::new(),
                nmgr: 0,
                dname: [0; DNAME_LEN],
                itrlv: [0; ITRL_LEN],
            }
        }
    }

    impl QopenCalls for DriverCalls {
        fn locfx_ibase(&mut self) -> i32 {
            // The driver's LOCFX stub returns LOCV(1) on the first call,
            // which is the IBASE address: 1000.
            1000
        }

        fn dsiodd(&mut self, qs: &mut QopenState) {
            // The real mds/dsiodd.f: LENWPB = 0 and the IDS* words.
            qs.lenwpb = 0;
        }

        fn dsmsg(&mut self, _st: &mut DsiofState, iflag: i32) {
            if self.msg.len() < 8 {
                self.msg.push(iflag);
            }
        }

        fn locfx_buff(&mut self) -> i32 {
            // The driver's LOCFX stub returns LOCV(2) on the first call
            // (the BUFF address, 1200) and LOCV(1) on later calls, which
            // the driver also sets to 1200.
            1200
        }

        fn dbmnam(&mut self, st: &mut DsiofState, dname: &mut [i32; DNAME_LEN]) {
            dname[0] = st.name;
            dname[1] = st.name + 1;
            self.dname = *dname;
        }

        fn rdtrl(&mut self, itrl: &mut [i32; ITRL_LEN]) {
            for i in 0..ITRL_LEN {
                itrl[i] = self.itrlv[i];
            }
        }

        fn dbmmgr(&mut self, st: &mut DsiofState, qs: &mut QopenState, opcode: i32) {
            self.nmgr += 1;
            if opcode == 1 {
                st.set_fcb(1, st.ifilex, qs.iocode);
                let b = st.fcb(2, st.ifilex);
                st.set_fcb(12, st.ifilex, b);
            }
        }

        fn dssdcb(&mut self, st: &mut DsiofState) {
            crate::mis::dssdcb::dssdcb(st);
        }
    }

    /// `Z8.8` of a 32-bit word, as gfortran prints it.
    fn z8(v: i32) -> String {
        format!("{:08X}", v as u32)
    }

    #[test]
    fn qopen_parity() {
        let golden = include_str!("../../../../parity/golden/qopen.txt");
        let mut out = String::new();

        // `INIT` is a DATA-initialised local, so it is static across calls:
        // one QopenState is carried through all seven cases, exactly as the
        // driver's single PROGRAM carries the Fortran local.
        let mut qs = QopenState::new();

        for case in 1..=7 {
            let mut st = DsiofState::new();
            let mut calls = DriverCalls::new();
            let sys = QopenSystem::new(1000, 0);
            let buff = [0_i32; BUFF_LEN];

            st.ifilex = 1;
            let mut iop = 1;

            if case == 2 {
                iop = 0;
                st.set_fcb(2, 1, 201);
                st.set_fcb(2, 3, 500);
            }
            if case == 3 {
                iop = 2;
            }
            if case == 4 {
                iop = 3;
            }
            if case == 5 {
                iop = 2;
                st.set_fcb(13, 1, 300);
                st.set_fcb(14, 1, 301);
                st.set_fcb(4, 1, 9);
                st.set_fcb(3, 1, 4);
                st.set_ibase(204, 9);
            }
            if case == 6 {
                // IDIAG = 2**14
            }
            if case == 7 {
                iop = 2;
                st.set_fcb(13, 1, 300);
                st.set_fcb(14, 1, 301);
                st.set_fcb(4, 1, 9);
                st.set_fcb(3, 1, 4);
                st.set_ibase(204, 5);
            }

            let sys = if case == 6 {
                QopenSystem::new(1000, 16384)
            } else {
                sys
            };

            qopen(&mut st, &mut qs, &sys, 300, &buff, iop, &mut calls);

            out.push_str(&format!(
                "CASE{:2} {:6}{:6}{:6}{:6}{:6}{:6}{:6}{:6}{:6}\n",
                case,
                st.name,
                qs.iocode,
                st.indbas,
                st.nblock,
                st.indclr,
                st.indcbp,
                qs.nbuf,
                qs.nbfz,
                st.ifilex
            ));
            out.push_str("FCB ");
            for i in 1..=14 {
                out.push_str(&format!("{:6}", st.fcb(i, 1)));
            }
            out.push('\n');
            // FORMAT('MSG ',I2,1X,8I6): the 1X is emitted only when the
            // implied-DO yields at least one item, then I6 each.
            let mut msg_line = format!("MSG {:2}", calls.msg.len());
            if !calls.msg.is_empty() {
                msg_line.push(' ');
            }
            for m in &calls.msg {
                msg_line.push_str(&format!("{:6}", m));
            }
            out.push_str(&msg_line);
            out.push('\n');
            out.push_str(&format!("MGR {:6}\n", calls.nmgr));
            out.push_str("IB  ");
            for i in 201..=215 {
                out.push_str(&format!(" {}", z8(st.ibase[(i - 1) as usize])));
            }
            out.push('\n');
        }

        assert_eq!(out, golden, "QOPEN output differs from Fortran golden");
    }
}
