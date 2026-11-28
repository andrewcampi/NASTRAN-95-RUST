//! Port of `mds/endput.f` — close off the string described by `BLOCK(15)`.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE ENDPUT ( BLOCK )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER BLOCK( 15 )
//!         LIM = NBUFF - BLOCK( 3 )*2
//!         NAME = BLOCK( 1 )
//!         CALL DSGEFL
//!         IF ( BLOCK( 7 ) .LE. 0 ) GO TO 10
//!         IF ( BLOCK( 6 ) .GE. BLOCK( 7 ) ) GO TO 5
//!         CALL DSMSG1( BLOCK )
//!         CALL DSMSG( 109 )
//! 5       IBASE( INDCBP+1 ) = IDSSH + BLOCK( 7 )
//!         IBASE( INDCBP+2 ) = BLOCK( 4 )
//!         NWORDS = BLOCK( 11 )
//!         INDCBP = INDCBP + ( BLOCK( 7 )*NWORDS ) + 2
//!         IF ( ( INDCBP-INDBAS ) .GT. LIM ) CALL DSMSG( 108 )
//!         IF ( BLOCK( 3 ) .EQ. 0 ) GO TO 10
//!         IBASE( INDCBP+1 ) = IDSST + BLOCK( 7 )
//!         IBASE( INDCBP+2 ) = BLOCK( 4 ) + BLOCK( 7 ) - 1
//!         INDCBP = INDCBP + 2
//! 10      IF ( BLOCK( 8 ) .NE. 1 ) GO TO 20
//!         IBASE( INDCBP+1 ) = IDSCT + BLOCK( 3 )*MULQ3 + BLOCK( 2 )
//!         IBASE( INDCBP+2 ) = BLOCK( 12 )
//!         IBASE( INDCBP+3 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
//!         IBASE( INDCLR ) = IDSSB + BLOCK( 9 ) + INDCBP-INDCLR+2
//!         INDCBP = INDCBP + 4
//!         INDCLR = INDCBP
//! 20      IF ( BLOCK( 6 ) .NE. BLOCK( 7 ) ) GO TO 50
//!         IF ( BLOCK( 8 ) .NE. 1 ) GO TO 30
//!         IBASE( INDCBP ) = IDSEB
//!         GO TO 40
//! 30      IFLG = BLOCK( 9 )
//!         IF ( IFLG .EQ. IDSX ) GO TO 45
//!         IFLG = IDSP
//!         BLOCK( 9 ) = IDSX
//! 45      IBASE( INDCLR ) = IDSSB + IFLG + ( INDCBP-INDCLR )
//!         IBASE( INDCBP+1 ) = IDSRT + IFLG + ( INDCLR-INDBAS+1 )
//!         IBASE( INDCBP+2 ) = IDSEB
//!         INDCLR = INDCBP + 2
//!         INDCBP = INDCLR
//! 40      CALL DSWRNB
//! 50      FCB( 16, IFILEX ) = FCB( 16, IFILEX ) + 1
//!         FCB( 17, IFILEX ) = FCB( 17, IFILEX ) + BLOCK( 7 )
//!         CALL DSSDCB
//!         RETURN
//!         END
//! ```
//!
//! The `COMMON` blocks (`/DSIO/` and `/DBM/` from `DSIOF.COM`, `/ZZZZZZ/`
//! from `XNSTRN.COM`) are *not* ported as globals. The `/DBM/` and
//! `/ZZZZZZ/` words live in [`DsiofState`]; the `/DSIO/` words `ENDPUT`
//! reads are carried in [`EndputState`]. The five routines `ENDPUT` calls
//! are separate modules and are modelled as the [`EndputCalls`] trait.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `LIM` is computed from `NBUFF` *before* `DSGEFL` runs, and is not
//!   recomputed after the `INDCBP` bump, so the `DSMSG(108)` test uses the
//!   pre-call `NBUFF`.
//! * At label `20` the `BLOCK(8) .EQ. 1` arm writes `IDSEB` at
//!   `IBASE(INDCBP)` and jumps straight to `DSWRNB`; the `INDCLR`/`INDCBP`
//!   pair is *not* advanced on that arm.
//!
//! The Fortran remains the oracle; `parity/golden/endput.txt` is captured
//! from `parity/drivers/endput.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` array.
pub const BLOCK_LEN: usize = 15;

/// 0-based index of the 1-based Fortran element `i` of `BLOCK`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON /DSIO/` words `ENDPUT` reads.
///
/// Only the fields the routine actually touches are modelled; the rest of
/// `/DSIO/` is irrelevant here. All values are `i32` because the Fortran
/// variables are default `INTEGER` and the hex masks are stored as signed
/// two's-complement words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EndputState {
    /// `COMMON /DSIO/ NBUFF` — the buffer length in words.
    pub nbuf: i32,
    /// `COMMON /DSIO/ MULQ3` — the quarter-word multiplier (`2**8`).
    pub mulq3: i32,
    /// `COMMON /DSIO/ IDSSH` — string-header word.
    pub idssh: i32,
    /// `COMMON /DSIO/ IDSST` — string-trailer word.
    pub idsst: i32,
    /// `COMMON /DSIO/ IDSCT` — string-control terminator.
    pub idsct: i32,
    /// `COMMON /DSIO/ IDSRT` — record-terminator word.
    pub idsrt: i32,
    /// `COMMON /DSIO/ IDSC` — string-control word.
    pub idsc: i32,
    /// `COMMON /DSIO/ IDSSB` — string-block header.
    pub idssb: i32,
    /// `COMMON /DSIO/ IDSEB` — end-of-block header.
    pub idseb: i32,
    /// `COMMON /DSIO/ IDSX` — the "last call" interim flag.
    pub idsx: i32,
    /// `COMMON /DSIO/ IDSP` — the "intermediate call" interim flag.
    pub idsp: i32,
}

impl EndputState {
    /// Build the `/DSIO/` image `ENDPUT` reads from a `DSIODD` state.
    ///
    /// `DSIODD` is the routine that initialises these words in the baseline,
    /// so this is the faithful way to get the pinned values. `NBUFF` is the
    /// exception: `DSIODD` does not touch it — it is set by the buffer
    /// manager — so the caller supplies it.
    pub fn from_dsiodd(s: &crate::mis::dsiodd::DsioddState, nbuf: i32) -> Self {
        Self {
            nbuf,
            mulq3: s.mulq3,
            idssh: s.idssh,
            idsst: s.idsst,
            idsct: s.idsct,
            idsrt: s.idsrt,
            idsc: s.idsc,
            idssb: s.idssb,
            idseb: s.idseb,
            idsx: s.idsx,
            idsp: s.idsp,
        }
    }
}

/// The five DSIOF routines `ENDPUT` calls, in source order.
pub trait EndputCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DSMSG1( BLOCK )` — emit the `BLOCK` image with a diagnostic.
    fn dsmsg1(&mut self, st: &mut DsiofState, block: &[i32; BLOCK_LEN]);
    /// `CALL DSMSG( IFLAG )` — emit a DSIOF diagnostic.
    fn dsmsg(&mut self, st: &mut DsiofState, iflag: i32);
    /// `CALL DSWRNB` — write the current block and start a new one.
    fn dswrnb(&mut self, st: &mut DsiofState);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE ENDPUT ( BLOCK )`.
///
/// Closes off the string described by `block` and updates the dataset
/// control block.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state (`INDBAS`, `INDCLR`, `INDCBP`,
///   `NBLOCK`, `IFILEX`, `NAME`, `FCB`, `IBASE`).
/// * `es` — the `/DSIO/` words the routine reads.
/// * `block` — the `INTEGER BLOCK(15)` dummy argument, 0-based here.
/// * `calls` — the five callees, supplied by the caller.
///
/// The statements are in the exact source order of `mds/endput.f`; the
/// `LIM` snapshot before `DSGEFL`, the `INDCBP` bump before the `DSMSG(108)`
/// test and the label-`20` `IDSEB` arm that skips the pointer advance are
/// preserved verbatim.
pub fn endput<S: EndputCalls>(
    st: &mut DsiofState,
    es: &EndputState,
    block: &mut [i32; BLOCK_LEN],
    calls: &mut S,
) {
    // LIM = NBUFF - BLOCK( 3 )*2
    let lim = es.nbuf - block[at(3)] * 2;
    // NAME = BLOCK( 1 )
    st.name = block[at(1)];
    // CALL DSGEFL
    calls.dsgefl(st);

    // IF ( BLOCK( 7 ) .LE. 0 ) GO TO 10
    if block[at(7)] > 0 {
        // IF ( BLOCK( 6 ) .GE. BLOCK( 7 ) ) GO TO 5
        if block[at(6)] < block[at(7)] {
            // CALL DSMSG1( BLOCK )
            calls.dsmsg1(st, block);
            // CALL DSMSG( 109 )
            calls.dsmsg(st, 109);
        }
        // 5 IBASE( INDCBP+1 ) = IDSSH + BLOCK( 7 )
        st.set_ibase(st.indcbp + 1, es.idssh + block[at(7)]);
        // IBASE( INDCBP+2 ) = BLOCK( 4 )
        st.set_ibase(st.indcbp + 2, block[at(4)]);
        // NWORDS = BLOCK( 11 )
        let nwords = block[at(11)];
        // INDCBP = INDCBP + ( BLOCK( 7 )*NWORDS ) + 2
        st.indcbp = st.indcbp + (block[at(7)] * nwords) + 2;
        // IF ( ( INDCBP-INDBAS ) .GT. LIM ) CALL DSMSG( 108 )
        if st.indcbp - st.indbas > lim {
            calls.dsmsg(st, 108);
        }
        // IF ( BLOCK( 3 ) .EQ. 0 ) GO TO 10
        if block[at(3)] != 0 {
            // IBASE( INDCBP+1 ) = IDSST + BLOCK( 7 )
            st.set_ibase(st.indcbp + 1, es.idsst + block[at(7)]);
            // IBASE( INDCBP+2 ) = BLOCK( 4 ) + BLOCK( 7 ) - 1
            st.set_ibase(st.indcbp + 2, block[at(4)] + block[at(7)] - 1);
            // INDCBP = INDCBP + 2
            st.indcbp += 2;
        }
    }

    // ---- label 10: the string-control word ----------------------------
    // IF ( BLOCK( 8 ) .NE. 1 ) GO TO 20
    if block[at(8)] == 1 {
        // IBASE( INDCBP+1 ) = IDSCT + BLOCK( 3 )*MULQ3 + BLOCK( 2 )
        st.set_ibase(
            st.indcbp + 1,
            es.idsct + block[at(3)] * es.mulq3 + block[at(2)],
        );
        // IBASE( INDCBP+2 ) = BLOCK( 12 )
        st.set_ibase(st.indcbp + 2, block[at(12)]);
        // IBASE( INDCBP+3 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
        st.set_ibase(
            st.indcbp + 3,
            es.idsrt + es.idsc + (st.indclr - st.indbas + 1),
        );
        // IBASE( INDCLR ) = IDSSB + BLOCK( 9 ) + INDCBP-INDCLR+2
        st.set_ibase(
            st.indclr,
            es.idssb + block[at(9)] + st.indcbp - st.indclr + 2,
        );
        // INDCBP = INDCBP + 4
        st.indcbp += 4;
        // INDCLR = INDCBP
        st.indclr = st.indcbp;
    }

    // ---- label 20: close the string -----------------------------------
    // IF ( BLOCK( 6 ) .NE. BLOCK( 7 ) ) GO TO 50
    if block[at(6)] == block[at(7)] {
        // IF ( BLOCK( 8 ) .NE. 1 ) GO TO 30
        if block[at(8)] == 1 {
            // IBASE( INDCBP ) = IDSEB
            st.set_ibase(st.indcbp, es.idseb);
        } else {
            // 30 IFLG = BLOCK( 9 )
            let mut iflg = block[at(9)];
            // IF ( IFLG .EQ. IDSX ) GO TO 45
            if iflg != es.idsx {
                // IFLG = IDSP
                iflg = es.idsp;
                // BLOCK( 9 ) = IDSX
                block[at(9)] = es.idsx;
            }
            // 45 IBASE( INDCLR ) = IDSSB + IFLG + ( INDCBP-INDCLR )
            st.set_ibase(st.indclr, es.idssb + iflg + (st.indcbp - st.indclr));
            // IBASE( INDCBP+1 ) = IDSRT + IFLG + ( INDCLR-INDBAS+1 )
            st.set_ibase(
                st.indcbp + 1,
                es.idsrt + iflg + (st.indclr - st.indbas + 1),
            );
            // IBASE( INDCBP+2 ) = IDSEB
            st.set_ibase(st.indcbp + 2, es.idseb);
            // INDCLR = INDCBP + 2
            st.indclr = st.indcbp + 2;
            // INDCBP = INDCLR
            st.indcbp = st.indclr;
        }
        // 40 CALL DSWRNB
        calls.dswrnb(st);
    }

    // ---- label 50: the dataset control block --------------------------
    // FCB( 16, IFILEX ) = FCB( 16, IFILEX ) + 1
    let f16 = st.fcb(16, st.ifilex) + 1;
    st.set_fcb(16, st.ifilex, f16);
    // FCB( 17, IFILEX ) = FCB( 17, IFILEX ) + BLOCK( 7 )
    let f17 = st.fcb(17, st.ifilex) + block[at(7)];
    st.set_fcb(17, st.ifilex, f17);
    // CALL DSSDCB
    calls.dssdcb(st);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::dsiodd::DsioddState;
    use crate::mis::dssdcb::DsiofState;

    /// The `DSGEFL` / `DSMSG1` / `DSMSG` / `DSWRNB` stubs from
    /// `parity/drivers/endput.f`, plus the real `DSSDCB` module.
    struct DriverCalls {
        /// `COMMON /DRVMSG/ MSG(8), NMSG` — the `DSMSG` flags, in order.
        msg: Vec<i32>,
        /// `COMMON /DRVM1/ MSG1B(15), NMSG1` — the last `DSMSG1` image.
        msg1b: [i32; BLOCK_LEN],
        /// `NMSG1` — how many times `DSMSG1` was called.
        nmsg1: i32,
    }

    impl DriverCalls {
        fn new() -> Self {
            DriverCalls {
                msg: Vec::new(),
                msg1b: [0; BLOCK_LEN],
                nmsg1: 0,
            }
        }
    }

    impl EndputCalls for DriverCalls {
        fn dsgefl(&mut self, st: &mut DsiofState) {
            // The driver's stub: IFILEX = 1.
            st.ifilex = 1;
        }

        fn dsmsg1(&mut self, _st: &mut DsiofState, block: &[i32; BLOCK_LEN]) {
            self.nmsg1 += 1;
            self.msg1b = *block;
        }

        fn dsmsg(&mut self, _st: &mut DsiofState, iflag: i32) {
            self.msg.push(iflag);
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

        fn dssdcb(&mut self, st: &mut DsiofState) {
            crate::mis::dssdcb::dssdcb(st);
        }
    }

    /// `Z8.8` of a signed `INTEGER` word, as gfortran prints it.
    fn z8(v: i32) -> String {
        format!("{:08X}", v as u32)
    }

    /// Emits exactly the text `parity/drivers/endput.f` writes.
    fn driver_output() -> String {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut out = String::new();

        for case in 1..=7i32 {
            let mut st = DsiofState::new();
            let mut calls = DriverCalls::new();

            // ---- per-case state ---------------------------------------
            st.indbas = 100;
            st.indclr = 110;
            st.indcbp = 120;
            st.nblock = 7;
            st.ifilex = 1;
            let mut nbuf = 200;
            st.set_fcb(2, 1, 100);
            st.set_fcb(4, 1, 7);
            st.set_fcb(16, 1, 40);
            st.set_fcb(17, 1, 400);

            let mut block = [0i32; BLOCK_LEN];
            block[at(1)] = 200;
            block[at(2)] = 1;
            block[at(3)] = 2;
            block[at(4)] = 5;
            block[at(6)] = 0;
            block[at(7)] = 0;
            block[at(8)] = 0;
            block[at(9)] = 0x000C_0000;
            block[at(11)] = 2;
            block[at(12)] = 9;

            match case {
                2 => {
                    block[at(6)] = 3;
                    block[at(7)] = 3;
                    block[at(8)] = 1;
                }
                3 => {
                    block[at(6)] = 5;
                    block[at(7)] = 3;
                }
                4 => {
                    block[at(6)] = 2;
                    block[at(7)] = 3;
                }
                5 => {
                    block[at(3)] = 0;
                    block[at(6)] = 3;
                    block[at(7)] = 3;
                }
                6 => {
                    block[at(6)] = 3;
                    block[at(7)] = 3;
                    block[at(9)] = 0x00EE_0000;
                }
                7 => {
                    block[at(6)] = 3;
                    block[at(7)] = 3;
                    nbuf = 30;
                }
                _ => {}
            }

            let es = EndputState::from_dsiodd(&dsiodd, nbuf);

            out.push_str(&format!(
                "CASE{:2} {:6}{:6}{:6} {} {:6}\n",
                case,
                block[at(6)],
                block[at(7)],
                block[at(8)],
                z8(block[at(9)]),
                nbuf
            ));

            endput(&mut st, &es, &mut block, &mut calls);

            out.push_str(&format!(
                "OUT {:8}{:8}{:8}{:8}{:8}{:8}{:8}\n",
                st.indbas,
                st.indclr,
                st.indcbp,
                st.nblock,
                st.ifilex,
                st.fcb(16, 1),
                st.fcb(17, 1)
            ));
            // FORMAT('MSG ',Z8.8,1X,I2,1X,8I6): the 1X before the first
            // I6 is only emitted when at least one flag is present.
            let mut msg_line = format!("MSG {} {:2}", z8(block[at(9)]), calls.msg.len());
            for m in &calls.msg {
                msg_line.push_str(&format!(" {:6}", m));
            }
            out.push_str(&msg_line);
            out.push('\n');
            let mut m1 = format!("M1  {:2} ", calls.nmsg1);
            for v in calls.msg1b.iter() {
                m1.push_str(&format!("{:8}", v));
            }
            out.push_str(&m1);
            out.push('\n');
            let mut ib = String::from("IB  ");
            for j in 100..=130 {
                ib.push(' ');
                ib.push_str(&z8(st.ibase(j)));
            }
            out.push_str(&ib);
            out.push('\n');
        }
        out
    }

    #[test]
    fn endput_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("endput_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/endput.txt");
        assert_eq!(got, want, "ENDPUT output differs from Fortran golden");
    }
}
