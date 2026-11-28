//! Port of `mds/fwdrec.f` — advance one record on a DSIOF file.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE FWDREC ( *, FILE )
//!       INCLUDE 'DSIOF.COM'
//!       INTEGER FILE
//!       NAME = FILE
//!       CALL DSGEFL
//!       CALL DSFWR1
//!       CALL DSSDCB
//!       IF ( IRETRN .EQ. 1 ) RETURN 1
//!       RETURN
//!       END
//! ```
//!
//! `FWDREC` stamps the dataset name from the file number, runs `DSGEFL`,
//! `DSFWR1` and `DSSDCB` in that order, and then takes its alternate return
//! when `IRETRN` is exactly `1`. Those three routines are separate modules
//! and are not part of this ticket, so they are modelled as the
//! [`FwdrecCalls`] trait and supplied by the caller.
//!
//! The alternate return is modelled as the `bool` returned by [`fwdrec`]:
//! `true` means the Fortran `RETURN 1` arm was taken.

use crate::mis::dssdcb::DsiofState;

/// The three DSIOF routines `FWDREC` calls, in source order.
pub trait FwdrecCalls {
    /// `CALL DSGEFL` — get the current file's block.
    fn dsgefl(&mut self, st: &mut DsiofState, iretrn: &mut i32);
    /// `CALL DSFWR1` — advance one record.
    fn dsfwr1(&mut self, st: &mut DsiofState, iretrn: &mut i32);
    /// `CALL DSSDCB` — update the dataset control block.
    fn dssdcb(&mut self, st: &mut DsiofState, iretrn: &mut i32);
}

/// Port of `SUBROUTINE FWDREC`.
///
/// ```text
/// NAME = FILE
/// CALL DSGEFL
/// CALL DSFWR1
/// CALL DSSDCB
/// IF ( IRETRN .EQ. 1 ) RETURN 1
/// RETURN
/// ```
///
/// Returns `true` when the alternate return is taken. The test is
/// `IRETRN .EQ. 1`, not `IRETRN .NE. 0`: any other value, including `2`,
/// takes the normal return.
#[inline]
pub fn fwdrec<S: FwdrecCalls>(
    st: &mut DsiofState,
    file: i32,
    iretrn: &mut i32,
    calls: &mut S,
) -> bool {
    st.name = file;
    calls.dsgefl(st, iretrn);
    calls.dsfwr1(st, iretrn);
    calls.dssdcb(st, iretrn);
    *iretrn == 1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the three callees, matching the stubs in
    /// `parity/drivers/fwdrec.f`. `DSFWR1` sets `IRETRN` from a per-case
    /// table, which is the only input the alternate return depends on.
    struct Recorder {
        trace: Vec<i32>,
        nameseen: Vec<i32>,
        iretab: Vec<i32>,
        next: usize,
    }

    impl Recorder {
        fn record(&mut self, which: i32, st: &DsiofState) {
            self.trace.push(which);
            self.nameseen.push(st.name);
        }
    }

    impl FwdrecCalls for Recorder {
        fn dsgefl(&mut self, st: &mut DsiofState, _iretrn: &mut i32) {
            self.record(1, st);
        }
        fn dsfwr1(&mut self, st: &mut DsiofState, iretrn: &mut i32) {
            self.record(2, st);
            *iretrn = self.iretab[self.next];
            self.next += 1;
        }
        fn dssdcb(&mut self, st: &mut DsiofState, _iretrn: &mut i32) {
            self.record(3, st);
        }
    }

    /// Reproduces the text `parity/drivers/fwdrec.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=3 {
            let mut st = DsiofState::new();
            st.name = -1;
            let mut iretrn = -1;
            let file = 300 + k as i32;
            let mut rec = Recorder {
                trace: Vec::new(),
                nameseen: Vec::new(),
                iretab: vec![[1, 0, 2][k - 1]],
                next: 0,
            };
            let alt = fwdrec(&mut st, file, &mut iretrn, &mut rec);
            out.push_str(&format!(
                "CASE {} {:4} {:12} {:3} {} {} {:1} {:1} {:1} {:12} {:12} {:12}\n",
                k,
                file,
                st.name,
                iretrn,
                alt as i32,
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
    fn fwdrec_parity() {
        let golden = include_str!("../../../../parity/golden/fwdrec.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "FWDREC output diverges from Fortran golden");
    }

    #[test]
    fn fwdrec_alternate_return_is_exactly_one() {
        for (iretrn, want) in [(1, true), (0, false), (2, false), (-1, false)] {
            let mut st = DsiofState::new();
            let mut got = iretrn;
            let mut rec = Recorder {
                trace: Vec::new(),
                nameseen: Vec::new(),
                iretab: vec![iretrn, iretrn, iretrn],
                next: 0,
            };
            let alt = fwdrec(&mut st, 301, &mut got, &mut rec);
            assert_eq!(alt, want, "IRETRN = {iretrn} must give alt = {want}");
        }
    }

    #[test]
    fn fwdrec_sets_name_and_calls_in_source_order() {
        let mut st = DsiofState::new();
        st.name = -1;
        let mut iretrn = 0;
        let mut rec = Recorder {
            trace: Vec::new(),
            nameseen: Vec::new(),
            iretab: vec![0, 0, 0],
            next: 0,
        };
        fwdrec(&mut st, 55, &mut iretrn, &mut rec);
        assert_eq!(st.name, 55);
        assert_eq!(rec.nameseen, vec![55, 55, 55]);
        assert_eq!(rec.trace, vec![1, 2, 3]);
    }
}
