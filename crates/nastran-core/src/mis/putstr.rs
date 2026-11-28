//! Port of `mds/putstr.f` — set up the I/O matrix control table for a write.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE PUTSTR ( BLOCK )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER BLOCK( 15 ), IDIV( 4 )
//!         DATA    IDIV / 1, 2, 1, 2 /
//!         NAME = BLOCK( 1 )
//!         CALL DSGEFL
//!         LIM  = INDBAS + NBUFF + 2
//!         IF ( BLOCK( 8 ) .EQ. -1 ) GO TO 10
//!         NWORDS = BLOCK( 11 )
//!         IFLG = BLOCK( 9 )
//!         GO TO 30
//!    10   NWORDS = NWRDEL( BLOCK( 2 ) )
//!         BLOCK( 14 ) = IDIV( BLOCK( 2 ) )
//!         BLOCK( 11 ) = NWORDS
//!         BLOCK(  8 ) = 0
//!         BLOCK(  9 ) = IDSC
//!         IFLG = IDSC
//!         IF ( ( LIM-INDCBP-6-BLOCK(3)*2 ).GE. NWORDS ) GO TO 20
//!         IBASE( INDCBP ) = IDSEB
//!         CALL DSWRNB
//!         LIM  = INDBAS + NBUFF + 2
//!    20   IBASE( INDCBP+1 ) = IDSCH +  BLOCK( 3 )*MULQ3 + BLOCK( 2 )
//!         IBASE( INDCBP+2 ) = BLOCK( 12 )
//!         INDCBP = INDCBP + 2
//!    30   NLR = IABS( MOD( INDCBP+2, BLOCK( 14 ) ) )
//!         NELM = ( LIM - INDCBP - NLR - 6 - BLOCK( 3 )*2 ) / NWORDS
//!         IF ( NELM .GE. 1 ) GO TO 50
//!         IFLG = BLOCK( 9 )
//!         IF ( IFLG .EQ. IDSX ) GO TO 40
//!         IFLG = IDSP
//!         BLOCK( 9 ) = IDSX
//!    40   IBASE( INDCLR ) = IDSSB + IFLG + ( INDCBP - INDCLR )
//!         IBASE( INDCBP + 1 ) = IDSRT + IFLG + ( INDCLR-INDBAS+1 )
//!         IBASE( INDCBP + 2 ) = IDSEB
//!         INDCLR = INDCBP + 2
//!         CALL DSWRNB
//!         LIM  = INDBAS + NBUFF + 2
//!         GO TO 30
//!    50   BLOCK( 6 ) = NELM
//!         BLOCK( 7 ) = 0
//!         BLOCK( 5 ) = ( INDCBP+NLR+2 ) / BLOCK( 14 ) + 1
//!         IF ( NLR .EQ. 0 ) GO TO 70
//!         IBASE( INDCBP + 1 ) = IDSSD
//!         INDCBP = INDCBP + 1
//!    70   CALL DSSDCB
//!         RETURN
//!         END
//! ```
//!
//! `BLOCK` is the 15-word I/O matrix control table documented in the
//! source header. The `/DBM/` and `/ZZZZZZ/` words live in [`DsiofState`];
//! the `/DSIO/` words `PUTSTR` reads are carried in [`PutstrState`]. The
//! three routines it calls are separate modules and are modelled as the
//! [`PutstrCalls`] trait.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `IDIV` is `DATA`-initialised to `1, 2, 1, 2`, so `BLOCK(14)` is the
//!   element-width divisor for the element type in `BLOCK(2)`.
//! * The label-`30` block is a loop: when `NELM` comes out below one the
//!   routine flushes the buffer with `DSWRNB` and retries. The port keeps
//!   the same `GO TO 30` so a caller that cannot make progress loops
//!   exactly as the Fortran does.
//!
//! The Fortran remains the oracle; `parity/golden/putstr.txt` is captured
//! from `parity/drivers/putstr.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// Number of `INTEGER` words in the Fortran `IDIV(4)` local.
pub const IDIV_LEN: usize = 4;

/// `DATA IDIV / 1, 2, 1, 2 /` — the element-width divisor per element type.
pub const IDIV: [i32; IDIV_LEN] = [1, 2, 1, 2];

/// 0-based index of the 1-based Fortran element `i` of `BLOCK`.
#[inline]
fn blk(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON /DSIO/` words `PUTSTR` reads.
///
/// `DSIODD` sets the `IDS*` markers and `NWRDEL`; `NBUFF` is set by
/// `QOPEN`. Only the members `PUTSTR` touches are modelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PutstrState {
    /// `COMMON /DSIO/ NBUFF` — the buffer length in words.
    pub nbuff: i32,
    /// `COMMON /DSIO/ MULQ3` — `2**8`, the quarter-3 multiplier.
    pub mulq3: i32,
    /// `COMMON /DSIO/ IDSX` — the "last call" interim marker.
    pub idsx: i32,
    /// `COMMON /DSIO/ IDSP` — the "intermediate" interim marker.
    pub idsp: i32,
    /// `COMMON /DSIO/ IDSC` — the "first call" interim marker.
    pub idsc: i32,
    /// `COMMON /DSIO/ IDSRT` — the record-trailer marker.
    pub idsrt: i32,
    /// `COMMON /DSIO/ IDSSB` — the string-begin marker.
    pub idssb: i32,
    /// `COMMON /DSIO/ IDSCH` — the string-header marker.
    pub idsch: i32,
    /// `COMMON /DSIO/ IDSSD` — the string-end marker.
    pub idssd: i32,
    /// `COMMON /DSIO/ IDSEB` — the end-of-block marker.
    pub idseb: i32,
    /// `COMMON /DSIO/ NWRDEL(4)` — words per element, by element type.
    pub nwrdel: [i32; 4],
}

impl PutstrState {
    /// The `/DSIO/` image `DSIODD` leaves behind.
    ///
    /// The `IDS*` markers and `NWRDEL` are the `DSIODD` assignments; `NBUFF`
    /// is the value `QOPEN` computes for `ISYSBF = 1000`.
    pub fn new() -> Self {
        Self {
            nbuff: 996,
            mulq3: 1 << 8,
            idsx: 0x00EE_0000,
            idsp: 0x000E_0000,
            idsc: 0x000C_0000,
            idsrt: 0x7700_0000,
            idssb: 0x2200_0000,
            idsch: 0x3B00_0000,
            idssd: 0xDD00_0000_u32 as i32,
            idseb: 0xEB00_0000_u32 as i32,
            nwrdel: [1, 2, 2, 4],
        }
    }
}

impl Default for PutstrState {
    fn default() -> Self {
        Self::new()
    }
}

/// The three routines `PUTSTR` calls, in source order.
pub trait PutstrCalls {
    /// `CALL DSGEFL` — load `/DBM/` from the file-control block of `NAME`.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DSWRNB` — flush the current buffer and start a new block.
    fn dswrnb(&mut self, st: &mut DsiofState);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE PUTSTR ( BLOCK )`.
///
/// Prepares the I/O matrix control table `block` for a write: on the first
/// call for a column (`block[7] == -1`) it derives the element width from
/// the element type, writes the string header, and computes how many
/// elements fit in the remaining buffer. On later calls it reuses the width
/// already recorded in `block[10]`.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state.
/// * `ps` — the `/DSIO/` words.
/// * `block` — the `INTEGER BLOCK(15)` dummy argument, 0-based here.
/// * `calls` — the three callees, supplied by the caller.
///
/// The statements are in the exact source order of `mds/putstr.f`. The
/// label-`30` retry loop is a `loop` so the `GO TO 30` after the flush is
/// preserved rather than unrolled.
pub fn putstr<S: PutstrCalls>(
    st: &mut DsiofState,
    ps: &PutstrState,
    block: &mut [i32; BLOCK_LEN],
    calls: &mut S,
) {
    // NAME = BLOCK( 1 )
    st.name = block[blk(1)];
    // CALL DSGEFL
    calls.dsgefl(st);
    // LIM = INDBAS + NBUFF + 2
    let mut lim = st.indbas + ps.nbuff + 2;

    // NWORDS is the one local the two entry arms disagree on.
    let nwords: i32;

    // IF ( BLOCK( 8 ) .EQ. -1 ) GO TO 10
    if block[blk(8)] == -1 {
        // 10 NWORDS = NWRDEL( BLOCK( 2 ) )
        nwords = ps.nwrdel[blk(block[blk(2)])];
        // BLOCK( 14 ) = IDIV( BLOCK( 2 ) )
        block[blk(14)] = IDIV[blk(block[blk(2)])];
        // BLOCK( 11 ) = NWORDS
        block[blk(11)] = nwords;
        // BLOCK(  8 ) = 0
        block[blk(8)] = 0;
        // BLOCK(  9 ) = IDSC
        block[blk(9)] = ps.idsc;
        // IF ( ( LIM-INDCBP-6-BLOCK(3)*2 ) .GE. NWORDS ) GO TO 20
        if lim - st.indcbp - 6 - block[blk(3)] * 2 < nwords {
            // IBASE( INDCBP ) = IDSEB
            st.set_ibase(st.indcbp, ps.idseb);
            // CALL DSWRNB
            calls.dswrnb(st);
            // LIM = INDBAS + NBUFF + 2
            lim = st.indbas + ps.nbuff + 2;
        }
        // 20 IBASE( INDCBP+1 ) = IDSCH + BLOCK(3)*MULQ3 + BLOCK(2)
        st.set_ibase(
            st.indcbp + 1,
            ps.idsch + block[blk(3)] * ps.mulq3 + block[blk(2)],
        );
        // IBASE( INDCBP+2 ) = BLOCK( 12 )
        st.set_ibase(st.indcbp + 2, block[blk(12)]);
        // INDCBP = INDCBP + 2
        st.indcbp += 2;
    } else {
        // NWORDS = BLOCK( 11 )
        nwords = block[blk(11)];
    }

    // 30 ... the retry loop
    loop {
        // NLR = IABS( MOD( INDCBP+2, BLOCK( 14 ) ) )
        let nlr = (st.indcbp + 2).rem_euclid(block[blk(14)]).abs();
        // NELM = ( LIM - INDCBP - NLR - 6 - BLOCK( 3 )*2 ) / NWORDS
        let nelm = (lim - st.indcbp - nlr - 6 - block[blk(3)] * 2) / nwords;
        // IF ( NELM .GE. 1 ) GO TO 50
        if nelm >= 1 {
            // 50 BLOCK( 6 ) = NELM
            block[blk(6)] = nelm;
            // BLOCK( 7 ) = 0
            block[blk(7)] = 0;
            // BLOCK( 5 ) = ( INDCBP+NLR+2 ) / BLOCK( 14 ) + 1
            block[blk(5)] = (st.indcbp + nlr + 2) / block[blk(14)] + 1;
            // IF ( NLR .EQ. 0 ) GO TO 70
            if nlr != 0 {
                // IBASE( INDCBP + 1 ) = IDSSD
                st.set_ibase(st.indcbp + 1, ps.idssd);
                // INDCBP = INDCBP + 1
                st.indcbp += 1;
            }
            // 70 CALL DSSDCB
            calls.dssdcb(st);
            // RETURN
            return;
        }

        // IFLG = BLOCK( 9 )
        let mut iflg = block[blk(9)];
        // IF ( IFLG .EQ. IDSX ) GO TO 40
        if iflg != ps.idsx {
            // IFLG = IDSP
            iflg = ps.idsp;
            // BLOCK( 9 ) = IDSX
            block[blk(9)] = ps.idsx;
        }
        // 40 IBASE( INDCLR ) = IDSSB + IFLG + ( INDCBP - INDCLR )
        st.set_ibase(st.indclr, ps.idssb + iflg + (st.indcbp - st.indclr));
        // IBASE( INDCBP + 1 ) = IDSRT + IFLG + ( INDCLR-INDBAS+1 )
        st.set_ibase(
            st.indcbp + 1,
            ps.idsrt + iflg + (st.indclr - st.indbas + 1),
        );
        // IBASE( INDCBP + 2 ) = IDSEB
        st.set_ibase(st.indcbp + 2, ps.idseb);
        // INDCLR = INDCBP + 2
        st.indclr = st.indcbp + 2;
        // CALL DSWRNB
        calls.dswrnb(st);
        // LIM = INDBAS + NBUFF + 2
        lim = st.indbas + ps.nbuff + 2;
        // GO TO 30
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `DSGEFL` / `DSWRNB` stubs from `parity/drivers/putstr.f`, plus
    /// the real `DSSDCB`.
    struct DriverCalls {
        gebas: i32,
        gecbp: i32,
        gecir: i32,
        gefil: i32,
        geblk: i32,
        nwr: i32,
    }

    impl DriverCalls {
        fn new(gebas: i32, gecbp: i32, gecir: i32) -> Self {
            Self {
                gebas,
                gecbp,
                gecir,
                gefil: 1,
                geblk: 1,
                nwr: 0,
            }
        }
    }

    impl PutstrCalls for DriverCalls {
        fn dsgefl(&mut self, st: &mut DsiofState) {
            // The driver's DSGEFL stub loads /DBM/ from the fixed table.
            st.ifilex = self.gefil;
            st.indbas = self.gebas;
            st.indcbp = self.gecbp;
            st.indclr = self.gecir;
            st.nblock = self.geblk;
            st.lasnam = st.name;
        }

        fn dswrnb(&mut self, st: &mut DsiofState) {
            // The real mds/dswrnb.f body, with DBMMGR(4) reduced to the one
            // FCB(4,IFILEX) read PUTSTR depends on.
            self.nwr += 1;
            let v = st.indclr - st.indbas + 1;
            st.set_ibase(st.indbas + 4, v);
            st.nblock = st.fcb(4, st.ifilex);
            st.indclr = st.indbas + 5;
            st.set_ibase(st.indbas + 3, st.nblock);
            st.indcbp = st.indclr;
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
    fn putstr_parity() {
        let golden = include_str!("../../../../parity/golden/putstr.txt");
        let mut out = String::new();

        for case in 1..=6 {
            let mut st = DsiofState::new();
            let ps = PutstrState::new();
            let mut block = [0_i32; BLOCK_LEN];

            st.ifilex = 1;
            st.nblock = 0;

            let (gebas, gecbp, gecir) = match case {
                1 => (201, 205, 205),
                2 => (201, 1190, 1190),
                4 | 5 => (201, 1190, 1195),
                6 => (201, 204, 204),
                _ => (201, 206, 206),
            };
            let mut calls = DriverCalls::new(gebas, gecbp, gecir);

            block[blk(1)] = 300;
            block[blk(2)] = 1;
            block[blk(3)] = 0;
            block[blk(12)] = 7;
            block[blk(13)] = 1;

            match case {
                1 => {
                    block[blk(8)] = -1;
                    block[blk(2)] = 2;
                }
                2 => {
                    block[blk(8)] = -1;
                    block[blk(2)] = 4;
                }
                3 => {
                    block[blk(8)] = 0;
                    block[blk(9)] = ps.idsc;
                    block[blk(11)] = 3;
                    block[blk(14)] = 3;
                }
                4 => {
                    block[blk(8)] = 0;
                    block[blk(9)] = ps.idsx;
                    block[blk(11)] = 3;
                    block[blk(14)] = 6;
                }
                5 => {
                    block[blk(8)] = 0;
                    block[blk(9)] = ps.idsc;
                    block[blk(11)] = 3;
                    block[blk(14)] = 6;
                }
                6 => {
                    block[blk(8)] = 0;
                    block[blk(9)] = ps.idsc;
                    block[blk(11)] = 3;
                    block[blk(14)] = 1;
                }
                _ => unreachable!(),
            }

            putstr(&mut st, &ps, &mut block, &mut calls);

            out.push_str(&format!(
                "CASE{:2} {:8}{:8}{:8}{:8}{:8}{:8}\n",
                case, st.indbas, st.indcbp, st.indclr, st.nblock, st.ifilex, calls.nwr
            ));
            out.push_str("BLK ");
            for i in 1..=BLOCK_LEN {
                out.push_str(&format!(" {}", z8(block[blk(i as i32)])));
            }
            out.push('\n');
            out.push_str("IB  ");
            for i in 201..=215 {
                out.push_str(&format!(" {}", z8(st.ibase(i))));
            }
            out.push('\n');
            out.push_str("IBH ");
            for i in 1185..=1200 {
                out.push_str(&format!(" {}", z8(st.ibase(i))));
            }
            out.push('\n');
        }

        assert_eq!(out, golden, "PUTSTR output differs from Fortran golden");
    }
}
