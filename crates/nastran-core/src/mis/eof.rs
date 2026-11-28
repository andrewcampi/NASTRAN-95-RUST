//! Port of `mds/eof.f` — position a DSIOF file at its end-of-file record.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE EOF ( FILE )
//!       INCLUDE 'DSIOF.COM'
//!       INTEGER FILE
//!       NAME   = FILE
//!       IRETRN = 0
//!       CALL DSGEFL
//!       CALL DSEFWR
//!       CALL DSSDCB
//!       RETURN
//!       END
//! ```
//!
//! `EOF` stamps the dataset name from the file number, clears `IRETRN`, and
//! then runs `DSGEFL`, `DSEFWR` and `DSSDCB` in that order. Those three
//! routines are separate modules and are not part of this ticket, so they are
//! modelled as the [`EofCalls`] trait and supplied by the caller.
//!
//! `IRETRN` is a `COMMON /DSIO/` word that the callees read, so it is passed
//! through the trait alongside the [`DsiofState`] that carries the rest of
//! the `INCLUDE 'DSIOF.COM'` state.

use crate::mis::dssdcb::DsiofState;

/// The three DSIOF routines `EOF` calls, in source order.
pub trait EofCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState, iretrn: &mut i32);
    /// `CALL DSEFWR` — write the end-of-file record.
    fn dsefwr(&mut self, st: &mut DsiofState, iretrn: &mut i32);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState, iretrn: &mut i32);
}

/// Port of `SUBROUTINE EOF`.
///
/// ```text
/// NAME   = FILE
/// IRETRN = 0
/// CALL DSGEFL
/// CALL DSEFWR
/// CALL DSSDCB
/// ```
///
/// `IRETRN` is cleared *before* the first call, so the callees never see the
/// previous operation's return code. The order of the three calls is
/// significant and is preserved.
#[inline]
pub fn eof<S: EofCalls>(st: &mut DsiofState, file: i32, iretrn: &mut i32, calls: &mut S) {
    st.name = file;
    *iretrn = 0;
    calls.dsgefl(st, iretrn);
    calls.dsefwr(st, iretrn);
    calls.dssdcb(st, iretrn);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the three callees, matching the stubs in
    /// `parity/drivers/eof.f`. `DSGEFL` clobbers `IRETRN` with 7 so the
    /// golden proves `EOF` cleared it first.
    #[derive(Default)]
    struct Recorder {
        trace: Vec<i32>,
        nameseen: Vec<i32>,
        irtseen: Vec<i32>,
    }

    impl Recorder {
        fn record(&mut self, which: i32, st: &DsiofState, iretrn: &i32) {
            self.trace.push(which);
            self.nameseen.push(st.name);
            self.irtseen.push(*iretrn);
        }
    }

    impl EofCalls for Recorder {
        fn dsgefl(&mut self, st: &mut DsiofState, iretrn: &mut i32) {
            self.record(1, st, iretrn);
            *iretrn = 7;
        }
        fn dsefwr(&mut self, st: &mut DsiofState, iretrn: &mut i32) {
            self.record(2, st, iretrn);
        }
        fn dssdcb(&mut self, st: &mut DsiofState, iretrn: &mut i32) {
            self.record(3, st, iretrn);
        }
    }

    /// Reproduces the text `parity/drivers/eof.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=3 {
            let mut st = DsiofState::new();
            st.name = -1;
            let mut iretrn = 5;
            let file = 200 + k;
            let mut rec = Recorder::default();
            eof(&mut st, file, &mut iretrn, &mut rec);
            out.push_str(&format!(
                "CASE {} {:4} {:12} {:3} {} {:1} {:1} {:1} {:12} {:12} {:12} {:3} {:3} {:3}\n",
                k,
                file,
                st.name,
                iretrn,
                rec.trace.len(),
                rec.trace[0],
                rec.trace[1],
                rec.trace[2],
                rec.nameseen[0],
                rec.nameseen[1],
                rec.nameseen[2],
                rec.irtseen[0],
                rec.irtseen[1],
                rec.irtseen[2]
            ));
        }
        out
    }

    #[test]
    fn eof_parity() {
        let golden = include_str!("../../../../parity/golden/eof.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "EOF output diverges from Fortran golden");
    }

    #[test]
    fn eof_clears_iretrn_before_the_first_call() {
        let mut st = DsiofState::new();
        let mut iretrn = 5;
        let mut rec = Recorder::default();
        eof(&mut st, 9, &mut iretrn, &mut rec);
        assert_eq!(rec.irtseen[0], 0, "DSGEFL must see IRETRN = 0");
        assert_eq!(rec.irtseen[1], 7, "DSEFWR sees what DSGEFL left");
        assert_eq!(rec.irtseen[2], 7);
    }

    #[test]
    fn eof_sets_name_and_calls_in_source_order() {
        let mut st = DsiofState::new();
        st.name = -1;
        let mut iretrn = 0;
        let mut rec = Recorder::default();
        eof(&mut st, 44, &mut iretrn, &mut rec);
        assert_eq!(st.name, 44);
        assert_eq!(rec.nameseen, vec![44, 44, 44]);
        assert_eq!(rec.trace, vec![1, 2, 3]);
    }
}
