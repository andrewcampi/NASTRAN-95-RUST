//! Port of `mds/getstr.f` — read the next DSIOF string header into `BLOCK(15)`.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE GETSTR ( *, BLOCK )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER BLOCK( 15 )
//!         IRETRN = 0
//!         NAME   = BLOCK( 1 )
//!         CALL DSGEFL
//!         IF ( BLOCK( 8 ) .NE. -1 ) GO TO 100
//! 10      IF ( ( INDCLR-INDBAS+1 ) .GT. LCW ) CALL DSMSG( 113 )
//!         ID = IAND( IBASE( INDCLR ), MASKQ1 )
//!         IF ( ID .EQ. IDSSB ) GO TO 30
//!         IF ( ID .EQ. IDSEB ) GO TO 20
//!         CALL DSMSG ( 110 )
//! 20      CALL DSRDNB
//!         GO TO 10
//! 30      ID = IAND( IBASE( INDCBP+1 ), MASKQ1 )
//!         IF ( ID .EQ. IDSCH ) GO TO 40
//!         CALL DSMSG1( BLOCK )
//!         CALL DSMSG( 111 )
//! 40      CONTINUE
//!         INDCBP = INDCBP + 1
//!         CALL DSPRCL( BLOCK )
//!         INDCBP = INDCBP + 2
//!         BLOCK( 8 ) = 0
//! 100     ID = IAND( IBASE( INDCBP ), MASKQ1 )
//!         INDCBP = INDCBP + 1
//!         IF ( ID .EQ. IDSSH ) GO TO 130
//!         IF ( ID .EQ. IDSSD ) GO TO 100
//!         IF ( ID .EQ. IDSCT ) GO TO 120
//!         IF ( ID .EQ. IDSSE ) GO TO 110
//!         IF ( ID .EQ. IDSRT ) GO TO 110
//!         CALL DSMSG ( 112 )
//! 110     CALL DSRDNB
//!         INDCBP = INDCBP + 1
//!         GO TO 100
//! 120     CALL DSSKRC
//!         BLOCK( 6 ) = 0
//!         BLOCK( 8 ) = 1
//!         IRETRN     = 1
//!         GO TO 7000
//! 130     BLOCK( 4 ) = IBASE( INDCBP )
//!         BLOCK( 6 ) = IAND( IBASE( INDCBP-1 ), MASKH2 )
//!         INDCBP     = INDCBP + 1
//!         BLOCK( 5 ) = ( INDCBP-1 ) / BLOCK( 14 ) + 1
//! 7000    CALL DSSDCB
//!         IF ( IRETRN .EQ. 1 ) RETURN 1
//!         RETURN
//!         END
//! ```
//!
//! The `COMMON` blocks (`/DSIO/` and `/DBM/` from `DSIOF.COM`, `/ZZZZZZ/`
//! from `XNSTRN.COM`) are *not* ported as globals. The `/DBM/` and
//! `/ZZZZZZ/` words live in [`DsiofState`]; the `/DSIO/` words `GETSTR`
//! reads are carried in [`GetstrState`]. The seven routines `GETSTR` calls
//! are separate modules and are modelled as the [`GetstrCalls`] trait.
//!
//! The alternate return is modelled as the `bool` returned by [`getstr`]:
//! `true` means the Fortran `RETURN 1` arm was taken.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `IBASE` is 1-based in the oracle, so `IBASE(INDCBP)` is
//!   `ibase[indcbp - 1]`. The accessors on [`DsiofState`] take the 1-based
//!   subscript, so the transcription reads like the Fortran.
//! * At label `100` the oracle bumps `INDCBP` *before* it branches, so the
//!   word that terminates the walk is `IBASE(INDCBP)` of the *next* pass,
//!   and `BLOCK(4)` is read from the already-bumped `INDCBP`. The order is
//!   preserved verbatim below.
//!
//! The Fortran remains the oracle; `parity/golden/getstr.txt` is captured
//! from `parity/drivers/getstr.f` built against the pinned baseline.

use crate::mis::dssdcb::DsiofState;
use crate::mis::dsiodd::DsioddState;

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

/// The `COMMON /DSIO/` words `GETSTR` reads.
///
/// Only the fields the routine actually touches are modelled; the rest of
/// `/DSIO/` is irrelevant here. All values are `i32` because the Fortran
/// variables are default `INTEGER` and the hex masks are stored as signed
/// two's-complement words.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetstrState {
    /// `COMMON /DSIO/ LCW` — the current block's word count.
    pub lcw: i32,
    /// `COMMON /DSIO/ MASKQ1` — the high-byte mask used to read an ID.
    pub maskq1: i32,
    /// `COMMON /DSIO/ MASKH2` — the low-half mask used for `BLOCK(6)`.
    pub maskh2: i32,
    /// `COMMON /DSIO/ IDSSB` — string-block header.
    pub idssb: i32,
    /// `COMMON /DSIO/ IDSEB` — end-of-block header.
    pub idseb: i32,
    /// `COMMON /DSIO/ IDSCH` — string-control header.
    pub idsch: i32,
    /// `COMMON /DSIO/ IDSSH` — string-header word.
    pub idssh: i32,
    /// `COMMON /DSIO/ IDSSD` — string-skip word.
    pub idssd: i32,
    /// `COMMON /DSIO/ IDSCT` — string-control terminator.
    pub idsct: i32,
    /// `COMMON /DSIO/ IDSSE` — string-end word.
    pub idsse: i32,
    /// `COMMON /DSIO/ IDSRT` — record-terminator word.
    pub idsrt: i32,
}

impl GetstrState {
    /// Build the `/DSIO/` image `GETSTR` reads from a `DSIODD` state.
    ///
    /// `DSIODD` is the routine that initialises these words in the baseline,
    /// so this is the faithful way to get the pinned values. `LCW` is the
    /// exception: `DSIODD` does not touch it — it is set by the block reader
    /// — so the caller supplies it.
    pub fn from_dsiodd(s: &DsioddState, lcw: i32) -> Self {
        Self {
            lcw,
            maskq1: s.maskq1,
            maskh2: s.maskh2,
            idssb: s.idssb,
            idseb: s.idseb,
            idsch: s.idsch,
            idssh: s.idssh,
            idssd: s.idssd,
            idsct: s.idsct,
            idsse: s.idsse,
            idsrt: s.idsrt,
        }
    }
}

/// The seven DSIOF routines `GETSTR` calls, in source order.
pub trait GetstrCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState, iretrn: &mut i32);
    /// `CALL DSMSG( IFLAG )` — emit a DSIOF diagnostic.
    fn dsmsg(&mut self, st: &mut DsiofState, iflag: i32);
    /// `CALL DSRDNB` — read the next block.
    fn dsrdnb(&mut self, st: &mut DsiofState);
    /// `CALL DSMSG1( BLOCK )` — emit the `BLOCK` image with a diagnostic.
    fn dsmsg1(&mut self, st: &mut DsiofState, block: &[i32; BLOCK_LEN]);
    /// `CALL DSSKRC` — skip the rest of the current record.
    fn dsskrc(&mut self, st: &mut DsiofState);
    /// `CALL DSPRCL( BLOCK )` — unpack the block header into `BLOCK`.
    fn dsprcl(&mut self, st: &mut DsiofState, block: &mut [i32; BLOCK_LEN]);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE GETSTR ( *, BLOCK )`.
///
/// Reads the next DSIOF string header into `block` and returns `true` when
/// the alternate return (`RETURN 1`) is taken.
///
/// * `st` — the `/DBM/` and `/ZZZZZZ/` state (`INDBAS`, `INDCLR`, `INDCBP`,
///   `NAME`, `IBASE`).
/// * `gs` — the `/DSIO/` words the routine reads.
/// * `block` — the `INTEGER BLOCK(15)` dummy argument, 0-based here.
/// * `iretrn` — `COMMON /DSIO/ IRETRN`; `GETSTR` zeroes it, `DSSKRC` may
///   leave it at `1`, and the final test is `IRETRN .EQ. 1`.
/// * `calls` — the seven callees, supplied by the caller.
///
/// The statements are in the exact source order of `mds/getstr.f`; the
/// mask order, the 1-based `IBASE` subscripts and the `INDCBP` bump before
/// the label-`100` branch are preserved verbatim.
pub fn getstr<S: GetstrCalls>(
    st: &mut DsiofState,
    gs: &GetstrState,
    block: &mut [i32; BLOCK_LEN],
    iretrn: &mut i32,
    calls: &mut S,
) -> bool {
    // IRETRN = 0
    *iretrn = 0;
    // NAME = BLOCK( 1 )
    st.name = block[at(1)];
    // CALL DSGEFL
    calls.dsgefl(st, iretrn);

    // IF ( BLOCK( 8 ) .NE. -1 ) GO TO 100
    if block[at(8)] == -1 {
        // ---- label 10: find the string-block header -------------------
        loop {
            // IF ( ( INDCLR-INDBAS+1 ) .GT. LCW ) CALL DSMSG( 113 )
            if st.indclr - st.indbas + 1 > gs.lcw {
                calls.dsmsg(st, 113);
            }
            // ID = IAND( IBASE( INDCLR ), MASKQ1 )
            let id = st.ibase(st.indclr) & gs.maskq1;
            // IF ( ID .EQ. IDSSB ) GO TO 30
            if id == gs.idssb {
                break;
            }
            // IF ( ID .EQ. IDSEB ) GO TO 20
            if id != gs.idseb {
                // CALL DSMSG( 110 )
                calls.dsmsg(st, 110);
            }
            // 20 CALL DSRDNB ; GO TO 10
            calls.dsrdnb(st);
        }

        // ---- label 30: check the string-control header ----------------
        // ID = IAND( IBASE( INDCBP+1 ), MASKQ1 )
        let id = st.ibase(st.indcbp + 1) & gs.maskq1;
        // IF ( ID .EQ. IDSCH ) GO TO 40
        if id != gs.idsch {
            // CALL DSMSG1( BLOCK )
            calls.dsmsg1(st, block);
            // CALL DSMSG( 111 )
            calls.dsmsg(st, 111);
        }

        // ---- label 40: unpack the block header ------------------------
        // INDCBP = INDCBP + 1
        st.indcbp += 1;
        // CALL DSPRCL( BLOCK )
        calls.dsprcl(st, block);
        // INDCBP = INDCBP + 2
        st.indcbp += 2;
        // BLOCK( 8 ) = 0
        block[at(8)] = 0;
    }

    // ---- label 100: walk the string words -----------------------------
    loop {
        // ID = IAND( IBASE( INDCBP ), MASKQ1 )
        let id = st.ibase(st.indcbp) & gs.maskq1;
        // INDCBP = INDCBP + 1
        st.indcbp += 1;

        // IF ( ID .EQ. IDSSH ) GO TO 130
        if id == gs.idssh {
            // 130 BLOCK( 4 ) = IBASE( INDCBP )
            block[at(4)] = st.ibase(st.indcbp);
            // BLOCK( 6 ) = IAND( IBASE( INDCBP-1 ), MASKH2 )
            block[at(6)] = st.ibase(st.indcbp - 1) & gs.maskh2;
            // INDCBP = INDCBP + 1
            st.indcbp += 1;
            // BLOCK( 5 ) = ( INDCBP-1 ) / BLOCK( 14 ) + 1
            block[at(5)] = (st.indcbp - 1) / block[at(14)] + 1;
            break;
        }
        // IF ( ID .EQ. IDSSD ) GO TO 100
        if id == gs.idssd {
            continue;
        }
        // IF ( ID .EQ. IDSCT ) GO TO 120
        if id == gs.idsct {
            // 120 CALL DSSKRC
            calls.dsskrc(st);
            // BLOCK( 6 ) = 0
            block[at(6)] = 0;
            // BLOCK( 8 ) = 1
            block[at(8)] = 1;
            // IRETRN = 1
            *iretrn = 1;
            break;
        }
        // IF ( ID .EQ. IDSSE ) GO TO 110
        // IF ( ID .EQ. IDSRT ) GO TO 110
        if id != gs.idsse && id != gs.idsrt {
            // CALL DSMSG( 112 )
            calls.dsmsg(st, 112);
        }
        // 110 CALL DSRDNB ; INDCBP = INDCBP + 1 ; GO TO 100
        calls.dsrdnb(st);
        st.indcbp += 1;
    }

    // ---- label 7000 ---------------------------------------------------
    // CALL DSSDCB
    calls.dssdcb(st);
    // IF ( IRETRN .EQ. 1 ) RETURN 1
    *iretrn == 1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::dsprcl::dsprcl;
    use crate::mis::dssdcb::dssdcb;

    /// `IDSSB` word the `DSRDNB` stub writes into `IBASE(INDCLR)`.
    const IDSSB_WORD: i32 = 0x2200_0000u32 as i32;

    /// Test double for the five stubbed callees, matching the stubs in
    /// `parity/drivers/getstr.f`. `DSPRCL` and `DSSDCB` are the real ported
    /// modules and are called through to.
    struct Recorder {
        /// `COMMON /DRVTRC/ TRACE(16), NTRACE`.
        trace: Vec<i32>,
        /// `COMMON /DRVM1/ MSG1B(15), NMSG1`.
        msg1b: [i32; BLOCK_LEN],
        nmsg1: i32,
        /// The `/DSIO/` words `DSPRCL` reads.
        maskq3: i32,
        maskq4: i32,
        mulq3: i32,
        nwrdel: [i32; 4],
    }

    impl Recorder {
        fn new(gs: &GetstrState) -> Self {
            Self {
                trace: Vec::new(),
                msg1b: [0; BLOCK_LEN],
                nmsg1: 0,
                maskq3: gs.maskq1 >> 8 & 0x0000_FF00u32 as i32,
                maskq4: 0x0000_00FFu32 as i32,
                mulq3: 1 << 8,
                nwrdel: [1, 2, 2, 4],
            }
        }

        fn record(&mut self, which: i32) {
            self.trace.push(which);
        }
    }

    impl GetstrCalls for Recorder {
        fn dsgefl(&mut self, st: &mut DsiofState, _iretrn: &mut i32) {
            self.record(1);
            st.ifilex = 1;
        }
        fn dsmsg(&mut self, _st: &mut DsiofState, iflag: i32) {
            self.record(1000 + iflag);
        }
        fn dsrdnb(&mut self, st: &mut DsiofState) {
            self.record(2);
            // Simulate reading the next block: its first word is a
            // string-block header, so the label-10 loop terminates.
            st.set_ibase(st.indclr, IDSSB_WORD);
        }
        fn dsmsg1(&mut self, _st: &mut DsiofState, block: &[i32; BLOCK_LEN]) {
            self.nmsg1 += 1;
            self.msg1b = *block;
        }
        fn dsskrc(&mut self, _st: &mut DsiofState) {
            self.record(3);
        }
        fn dsprcl(&mut self, st: &mut DsiofState, block: &mut [i32; BLOCK_LEN]) {
            dsprcl(
                block,
                &st.ibase,
                st.indcbp,
                self.maskq3,
                self.maskq4,
                self.mulq3,
                &self.nwrdel,
            );
        }
        fn dssdcb(&mut self, st: &mut DsiofState) {
            dssdcb(st);
        }
    }

    /// The `DSIODD` defaults the driver seeds into `/DSIO/`.
    fn dsiodd() -> DsioddState {
        DsioddState::with_ginox_defaults()
    }

    /// Emits exactly the text `parity/drivers/getstr.f` writes.
    fn driver_output() -> String {
        let d = dsiodd();
        let gs = GetstrState::from_dsiodd(&d, 50);
        let mut out = String::new();

        for case in 1..=8i32 {
            let mut st = DsiofState::new();
            let mut block = [-999i32; BLOCK_LEN];

            // ---- per-case IBASE layout --------------------------------
            st.indbas = 100;
            st.indclr = 200;
            st.indcbp = 300;
            let mut lcw = 50;
            st.ifilex = 1;
            st.set_ibase(300, 0x2200_0000u32 as i32);
            st.set_ibase(301, 0x3B00_0001u32 as i32);
            st.set_ibase(303, 0x4B00_0000u32 as i32);
            st.set_ibase(304, 0x0000_1234u32 as i32);
            st.set_ibase(200, 0x2200_0000u32 as i32);

            block[at(1)] = 200;
            block[at(8)] = -1;

            match case {
                2 => st.set_ibase(303, 0x3F00_0000u32 as i32),
                3 => {
                    block[at(8)] = 0;
                    st.set_ibase(303, 0xDD00_0000u32 as i32);
                    st.set_ibase(304, 0x4B00_0000u32 as i32);
                    st.set_ibase(305, 0x0000_5678u32 as i32);
                }
                4 => {
                    st.set_ibase(303, 0x7F00_0000u32 as i32);
                    st.set_ibase(305, 0x4B00_0000u32 as i32);
                    st.set_ibase(306, 0x0000_ABCDu32 as i32);
                }
                5 => {
                    st.set_ibase(303, 0x9900_0000u32 as i32);
                    st.set_ibase(305, 0x4B00_0000u32 as i32);
                    st.set_ibase(306, 0x0000_BEEFu32 as i32);
                }
                6 => st.set_ibase(200, 0xEB00_0000u32 as i32),
                7 => st.set_ibase(301, 0x3C00_0001u32 as i32),
                8 => lcw = 10,
                _ => {}
            }

            // The CASE line is printed before the call, from the pre-call
            // state.
            out.push_str(&format!(
                "CASE{:2} {:6} {:6} {:8}{:8}{:8}{:8}\n",
                case, block[at(1)], block[at(8)], st.indbas, st.indcbp, st.indclr, lcw
            ));

            let mut rec = Recorder::new(&gs);
            let mut iretrn = 0i32;
            let alt = getstr(&mut st, &gs, &mut block, &mut iretrn, &mut rec);

            // OUT line: ALT, IRETRN, INDCBP, INDCLR, IFILEX, NTRACE,
            // TRACE(1..4).
            out.push_str("OUT ");
            for v in [
                i32::from(alt),
                iretrn,
                st.indcbp,
                st.indclr,
                st.ifilex,
                rec.trace.len() as i32,
                *rec.trace.first().unwrap_or(&0),
                *rec.trace.get(1).unwrap_or(&0),
                *rec.trace.get(2).unwrap_or(&0),
                *rec.trace.get(3).unwrap_or(&0),
            ] {
                out.push_str(&format!("{v:8}"));
            }
            out.push('\n');

            // BLK line: BLOCK(1..15).
            out.push_str("BLK ");
            for v in block {
                out.push_str(&format!("{v:8}"));
            }
            out.push('\n');

            // M1 line: NMSG1, MSG1B(1..15).
            out.push_str(&format!("M1  {:2} ", rec.nmsg1));
            for v in rec.msg1b {
                out.push_str(&format!("{v:8}"));
            }
            out.push('\n');
        }

        out
    }

    /// The Rust transcription must reproduce the Fortran golden byte for
    /// byte.
    #[test]
    fn matches_fortran_golden() {
        let golden = include_str!("../../../../parity/golden/getstr.txt");
        assert_eq!(driver_output(), golden);
    }
}
