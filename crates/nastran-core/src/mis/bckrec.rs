//! Port of `mds/bckrec.f` — back up one record on a DSIOF file.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE BCKREC ( FILE )
//!       INCLUDE 'DSIOF.COM'
//!       INTEGER FILE
//!       NAME = FILE
//!       CALL DSGEFL
//!       CALL DSBRC1
//!       CALL DSSDCB
//!       RETURN
//!       END
//! ```
//!
//! `BCKREC` is a three-call sequence: it stamps the dataset name from the
//! file number, then runs `DSGEFL`, `DSBRC1` and `DSSDCB` in that order.
//! Those three routines are separate modules and are not part of this
//! ticket, so they are modelled as the [`BckrecCalls`] trait and supplied by
//! the caller.
//!
//! The `INCLUDE 'DSIOF.COM'` state (`COMMON /DBM/ NAME` among others) is
//! carried in [`DsiofState`], the explicit replacement for the COMMON blocks
//! that the already-ported `DSSDCB` introduced.

use crate::mis::dssdcb::DsiofState;

/// The three DSIOF routines `BCKREC` calls, in source order.
///
/// Each receives the same mutable state the Fortran reaches through
/// `INCLUDE 'DSIOF.COM'`.
pub trait BckrecCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState);
    /// `CALL DSBRC1` — back up one record.
    fn dsbrc1(&mut self, st: &mut DsiofState);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState);
}

/// Port of `SUBROUTINE BCKREC`.
///
/// ```text
/// NAME = FILE
/// CALL DSGEFL
/// CALL DSBRC1
/// CALL DSSDCB
/// ```
///
/// `NAME` is assigned before the first call, so every callee sees the file
/// number as the dataset name. The order of the three calls is significant
/// and is preserved.
#[inline]
pub fn bckrec<S: BckrecCalls>(st: &mut DsiofState, file: i32, calls: &mut S) {
    st.name = file;
    calls.dsgefl(st);
    calls.dsbrc1(st);
    calls.dssdcb(st);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the three callees, matching the stubs in
    /// `parity/drivers/bckrec.f`: it records the call order and the `NAME`
    /// each callee was handed.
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

    impl BckrecCalls for Recorder {
        fn dsgefl(&mut self, st: &mut DsiofState) {
            self.record(1, st);
        }
        fn dsbrc1(&mut self, st: &mut DsiofState) {
            self.record(2, st);
        }
        fn dssdcb(&mut self, st: &mut DsiofState) {
            self.record(3, st);
        }
    }

    /// Reproduces the text `parity/drivers/bckrec.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=3 {
            let mut st = DsiofState::new();
            st.name = -1;
            let file = 100 + k;
            let mut rec = Recorder::default();
            bckrec(&mut st, file, &mut rec);
            out.push_str(&format!(
                "CASE {} {:4} {:12} {} {:1} {:1} {:1} {:12} {:12} {:12}\n",
                k,
                file,
                st.name,
                rec.trace.len(),
                rec.trace[0],
                rec.trace[1],
                rec.trace[2],
                rec.nameseen[0],
                rec.nameseen[1],
                rec.nameseen[2]
            ));
        }
        out
    }

    #[test]
    fn bckrec_parity() {
        let golden = include_str!("../../../../parity/golden/bckrec.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "BCKREC output diverges from Fortran golden");
    }

    #[test]
    fn bckrec_sets_name_before_the_first_call() {
        let mut st = DsiofState::new();
        st.name = -1;
        let mut rec = Recorder::default();
        bckrec(&mut st, 321, &mut rec);
        assert_eq!(st.name, 321);
        assert_eq!(rec.nameseen, vec![321, 321, 321]);
    }

    #[test]
    fn bckrec_calls_the_three_routines_in_source_order() {
        let mut st = DsiofState::new();
        let mut rec = Recorder::default();
        bckrec(&mut st, 7, &mut rec);
        assert_eq!(rec.trace, vec![1, 2, 3]);
    }

    #[test]
    fn bckrec_touches_no_other_state() {
        // Only NAME is written; the FCB and IBASE words are left alone.
        let mut st = DsiofState::new();
        st.ifilex = 1;
        st.set_fcb(3, 1, 99);
        st.set_ibase(1, 99);
        let mut rec = Recorder::default();
        bckrec(&mut st, 5, &mut rec);
        assert_eq!(st.fcb(3, 1), 99);
        assert_eq!(st.ibase(1), 99);
        assert_eq!(st.name, 5);
    }
}
