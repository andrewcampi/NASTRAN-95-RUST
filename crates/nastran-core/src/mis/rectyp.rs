//! Port of `mds/rectyp.f` — classify the record at the current clear pointer.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE RECTYP ( FILE, ITYPE )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER           FILE
//!         NAME = FILE
//!         CALL DSGEFL
//!  5      ID   = IAND( IBASE( INDCLR ), MASKQ1 )
//!         IF ( ID .EQ. IDSSB ) GO TO 10
//!         IF ( ID .EQ. IDSEB ) GO TO 20
//!         ITYPE = 0
//!         GO TO 7000
//! 10      ITYPE = 1
//!         GO TO 7000
//! 20      CALL DSRDNB
//!         CALL DSSDCB
//!         GO TO 5
//! 7000    RETURN
//!         END
//! ```
//!
//! `RECTYP` looks at the word at `INDCLR` and reports `1` for a string start
//! (`IDSSB`), `0` for anything else, and for a string end (`IDSEB`) it skips
//! the record with `DSRDNB`/`DSSDCB` and looks again. `DSGEFL`, `DSRDNB` and
//! `DSSDCB` are separate modules and are not part of this ticket, so they are
//! modelled as the [`RectypCalls`] trait.
//!
//! `MASKQ1`, `IDSSB` and `IDSEB` are `COMMON /DSIO/` constants written by
//! `DSIODD`; they are taken from [`DsioddState`] rather than duplicated as
//! literals.

use crate::mis::dssdcb::DsiofState;
use crate::mis::dsiodd::DsioddState;

/// The three DSIOF routines `RECTYP` calls.
pub trait RectypCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DSRDNB` — skip to the next block.
    fn dsrdnb(&mut self, st: &mut DsiofState);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE RECTYP`.
///
/// ```text
/// NAME = FILE
/// CALL DSGEFL
/// 5   ID = IAND( IBASE( INDCLR ), MASKQ1 )
///     IF ( ID .EQ. IDSSB ) GO TO 10
///     IF ( ID .EQ. IDSEB ) GO TO 20
///     ITYPE = 0
///     GO TO 7000
/// 10  ITYPE = 1
///     GO TO 7000
/// 20  CALL DSRDNB
///     CALL DSSDCB
///     GO TO 5
/// ```
///
/// The `IDSSB` test comes first, so a word that somehow matched both would
/// report `1`. The `IDSEB` arm re-reads `IBASE(INDCLR)` after the two calls,
/// which is why the loop is written out rather than folded into a single
/// test.
///
/// Returns `ITYPE`, the value the Fortran returns through its second dummy
/// argument.
#[inline]
pub fn rectyp<S: RectypCalls>(
    st: &mut DsiofState,
    file: i32,
    dsiodd: &DsioddState,
    calls: &mut S,
) -> i32 {
    st.name = file;
    calls.dsgefl(st);
    loop {
        let id = st.ibase(st.indclr) & dsiodd.maskq1;
        if id == dsiodd.idssb {
            return 1;
        }
        if id == dsiodd.idseb {
            calls.dsrdnb(st);
            calls.dssdcb(st);
            continue;
        }
        return 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the three callees, matching the stubs in
    /// `parity/drivers/rectyp.f`. `DSRDNB` advances `INDCLR` by one, which is
    /// what makes the `IDSEB` arm terminate.
    #[derive(Default)]
    struct Recorder {
        trace: Vec<i32>,
        nameseen: Vec<i32>,
    }

    impl Recorder {
        fn record(&mut self, which: i32, st: &DsiofState) {
            self.trace.push(which);
            self.nameseen.push(st.name);
        }
    }

    impl RectypCalls for Recorder {
        fn dsgefl(&mut self, st: &mut DsiofState) {
            self.record(1, st);
        }
        fn dsrdnb(&mut self, st: &mut DsiofState) {
            self.record(2, st);
            st.indclr += 1;
        }
        fn dssdcb(&mut self, st: &mut DsiofState) {
            self.record(3, st);
        }
    }

    /// Reproduces the text `parity/drivers/rectyp.f` prints.
    fn driver_output() -> String {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut out = String::new();
        for k in 1..=3 {
            let mut st = DsiofState::new();
            st.name = -1;
            st.indclr = 30;
            let indclr0 = st.indclr;
            let file = 500 + k as i32;
            st.set_ibase(30, 0);
            if k == 1 {
                st.set_ibase(30, dsiodd.idssb);
            }
            if k == 2 {
                st.set_ibase(30, dsiodd.idseb);
                st.set_ibase(31, dsiodd.idssb);
            }
            let mut rec = Recorder::default();
            let itype = rectyp(&mut st, file, &dsiodd, &mut rec);
            let mut trace = [0i32; 4];
            let mut nameseen = [0i32; 4];
            for (i, &t) in rec.trace.iter().enumerate() {
                trace[i] = t;
            }
            for (i, &n) in rec.nameseen.iter().enumerate() {
                nameseen[i] = n;
            }
            out.push_str(&format!(
                "CASE {} {:4} {:12} {:3} {:6} {:6} {} {:1} {:1} {:1} {:1} {:12} {:12} {:12} {:12}\n",
                k,
                file,
                st.name,
                itype,
                indclr0,
                st.indclr,
                rec.trace.len(),
                trace[0],
                trace[1],
                trace[2],
                trace[3],
                nameseen[0],
                nameseen[1],
                nameseen[2],
                nameseen[3]
            ));
        }
        out
    }

    #[test]
    fn rectyp_parity() {
        let golden = include_str!("../../../../parity/golden/rectyp.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "RECTYP output diverges from Fortran golden");
    }

    #[test]
    fn rectyp_string_start_reports_one_without_skipping() {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.indclr = 30;
        st.set_ibase(30, dsiodd.idssb);
        let mut rec = Recorder::default();
        assert_eq!(rectyp(&mut st, 1, &dsiodd, &mut rec), 1);
        assert_eq!(rec.trace, vec![1], "only DSGEFL runs for IDSSB");
        assert_eq!(st.indclr, 30);
    }

    #[test]
    fn rectyp_string_end_skips_then_reports_one() {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.indclr = 30;
        st.set_ibase(30, dsiodd.idseb);
        st.set_ibase(31, dsiodd.idssb);
        let mut rec = Recorder::default();
        assert_eq!(rectyp(&mut st, 1, &dsiodd, &mut rec), 1);
        assert_eq!(rec.trace, vec![1, 2, 3]);
        assert_eq!(st.indclr, 31);
    }

    #[test]
    fn rectyp_other_word_reports_zero() {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.indclr = 30;
        st.set_ibase(30, 0x1234_5678);
        let mut rec = Recorder::default();
        assert_eq!(rectyp(&mut st, 1, &dsiodd, &mut rec), 0);
        assert_eq!(rec.trace, vec![1]);
    }

    #[test]
    fn rectyp_masks_the_word_with_maskq1() {
        // MASKQ1 = 0xFF000000: only the top byte is compared, so a word that
        // differs from IDSSB only in the low three bytes still matches.
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.indclr = 30;
        st.set_ibase(30, dsiodd.idssb | 0x00FF_FFFF);
        let mut rec = Recorder::default();
        assert_eq!(rectyp(&mut st, 1, &dsiodd, &mut rec), 1);
    }

    #[test]
    fn rectyp_sets_name_before_dsgefl() {
        let dsiodd = DsioddState::with_ginox_defaults();
        let mut st = DsiofState::new();
        st.name = -1;
        st.indclr = 30;
        st.set_ibase(30, 0);
        let mut rec = Recorder::default();
        rectyp(&mut st, 66, &dsiodd, &mut rec);
        assert_eq!(st.name, 66);
        assert_eq!(rec.nameseen, vec![66]);
    }
}
