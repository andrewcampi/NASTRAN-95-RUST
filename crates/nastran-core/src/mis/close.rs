//! Port of `mds/close.f` — close a GINO dataset.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE CLOSE ( FILE, IOP )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!       INTEGER*2         IUNIT
//!       COMMON / DSUNIT / IUNIT( 220 )
//!       COMMON / SYSTEM / ISYSBF, DUM1( 77 ), IDIAG, DUM2( 21 )
//!       INTEGER           FILE
//!       NAME   = FILE
//!       IOCODE = IOP
//!       IRETRN = 77
//!       CALL DSGEFL
//!       IF ( IFILEX .EQ. 0 ) GO TO 50
//!       IRETRN = 0
//!       IF ( IAND( IDIAG,2**14 ).NE. 0 ) CALL DSMSG( 2 )
//!       IF ( IOCODE .NE. 1 ) GO TO 20
//!       IF ( IPRVOP .EQ. 0 ) GO TO 10
//!       CALL DSEFWR
//!       IF ( ( INDCLR-INDBAS ) .EQ. 5 ) GO TO 5
//!       IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
//!       CALL DBMMGR( 4 )
//!    5  CALL DSXFSZ
//!    10 CONTINUE
//!       CALL DBMMGR( 2 )
//!       NBLOCK  = 1
//!       INDCLR  = INDBAS + 5
//!       INDCBP  = INDCLR
//!       GO TO 40
//!    20 IF ( IPRVOP .EQ. 0 ) GO TO 30
//!       CALL DSEFWR
//!       IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
//!       ISAVE = INDBAS
//!       CALL DBMMGR( 4 )
//!       CALL DSXFSZ
//!       INDBAS = ISAVE
//!       IF ( IOCODE .NE. -2 ) CALL DSBRC1
//!       CALL DBMMGR( 2 )
//!       GO TO 40
//!    30 IF ( INDCBP .EQ. INDCLR ) GO TO 35
//!       CALL DSSKRC
//!    35 CONTINUE
//!       CALL DBMMGR( 2 )
//!    40 CALL DSSDCB
//!       FCB( 2,IFILEX ) = 0
//!       FCB(12,IFILEX ) = 0
//!       IF ( NAME .LT. 101 .OR. NAME .GT. 320 ) GO TO 50
//!       IUNIT( NAME-100 ) = 0
//!    50 RETURN
//!       END
//! ```
//!
//! `IRETRN` is a `/DSIO/` word, so it lives in [`CloseState`] alongside the
//! `/DSUNIT/` unit table. `ISAVE` is a local, so it is a plain `let`.
//!
//! The Fortran remains the oracle; `parity/golden/close.txt` is captured from
//! `parity/drivers/close.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;

/// The `/DSUNIT/` unit table and the `/DSIO/` words `CLOSE` writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloseState {
    /// `COMMON /DSUNIT/ IUNIT(220)` — the per-dataset unit numbers.
    pub iunit: [i16; 220],
    /// `COMMON /DSIO/ IRETRN` — the return code `CLOSE` publishes.
    pub iretrn: i32,
    /// `COMMON /DSIO/ IOCODE` — the close mode, copied from `IOP`.
    pub iocode: i32,
    /// `COMMON /SYSTEM/ IDIAG` — the diagnostic bit mask.
    pub idiag: i32,
}

impl CloseState {
    /// A state with the unit table zeroed and `IRETRN` clear.
    pub fn new() -> Self {
        Self {
            iunit: [0; 220],
            iretrn: 0,
            iocode: 0,
            idiag: 0,
        }
    }

    /// `IUNIT( NAME-100 )` with the Fortran 1-based index.
    pub fn iunit(&self, name: i32) -> i16 {
        self.iunit[(name - 101) as usize]
    }

    /// `IUNIT( NAME-100 ) = value` with the Fortran 1-based index.
    pub fn set_iunit(&mut self, name: i32, value: i16) {
        self.iunit[(name - 101) as usize] = value;
    }

    /// `IUNIT( i )` with a raw 1-based Fortran subscript.
    pub fn iunit_at(&self, i: i32) -> i16 {
        self.iunit[(i - 1) as usize]
    }

    /// `IUNIT( i ) = value` with a raw 1-based Fortran subscript.
    pub fn set_iunit_at(&mut self, i: i32, value: i16) {
        self.iunit[(i - 1) as usize] = value;
    }
}

impl Default for CloseState {
    fn default() -> Self {
        Self::new()
    }
}

/// The routines `CLOSE` calls, in source order.
pub trait CloseCalls {
    /// `CALL DSGEFL` — resolve `NAME` to an `FCB` column, setting `IFILEX`.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DSMSG( MSG )` — emit a diagnostic message.
    fn dsmsg(&mut self, msg: i32);
    /// `CALL DSEFWR` — write the end-of-file record.
    fn dsefwr(&mut self);
    /// `CALL DBMMGR( IOP )` — the buffer manager.
    fn dbmmgr(&mut self, iop: i32);
    /// `CALL DSXFSZ` — fix up the file size.
    fn dsxfsz(&mut self);
    /// `CALL DSBRC1` — backspace the file opened for write.
    fn dsbrc1(&mut self);
    /// `CALL DSSKRC` — skip to the record count.
    fn dsskrc(&mut self, st: &mut DsiofState);
    /// `CALL DSSDCB` — store the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE CLOSE(FILE,IOP)`.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state.
/// * `cs` — the `/DSUNIT/` table and `IRETRN`.
/// * `file` — the `FILE` argument, the dataset name.
/// * `iop` — the `IOP` argument, the close mode.
/// * `calls` — the callees, supplied by the caller.
pub fn close<S: CloseCalls>(
    st: &mut DsiofState,
    cs: &mut CloseState,
    file: i32,
    iop: i32,
    calls: &mut S,
) {
    // NAME   = FILE
    st.name = file;
    // IOCODE = IOP
    cs.iocode = iop;
    // IRETRN = 77
    cs.iretrn = 77;
    // CALL DSGEFL
    calls.dsgefl(st);
    // IF ( IFILEX .EQ. 0 ) GO TO 50
    if st.ifilex == 0 {
        return;
    }
    // IRETRN = 0
    cs.iretrn = 0;
    // IF ( IAND( IDIAG,2**14 ).NE. 0 ) CALL DSMSG( 2 )
    if cs.idiag & 0x4000 != 0 {
        calls.dsmsg(2);
    }

    // IF ( IOCODE .NE. 1 ) GO TO 20
    if cs.iocode == 1 {
        // IF ( IPRVOP .EQ. 0 ) GO TO 10
        if st.iprvop != 0 {
            // CALL DSEFWR
            calls.dsefwr();
            // IF ( ( INDCLR-INDBAS ) .EQ. 5 ) GO TO 5
            if st.indclr - st.indbas != 5 {
                // IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
                st.set_ibase(st.indbas + 4, st.indclr - st.indbas + 1);
                // CALL DBMMGR( 4 )
                calls.dbmmgr(4);
            }
            // 5  CALL DSXFSZ
            calls.dsxfsz();
        }
        // 10 CONTINUE
        // CALL DBMMGR( 2 )
        calls.dbmmgr(2);
        // NBLOCK  = 1
        st.nblock = 1;
        // INDCLR  = INDBAS + 5
        st.indclr = st.indbas + 5;
        // INDCBP  = INDCLR
        st.indcbp = st.indclr;
        // GO TO 40
        finish(st, cs, calls);
        return;
    }

    // 20 IF ( IPRVOP .EQ. 0 ) GO TO 30
    if st.iprvop != 0 {
        // CALL DSEFWR
        calls.dsefwr();
        // IBASE( INDBAS+4 ) = INDCLR - INDBAS + 1
        st.set_ibase(st.indbas + 4, st.indclr - st.indbas + 1);
        // Save INDBAS to allow DSBRC1 to correctly backspace a file opened
        // for write.
        let isave = st.indbas;
        // CALL DBMMGR( 4 )
        calls.dbmmgr(4);
        // CALL DSXFSZ
        calls.dsxfsz();
        // INDBAS = ISAVE
        st.indbas = isave;
        // IF ( IOCODE .NE. -2 ) CALL DSBRC1
        if cs.iocode != -2 {
            calls.dsbrc1();
        }
        // CALL DBMMGR( 2 )
        calls.dbmmgr(2);
        // GO TO 40
        finish(st, cs, calls);
        return;
    }

    // 30 IF ( INDCBP .EQ. INDCLR ) GO TO 35
    if st.indcbp != st.indclr {
        // CALL DSSKRC
        calls.dsskrc(st);
    }
    // 35 CONTINUE
    // CALL DBMMGR( 2 )
    calls.dbmmgr(2);
    // 40 CALL DSSDCB
    finish(st, cs, calls);
}

/// The `40` arm: store the control block, clear the `FCB` slots, and drop
/// the `/DSUNIT/` entry when `NAME` names a unit.
fn finish<S: CloseCalls>(st: &mut DsiofState, cs: &mut CloseState, calls: &mut S) {
    // 40 CALL DSSDCB
    calls.dssdcb(st);
    // FCB( 2,IFILEX ) = 0
    st.set_fcb(2, st.ifilex, 0);
    // FCB(12,IFILEX ) = 0
    st.set_fcb(12, st.ifilex, 0);
    // IF ( NAME .LT. 101 .OR. NAME .GT. 320 ) GO TO 50
    if st.name < 101 || st.name > 320 {
        return;
    }
    // IUNIT( NAME-100 ) = 0
    cs.set_iunit(st.name, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `DSGEFL` / `DSMSG` / `DSEFWR` / `DBMMGR` / `DSXFSZ` / `DSBRC1` /
    /// `DSSKRC` stubs from `parity/drivers/close.f`. `DSSDCB` is the real
    /// module, ported in `mis::dssdcb`.
    struct DriverCalls {
        nget: i32,
        nmsg: i32,
        nefw: i32,
        nmgr: i32,
        nfsz: i32,
        nbrc: i32,
        nskr: i32,
        mgr: [i32; 8],
        mgrn: usize,
        msgid: [i32; 4],
        msgn: usize,
    }

    impl DriverCalls {
        fn new() -> Self {
            Self {
                nget: 0,
                nmsg: 0,
                nefw: 0,
                nmgr: 0,
                nfsz: 0,
                nbrc: 0,
                nskr: 0,
                mgr: [0; 8],
                mgrn: 0,
                msgid: [0; 4],
                msgn: 0,
            }
        }
    }

    impl CloseCalls for DriverCalls {
        fn dsgefl(&mut self, _st: &mut DsiofState) {
            self.nget += 1;
        }

        fn dsmsg(&mut self, msg: i32) {
            self.nmsg += 1;
            if self.msgn < 4 {
                self.msgid[self.msgn] = msg;
                self.msgn += 1;
            }
        }

        fn dsefwr(&mut self) {
            self.nefw += 1;
        }

        fn dbmmgr(&mut self, iop: i32) {
            self.nmgr += 1;
            if self.mgrn < 8 {
                self.mgr[self.mgrn] = iop;
                self.mgrn += 1;
            }
        }

        fn dsxfsz(&mut self) {
            self.nfsz += 1;
        }

        fn dsbrc1(&mut self) {
            self.nbrc += 1;
        }

        fn dsskrc(&mut self, _st: &mut DsiofState) {
            self.nskr += 1;
        }

        fn dssdcb(&mut self, st: &mut DsiofState) {
            crate::mis::dssdcb::dssdcb(st);
        }
    }

    #[test]
    fn close_parity() {
        let golden = include_str!("../../../../parity/golden/close.txt");
        let mut out = String::new();

        for case in 1..=11 {
            let mut st = DsiofState::new();
            let mut cs = CloseState::new();
            let mut calls = DriverCalls::new();

            cs.idiag = 0;
            st.ifilex = 1;
            st.indbas = 201;
            st.indclr = 206;
            st.indcbp = 206;
            st.nblock = 3;
            st.iprvop = 0;
            st.lasnam = 0;
            st.name = 0;
            cs.iretrn = 0;
            st.set_fcb(2, 1, 201);
            st.set_fcb(12, 1, 201);
            cs.set_iunit_at(100, 7);
            cs.set_iunit_at(200, 9);

            let (file, iop) = match case {
                1 => {
                    st.ifilex = 0;
                    (200, 1)
                }
                2 => {
                    st.iprvop = 0;
                    (200, 1)
                }
                3 => {
                    st.iprvop = 1;
                    st.indclr = 206;
                    st.indcbp = 206;
                    (200, 1)
                }
                4 => {
                    st.iprvop = 1;
                    st.indclr = 210;
                    st.indcbp = 210;
                    (200, 1)
                }
                5 => {
                    st.iprvop = 0;
                    st.indcbp = 206;
                    (200, 0)
                }
                6 => {
                    st.iprvop = 0;
                    st.indcbp = 204;
                    (200, 0)
                }
                7 => {
                    st.iprvop = 1;
                    st.indclr = 210;
                    st.indcbp = 210;
                    (200, 0)
                }
                8 => {
                    st.iprvop = 1;
                    st.indclr = 210;
                    st.indcbp = 210;
                    (200, -2)
                }
                9 => {
                    st.iprvop = 0;
                    (200, 0)
                }
                10 => {
                    st.iprvop = 0;
                    (400, 0)
                }
                11 => {
                    st.iprvop = 0;
                    cs.idiag = 16384;
                    (200, 0)
                }
                _ => unreachable!(),
            };

            close(&mut st, &mut cs, file, iop, &mut calls);

            out.push_str(&format!(
                "CASE{:3} {:8}{:8}{:8}{:8}{:8}{:8}{:8}{:8}\n",
                case,
                cs.iretrn,
                st.ifilex,
                st.nblock,
                st.indclr,
                st.indcbp,
                st.indbas,
                st.lasnam,
                st.name
            ));
            out.push_str(&format!(
                "CNT {:8}{:8}{:8}{:8}{:8}{:8}{:8}\n",
                calls.nget, calls.nmsg, calls.nefw, calls.nmgr, calls.nfsz, calls.nbrc, calls.nskr
            ));
            out.push_str("MGR ");
            for j in 0..8 {
                out.push_str(&format!("{:8}", calls.mgr[j]));
            }
            out.push('\n');
            out.push_str("MSG ");
            for j in 0..4 {
                out.push_str(&format!("{:8}", calls.msgid[j]));
            }
            out.push('\n');
            out.push_str(&format!(
                "FCB {:8}{:8}{:8}{:8}\n",
                st.fcb(2, 1),
                st.fcb(3, 1),
                st.fcb(4, 1),
                st.fcb(12, 1)
            ));
            out.push_str(&format!(
                "IB  {:8}{:8}{:8}\n",
                st.ibase(202),
                st.ibase(203),
                st.ibase(205)
            ));
            out.push_str(&format!(
                "UNI {:8}{:8}\n",
                cs.iunit_at(100),
                cs.iunit_at(200)
            ));
        }

        assert_eq!(out, golden, "CLOSE output differs from Fortran golden");
    }
}
