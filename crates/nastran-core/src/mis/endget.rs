//! Port of `mds/endget.f` — finish a `GET` and advance the buffer pointer.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE ENDGET( BLOCK )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER BLOCK( 15 )
//!         NAME = BLOCK( 1 )
//!         CALL DSGEFL
//!         NWORDS = BLOCK( 11 )
//!         NELM = IAND( IBASE( INDCBP-2 ), MASKH2 )
//!         INDCBP = INDCBP + NELM*NWORDS + BLOCK(3)*2
//!         CALL DSSDCB
//!         RETURN
//!         END
//! ```
//!
//! `ENDGET` takes the 15-word `BLOCK` header, stamps `NAME` from `BLOCK(1)`,
//! asks `DSGEFL` for the current block, then reads the element count out of
//! the two-word record header just below `INDCBP` and steps `INDCBP` past
//! the header and the data. `DSGEFL` and `DSSDCB` are separate modules and
//! are not part of this ticket, so they are modelled as the [`EndgetCalls`]
//! trait.
//!
//! `MASKH2` is a `COMMON /DSIO/` constant written by `DSIODD`; it is passed
//! in from [`DsioddState`] rather than duplicated as a literal, so the value
//! always comes from the ported initialiser.

use crate::mis::dssdcb::DsiofState;
use crate::mis::dsiodd::DsioddState;

/// Number of words in the Fortran `INTEGER BLOCK( 15 )` argument.
pub const BLOCK_LEN: usize = 15;

/// The two DSIOF routines `ENDGET` calls, in source order.
pub trait EndgetCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState, nwords: &mut i32);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState, nwords: &mut i32);
}

/// Port of `SUBROUTINE ENDGET`.
///
/// ```text
/// NAME   = BLOCK( 1 )
/// CALL DSGEFL
/// NWORDS = BLOCK( 11 )
/// NELM   = IAND( IBASE( INDCBP-2 ), MASKH2 )
/// INDCBP = INDCBP + NELM*NWORDS + BLOCK(3)*2
/// CALL DSSDCB
/// ```
///
/// The order matters: `DSGEFL` runs *before* `NWORDS` is reloaded from
/// `BLOCK(11)`, so it sees the previous value, and `DSSDCB` runs after
/// `INDCBP` has been stepped. `NELM` is computed once and used once.
///
/// `nwords` is the `COMMON /DSIO/ NWORDS` word, which `ENDGET` writes and
/// later routines read; it is passed explicitly for the same reason as
/// `IRETRN` in [`crate::mis::eof`].
///
/// Returns `NELM`, the value the Fortran computes into its local `NELM`.
#[inline]
pub fn endget<S: EndgetCalls>(
    st: &mut DsiofState,
    block: &[i32; BLOCK_LEN],
    dsiodd: &DsioddState,
    nwords: &mut i32,
    calls: &mut S,
) -> i32 {
    st.name = block[0];
    calls.dsgefl(st, nwords);
    *nwords = block[10];
    let nelm = st.ibase(st.indcbp - 2) & dsiodd.maskh2;
    st.indcbp = st.indcbp + nelm * *nwords + block[2] * 2;
    calls.dssdcb(st, nwords);
    nelm
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for `DSGEFL` and `DSSDCB`, matching the stubs in
    /// `parity/drivers/endget.f`: it records the call order, the `NAME` it
    /// saw, and the `NWORDS` value at the time of the call.
    #[derive(Default)]
    struct Recorder {
        trace: Vec<i32>,
        nameseen: Vec<i32>,
        nwseen: Vec<i32>,
    }

    impl Recorder {
        fn record(&mut self, which: i32, st: &DsiofState, nwords: &i32) {
            self.trace.push(which);
            self.nameseen.push(st.name);
            self.nwseen.push(*nwords);
        }
    }

    impl EndgetCalls for Recorder {
        fn dsgefl(&mut self, st: &mut DsiofState, nwords: &mut i32) {
            self.record(1, st, nwords);
        }
        fn dssdcb(&mut self, st: &mut DsiofState, nwords: &mut i32) {
            self.record(2, st, nwords);
        }
    }

    /// Reproduces the text `parity/drivers/endget.f` prints.
    fn driver_output() -> String {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut out = String::new();
        for k in 1..=3 {
            let mut st = DsiofState::new();
            st.name = -1;
            st.indcbp = 20;
            let indcbp0 = st.indcbp;
            let mut block = [0i32; BLOCK_LEN];
            block[0] = 400 + k as i32;
            block[2] = 2;
            block[10] = 4;
            st.set_ibase(18, 3);
            if k == 2 {
                block[2] = 0;
                block[10] = 5;
                st.set_ibase(18, 0xABCD_0001u32 as i32);
            }
            if k == 3 {
                block[2] = 3;
                block[10] = 7;
                st.set_ibase(18, 0);
            }
            let mut nwords = -1;
            let mut rec = Recorder::default();
            let nelm = endget(&mut st, &block, &dsiodd, &mut nwords, &mut rec);
            out.push_str(&format!(
                "CASE {} {:4} {:12} {:3} {:6} {:6} {:6} {} {:1} {:1} {:12} {:12}\n",
                k,
                block[0],
                st.name,
                nwords,
                nelm,
                indcbp0,
                st.indcbp,
                rec.trace.len(),
                rec.trace[0],
                rec.trace[1],
                rec.nameseen[0],
                rec.nameseen[1]
            ));
        }
        out
    }

    #[test]
    fn endget_parity() {
        let golden = include_str!("../../../../parity/golden/endget.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "ENDGET output diverges from Fortran golden");
    }

    #[test]
    fn endget_masks_the_high_half_of_the_header_word() {
        // MASKH2 = 0x0000FFFF: the high half of the header word is dropped.
        let dsiodd = DsioddState::with_ginox_defaults();
        assert_eq!(dsiodd.maskh2, 0x0000_FFFFu32 as i32);
        let mut st = DsiofState::new();
        st.indcbp = 20;
        st.set_ibase(18, 0x0005_0001u32 as i32);
        let mut block = [0i32; BLOCK_LEN];
        block[10] = 1;
        let mut nwords = 0;
        let mut rec = Recorder::default();
        let nelm = endget(&mut st, &block, &dsiodd, &mut nwords, &mut rec);
        assert_eq!(nelm, 1);
        assert_eq!(nwords, 1);
        assert_eq!(st.indcbp, 20 + 1 * 1 + 0);
    }

    #[test]
    fn endget_reloads_nwords_after_dsgefl() {
        // DSGEFL must see the incoming NWORDS; DSSDCB must see BLOCK(11).
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.indcbp = 20;
        st.set_ibase(18, 0);
        let mut block = [0i32; BLOCK_LEN];
        block[10] = 6;
        let mut nwords = -1;
        let mut rec = Recorder::default();
        endget(&mut st, &block, &dsiodd, &mut nwords, &mut rec);
        assert_eq!(rec.nwseen, vec![-1, 6]);
    }

    #[test]
    fn endget_steps_indcbp_by_nelm_times_nwords_plus_two_block3() {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.indcbp = 20;
        st.set_ibase(18, 3);
        let mut block = [0i32; BLOCK_LEN];
        block[2] = 2;
        block[10] = 4;
        let mut nwords = 0;
        let mut rec = Recorder::default();
        endget(&mut st, &block, &dsiodd, &mut nwords, &mut rec);
        assert_eq!(st.indcbp, 20 + 3 * 4 + 2 * 2);
    }

    #[test]
    fn endget_sets_name_from_block_one_before_dsgefl() {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.name = -1;
        st.indcbp = 20;
        st.set_ibase(18, 0);
        let mut block = [0i32; BLOCK_LEN];
        block[0] = 77;
        let mut nwords = 0;
        let mut rec = Recorder::default();
        endget(&mut st, &block, &dsiodd, &mut nwords, &mut rec);
        assert_eq!(st.name, 77);
        assert_eq!(rec.nameseen, vec![77, 77]);
        assert_eq!(rec.trace, vec![1, 2]);
    }
}
