//! Port of `mds/write.f` — append `N` words to the current DSIOF block.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE WRITE ( FILE, IDATA, N, EORFLG )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!       COMMON / DDIOSV / IFLPOS( 2,80 )
//!       INTEGER  FILE, EORFLG, IDATA( 2 )
//!       IEOR   = EORFLG
//!       NAME   = FILE
//!       NWORDS = N
//!       IF ( NWORDS .GE. 0 ) GO TO 10
//!       CALL DSMSG( 6 )
//! 10    CALL DSGEFL
//!       IF ( NWORDS .EQ. 0 ) GO TO 25
//!       IF ( IPRVOP .NE. 0 ) GO TO 20
//!       CALL DSMSG( 7 )
//! 20    IF ( INDCLR .NE. INDCBP ) GO TO 30
//!       IFLPOS( 1,IFILEX ) = FCB( 3, IFILEX )
//!       IFLPOS( 2,IFILEX ) = FCB( 4, IFILEX )
//!       IBASE( INDCLR ) = IDSRH + IDSC
//!       IBLOCK = NBLOCK
//!       IBASE( INDBAS + NBUFF + 2 ) = NBLOCK
//!       GO TO 40
//! 25    IF ( INDCBP .NE. INDCLR ) GO TO 70
//!       LWORDS = NBUFF - ( INDCLR - INDBAS ) - 2
//!       IF ( LWORDS .GT. 0 ) GO TO 70
//!       IBASE( INDCLR ) = IDSEB
//!       CALL DSWRNB
//!       IBASE( INDCLR ) = IDSRH + IDSC
//!       IBASE( INDCLR + 1 ) = IDSRT + IDSC + ( INDCLR - INDBAS + 1 )
//!       INDCBP = INDCBP + 2
//!       INDCLR = INDCBP
//!       GO TO 80
//! 30    IBLOCK = IBASE( INDBAS + NBUFF + 2 )
//! 40    LWORDS = NBUFF - ( INDCBP-INDBAS )
//!       IF ( LWORDS .GE. NWORDS ) GO TO 50
//!       CALL DSWRT1( IDATA )
//!       IBASE( INDBAS + NBUFF + 2 ) = IBLOCK
//!       GO TO 80
//! 50    DO 60 I = 1, NWORDS
//!       IBASE( INDCBP + I  ) = IDATA( I )
//! 60    CONTINUE
//!       IBASE( INDCLR ) = IBASE( INDCLR ) + NWORDS
//!       INDCBP = INDCBP + NWORDS
//! 70    IF ( IEOR .EQ. 0 ) GO TO 80
//!       IF ( INDCBP .NE. INDCLR ) GO TO 75
//!       IBASE( INDCBP ) = IDSRH + IDSC
//!       IFLPOS( 1,IFILEX ) = FCB( 3, IFILEX )
//!       IFLPOS( 2,IFILEX ) = FCB( 4, IFILEX )
//! 75    IBASE( INDCBP+1 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
//!       INDCBP = INDCBP + 2
//!       INDCLR = INDCBP
//! 80    CALL DSSDCB
//!       RETURN
//!       END
//! ```
//!
//! The `COMMON` blocks (`/DSIO/` and `/DBM/` from `DSIOF.COM`, `/ZZZZZZ/`
//! from `XNSTRN.COM`, `/DDIOSV/` from the routine itself) are *not* ported
//! as globals. The `/DBM/` and `/ZZZZZZ/` words live in [`DsiofState`]; the
//! `/DSIO/` words `WRITE` reads and writes are carried in [`WriteState`];
//! `IFLPOS` lives in [`WriteState::iflpos`]. The five routines `WRITE`
//! calls are separate modules and are modelled as the [`WriteCalls`] trait.
//!
//! Three details are load-bearing and are reproduced exactly:
//!
//! * `NWORDS` is assigned from `N` *before* the `DSMSG(6)` test, so a
//!   negative `N` still reaches the label-`20`/`40`/`50` path with a
//!   negative `NWORDS`; the `DO 60` loop then runs zero times but
//!   `IBASE(INDCLR)` is still decremented by `NWORDS`.
//! * `LWORDS` is recomputed at label `40` from `INDCBP`, not from the
//!   `INDCLR`-based expression used at label `25`.
//! * The `DSWRT1` arm restores `IBASE(INDBAS+NBUFF+2) = IBLOCK` and jumps
//!   straight to `DSSDCB`, skipping the label-`70` end-of-record handling.
//!
//! The Fortran remains the oracle; `parity/golden/write.txt` is captured
//! from `parity/drivers/write.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;

/// Number of `INTEGER` words in the Fortran `IDATA(2)` dummy argument.
pub const IDATA_LEN: usize = 2;

/// Number of `IFLPOS` columns (`COMMON /DDIOSV/ IFLPOS(2,80)`).
pub const IFLPOS_COLS: usize = 80;

/// 0-based index of the 1-based Fortran element `i` of `IBASE`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON /DSIO/` words `WRITE` reads and writes, plus `/DDIOSV/`.
///
/// Only the fields the routine actually touches are modelled; the rest of
/// `/DSIO/` is irrelevant here. All values are `i32` because the Fortran
/// variables are default `INTEGER`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteState {
    /// `COMMON /DSIO/ IEOR` — the end-of-record flag, assigned from `EORFLG`.
    pub ieor: i32,
    /// `COMMON /DSIO/ IPRVOP` — the previous-operation code.
    pub iprvop: i32,
    /// `COMMON /DSIO/ IDSRH` — record-header word.
    pub idsrh: i32,
    /// `COMMON /DSIO/ IDSC` — string-control word.
    pub idsc: i32,
    /// `COMMON /DSIO/ IDSRT` — record-terminator word.
    pub idsrt: i32,
    /// `COMMON /DSIO/ IDSEB` — end-of-block header.
    pub idseb: i32,
    /// `COMMON /DSIO/ NBUFF` — the buffer length in words.
    pub nbuf: i32,
    /// `COMMON /DSIO/ NWORDS` — the word count, assigned from `N`.
    pub nwords: i32,
    /// `COMMON /DSIO/ LWORDS` — the free-word count.
    pub lwords: i32,
    /// `COMMON /DSIO/ IBLOCK` — the block being filled.
    pub iblock: i32,
    /// `COMMON /DDIOSV/ IFLPOS(2,80)`, column-major: `IFLPOS(i,j)` lives at
    /// `(j-1)*2 + (i-1)`.
    pub iflpos: Vec<i32>,
}

impl WriteState {
    /// A `/DSIO/` image with every word zeroed and `IFLPOS` sized like the
    /// Fortran `COMMON /DDIOSV/`.
    pub fn new() -> Self {
        Self {
            ieor: 0,
            iprvop: 0,
            idsrh: 0,
            idsc: 0,
            idsrt: 0,
            idseb: 0,
            nbuf: 0,
            nwords: 0,
            lwords: 0,
            iblock: 0,
            iflpos: vec![0; 2 * IFLPOS_COLS],
        }
    }

    /// `IFLPOS(i,j)` with 1-based Fortran subscripts.
    ///
    /// # Panics
    ///
    /// Panics if `i` is outside `1..=2` or `j` outside `1..=IFLPOS_COLS`,
    /// which is the same out-of-bounds access the Fortran would make.
    #[inline]
    pub fn iflpos(&self, i: i32, j: i32) -> i32 {
        self.iflpos[((j - 1) as usize) * 2 + ((i - 1) as usize)]
    }

    /// `IFLPOS(i,j) = value` with 1-based Fortran subscripts.
    ///
    /// # Panics
    ///
    /// Panics if `i` is outside `1..=2` or `j` outside `1..=IFLPOS_COLS`.
    #[inline]
    pub fn set_iflpos(&mut self, i: i32, j: i32, value: i32) {
        let k = ((j - 1) as usize) * 2 + ((i - 1) as usize);
        self.iflpos[k] = value;
    }
}

impl Default for WriteState {
    fn default() -> Self {
        Self::new()
    }
}

/// The five DSIOF routines `WRITE` calls, in source order.
pub trait WriteCalls {
    /// `CALL DSMSG( IFLAG )` — emit a DSIOF diagnostic.
    fn dsmsg(&mut self, st: &mut DsiofState, iflag: i32);
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DSWRNB` — write the current block and start a new one.
    fn dswrnb(&mut self, st: &mut DsiofState);
    /// `CALL DSWRT1( IDATA )` — flush a full buffer and continue the write.
    fn dswrt1(&mut self, st: &mut DsiofState, ws: &mut WriteState, idata: &[i32; IDATA_LEN]);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE WRITE ( FILE, IDATA, N, EORFLG )`.
///
/// Appends `n` words of `idata` to the current DSIOF block, flushing the
/// buffer through `DSWRT1` when it does not fit, and closes the record when
/// `eorflg` is non-zero.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state (`INDBAS`, `INDCLR`, `INDCBP`,
///   `NBLOCK`, `IFILEX`, `NAME`, `FCB`, `IBASE`).
/// * `ws` — the `/DSIO/` words and `IFLPOS` the routine reads and writes.
/// * `file` — the `FILE` dummy argument, assigned to `NAME`.
/// * `idata` — the `INTEGER IDATA(2)` dummy argument, 0-based here.
/// * `n` — the `N` dummy argument, assigned to `NWORDS`.
/// * `eorflg` — the `EORFLG` dummy argument, assigned to `IEOR`.
/// * `calls` — the five callees, supplied by the caller.
///
/// The statements are in the exact source order of `mds/write.f`; the
/// `NWORDS` assignment before the `DSMSG(6)` test, the `LWORDS` recompute
/// at label `40` and the `DSWRT1` arm that skips label `70` are preserved
/// verbatim.
pub fn write<S: WriteCalls>(
    st: &mut DsiofState,
    ws: &mut WriteState,
    file: i32,
    idata: &[i32; IDATA_LEN],
    n: i32,
    eorflg: i32,
    calls: &mut S,
) {
    // IEOR   = EORFLG
    ws.ieor = eorflg;
    // NAME   = FILE
    st.name = file;
    // NWORDS = N
    ws.nwords = n;
    // IF ( NWORDS .GE. 0 ) GO TO 10
    if ws.nwords < 0 {
        // CALL DSMSG( 6 )
        calls.dsmsg(st, 6);
    }
    // 10 CALL DSGEFL
    calls.dsgefl(st);

    // IF ( NWORDS .EQ. 0 ) GO TO 25
    if ws.nwords != 0 {
        // IF ( IPRVOP .NE. 0 ) GO TO 20
        if ws.iprvop == 0 {
            // CALL DSMSG( 7 )
            calls.dsmsg(st, 7);
        }
        // 20 IF ( INDCLR .NE. INDCBP ) GO TO 30
        if st.indclr == st.indcbp {
            // IFLPOS( 1,IFILEX ) = FCB( 3, IFILEX )
            let f3 = st.fcb(3, st.ifilex);
            ws.set_iflpos(1, st.ifilex, f3);
            // IFLPOS( 2,IFILEX ) = FCB( 4, IFILEX )
            let f4 = st.fcb(4, st.ifilex);
            ws.set_iflpos(2, st.ifilex, f4);
            // IBASE( INDCLR ) = IDSRH + IDSC
            st.set_ibase(st.indclr, ws.idsrh + ws.idsc);
            // IBLOCK = NBLOCK
            ws.iblock = st.nblock;
            // IBASE( INDBAS + NBUFF + 2 ) = NBLOCK
            st.set_ibase(st.indbas + ws.nbuf + 2, st.nblock);
        } else {
            // 30 IBLOCK = IBASE( INDBAS + NBUFF + 2 )
            ws.iblock = st.ibase[at(st.indbas + ws.nbuf + 2)];
        }

        // 40 LWORDS = NBUFF - ( INDCBP-INDBAS )
        ws.lwords = ws.nbuf - (st.indcbp - st.indbas);
        // IF ( LWORDS .GE. NWORDS ) GO TO 50
        if ws.lwords < ws.nwords {
            // CALL DSWRT1( IDATA )
            calls.dswrt1(st, ws, idata);
            // IBASE( INDBAS + NBUFF + 2 ) = IBLOCK
            st.set_ibase(st.indbas + ws.nbuf + 2, ws.iblock);
            // GO TO 80
            calls.dssdcb(st);
            return;
        }

        // 50 DO 60 I = 1, NWORDS
        //      IBASE( INDCBP + I ) = IDATA( I )
        // 60 CONTINUE
        //
        // A negative NWORDS makes the Fortran loop run zero times, so the
        // Rust loop must not run either; `1..=nwords` is empty for nwords<1.
        for i in 1..=ws.nwords {
            let v = idata[at(i)];
            st.set_ibase(st.indcbp + i, v);
        }
        // IBASE( INDCLR ) = IBASE( INDCLR ) + NWORDS
        let cur = st.ibase[at(st.indclr)];
        st.set_ibase(st.indclr, cur + ws.nwords);
        // INDCBP = INDCBP + NWORDS
        st.indcbp += ws.nwords;
    } else {
        // 25 IF ( INDCBP .NE. INDCLR ) GO TO 70
        if st.indcbp == st.indclr {
            // LWORDS = NBUFF - ( INDCLR - INDBAS ) - 2
            ws.lwords = ws.nbuf - (st.indclr - st.indbas) - 2;
            // IF ( LWORDS .GT. 0 ) GO TO 70
            if ws.lwords <= 0 {
                // IBASE( INDCLR ) = IDSEB
                st.set_ibase(st.indclr, ws.idseb);
                // CALL DSWRNB
                calls.dswrnb(st);
                // IBASE( INDCLR ) = IDSRH + IDSC
                st.set_ibase(st.indclr, ws.idsrh + ws.idsc);
                // IBASE( INDCLR + 1 ) = IDSRT + IDSC + ( INDCLR - INDBAS + 1 )
                st.set_ibase(
                    st.indclr + 1,
                    ws.idsrt + ws.idsc + (st.indclr - st.indbas + 1),
                );
                // INDCBP = INDCBP + 2
                st.indcbp += 2;
                // INDCLR = INDCBP
                st.indclr = st.indcbp;
                // GO TO 80
                calls.dssdcb(st);
                return;
            }
        }
    }

    // ---- label 70: the end-of-record handling --------------------------
    // IF ( IEOR .EQ. 0 ) GO TO 80
    if ws.ieor != 0 {
        // IF ( INDCBP .NE. INDCLR ) GO TO 75
        if st.indcbp == st.indclr {
            // IBASE( INDCBP ) = IDSRH + IDSC
            st.set_ibase(st.indcbp, ws.idsrh + ws.idsc);
            // IFLPOS( 1,IFILEX ) = FCB( 3, IFILEX )
            let f3 = st.fcb(3, st.ifilex);
            ws.set_iflpos(1, st.ifilex, f3);
            // IFLPOS( 2,IFILEX ) = FCB( 4, IFILEX )
            let f4 = st.fcb(4, st.ifilex);
            ws.set_iflpos(2, st.ifilex, f4);
        }
        // 75 IBASE( INDCBP+1 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
        st.set_ibase(
            st.indcbp + 1,
            ws.idsrt + ws.idsc + (st.indclr - st.indbas + 1),
        );
        // INDCBP = INDCBP + 2
        st.indcbp += 2;
        // INDCLR = INDCBP
        st.indclr = st.indcbp;
    }

    // 80 CALL DSSDCB
    calls.dssdcb(st);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::dssdcb::DsiofState;

    /// The `DSGEFL` / `DSMSG` / `DSWRNB` / `DSWRT1` stubs from
    /// `parity/drivers/write.f`, plus the real `DSSDCB` module.
    #[derive(Default)]
    struct DriverCalls {
        msg: Vec<i32>,
        nrt1: i32,
    }

    impl WriteCalls for DriverCalls {
        fn dsmsg(&mut self, _st: &mut DsiofState, iflag: i32) {
            self.msg.push(iflag);
        }

        fn dsgefl(&mut self, st: &mut DsiofState) {
            st.ifilex = 1;
        }

        fn dswrnb(&mut self, st: &mut DsiofState) {
            // The driver's DSWRNB stub: the verbatim body of mds/dswrnb.f,
            // with DBMMGR reduced to its "7000" tail INDBAS = FCB(2,IFILEX).
            st.set_ibase(st.indbas + 4, st.indclr - st.indbas + 1);
            st.indbas = st.fcb(2, st.ifilex);
            st.nblock = st.fcb(4, st.ifilex);
            st.indclr = st.indbas + 5;
            st.set_ibase(st.indbas + 3, st.nblock);
            st.indcbp = st.indclr;
        }

        fn dswrt1(&mut self, _st: &mut DsiofState, _ws: &mut WriteState, _idata: &[i32; 2]) {
            // The driver's DSWRT1 stub: records the call, leaves state alone.
            self.nrt1 += 1;
        }

        fn dssdcb(&mut self, st: &mut DsiofState) {
            crate::mis::dssdcb::dssdcb(st);
        }
    }

    /// `Z8.8` of a 32-bit word, as gfortran prints it.
    fn z8(v: i32) -> String {
        format!("{:08X}", v as u32)
    }

    /// The pinned `/DSIO/` word values the driver sets up.
    fn base_state() -> WriteState {
        let mut ws = WriteState::new();
        ws.idsrh = 0x0000_0000;
        ws.idsc = 0x0000_0000;
        ws.idsrt = 0x0000_0000;
        ws.idseb = 0x0000_0000;
        ws
    }

    #[test]
    fn write_parity() {
        let golden = include_str!("../../../../parity/golden/write.txt");
        let mut out = String::new();

        for case in 1..=10 {
            let mut st = DsiofState::new();
            let mut ws = base_state();
            let mut calls = DriverCalls::default();

            st.indbas = 100;
            st.indclr = 110;
            st.indcbp = 110;
            st.nblock = 7;
            st.ifilex = 1;
            ws.nbuf = 200;
            ws.iprvop = 1;
            ws.ieor = 0;
            ws.iblock = 0;
            ws.lwords = 0;
            ws.nwords = 0;
            st.name = 0;
            st.set_fcb(2, 1, 100);
            st.set_fcb(3, 1, 11);
            st.set_fcb(4, 1, 7);
            st.set_ibase(st.indbas + ws.nbuf + 2, 42);

            let idata = [1001, 1002];
            let mut nw = 2;
            let mut ie = 0;
            let mut ip = 1;

            if case == 2 {
                ip = 0;
            }
            if case == 3 {
                st.indcbp = 120;
            }
            if case == 4 {
                ws.nbuf = 12;
            }
            if case == 5 {
                nw = 0;
                ws.nbuf = 12;
            }
            if case == 6 {
                nw = 0;
            }
            if case == 7 {
                nw = 0;
                st.indcbp = 120;
            }
            if case == 8 {
                nw = 0;
                ie = 1;
            }
            if case == 9 {
                nw = 0;
                ie = 1;
                st.indcbp = 120;
            }
            if case == 10 {
                nw = -1;
            }

            ws.iprvop = ip;
            ws.ieor = ie;

            write(&mut st, &mut ws, 200, &idata, nw, ie, &mut calls);

            out.push_str(&format!(
                "CASE{:2} {:6}{:6}{:6}{:6}{:6}{:6}{:6}{:6}{:6}{:6}{:6}\n",
                case,
                ws.nwords,
                ws.ieor,
                ws.iprvop,
                st.indclr,
                st.indcbp,
                st.indbas,
                ws.nbuf,
                st.nblock,
                ws.iblock,
                ws.lwords,
                st.name
            ));
            out.push_str(&format!(
                "AUX {:6}{:6}{:6}{:6}{:6}\n",
                ws.iflpos(1, 1),
                ws.iflpos(2, 1),
                st.fcb(3, 1),
                st.fcb(4, 1),
                calls.nrt1
            ));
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
            out.push_str("IB  ");
            for i in 100..=130 {
                out.push_str(&format!(" {}", z8(st.ibase[(i - 1) as usize])));
            }
            out.push('\n');
        }

        assert_eq!(out, golden, "WRITE output differs from Fortran golden");
    }
}
