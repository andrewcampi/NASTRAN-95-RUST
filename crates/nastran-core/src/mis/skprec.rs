//! Port of `mis/skprec.f` — skip records forward or backward.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE SKPREC(IFILE,K)
//! C
//!       INTEGER NAME(2)
//! C
//!       DATA NAME /4HSKPR,2HEC /
//! C
//! C ----------------------------------------------------------------------
//! C
//!       IF( K ) 10,30,20
//! C
//!    10 M=IABS(K)
//!       DO 15 I=1,M
//!       CALL BCKREC(IFILE)
//!    15 CONTINUE
//!       GO TO 30
//! C
//!    20 DO 25 I=1,K
//!       CALL FWDREC(*40,IFILE)
//!    25 CONTINUE
//! C
//!    30 RETURN
//! C
//!    40 CALL MESAGE(-2,IFILE,NAME)
//!       GO TO 30
//!       END
//! ```
//!
//! `IF( K ) 10,30,20` is a three-way branch: negative goes to `10` (skip
//! back `IABS(K)` records), zero goes straight to the return, positive goes
//! to `20` (skip forward `K` records). A forward skip that hits the
//! alternate return reports `MESAGE(-2, IFILE, 'SKPR' 'EC  ')` and stops.
//!
//! `BCKREC`, `FWDREC` and `MESAGE` are separate modules and are not part of
//! this ticket, so they are modelled as the [`SkprecCalls`] trait.

/// The `DATA NAME /4HSKPR,2HEC /` name `SKPREC` reports to `MESAGE`.
pub const NAME: [i32; 2] = [0x5250_4B53, 0x2020_4345];

/// Which return `FWDREC` took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FwdrecReturn {
    /// Normal return: the record was skipped.
    Normal,
    /// Alternate return 1: the skip failed.
    Alt1,
}

/// The three routines `SKPREC` calls.
pub trait SkprecCalls {
    /// `CALL BCKREC(IFILE)`.
    fn bckrec(&mut self, file: i32);
    /// `CALL FWDREC(*40,IFILE)`.
    fn fwdrec(&mut self, file: i32) -> FwdrecReturn;
    /// `CALL MESAGE(-2,IFILE,NAME)`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);
}

/// Port of `SUBROUTINE SKPREC`.
///
/// ```text
/// IF( K ) 10,30,20
/// 10  M=IABS(K)
///     DO 15 I=1,M
///     CALL BCKREC(IFILE)
/// 15  CONTINUE
///     GO TO 30
/// 20  DO 25 I=1,K
///     CALL FWDREC(*40,IFILE)
/// 25  CONTINUE
/// 30  RETURN
/// 40  CALL MESAGE(-2,IFILE,NAME)
///     GO TO 30
/// ```
///
/// The backward arm runs `IABS(K)` times and never inspects a return; the
/// forward arm stops at the first alternate return and reports it. `K = 0`
/// makes no calls at all.
///
/// `IABS` of the most negative `INTEGER` is undefined in Fortran, so the port
/// uses `wrapping_abs` to keep that case from panicking in a debug build.
#[inline]
pub fn skprec<S: SkprecCalls>(calls: &mut S, ifile: i32, k: i32) {
    if k < 0 {
        let m = k.wrapping_abs();
        for _ in 1..=m {
            calls.bckrec(ifile);
        }
    } else if k > 0 {
        for _ in 1..=k {
            if calls.fwdrec(ifile) == FwdrecReturn::Alt1 {
                calls.mesage(-2, ifile, NAME);
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::pexit::a4;

    /// Test double for the three callees, matching the stubs in
    /// `parity/drivers/skprec.f`. `FWDREC` takes its alternate return for
    /// file 804.
    #[derive(Default)]
    struct Recorder {
        trace: Vec<i32>,
        nameseen: Vec<i32>,
        mesno: i32,
        mesparm: i32,
        mesnam: [i32; 2],
    }

    impl Recorder {
        fn record(&mut self, which: i32, seen: i32) {
            self.trace.push(which);
            self.nameseen.push(seen);
        }
    }

    impl SkprecCalls for Recorder {
        fn bckrec(&mut self, file: i32) {
            self.record(1, file);
        }
        fn fwdrec(&mut self, file: i32) -> FwdrecReturn {
            self.record(2, file);
            if file == 804 {
                FwdrecReturn::Alt1
            } else {
                FwdrecReturn::Normal
            }
        }
        fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) {
            self.record(3, parm);
            self.mesno = no;
            self.mesparm = parm;
            self.mesnam = name;
        }
    }

    /// Reproduces the text `parity/drivers/skprec.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();
        let kcase = [-3, 0, 2, 2];
        for (i, &k) in kcase.iter().enumerate() {
            let ifile = 800 + (i as i32 + 1);
            let mut rec = Recorder::default();
            skprec(&mut rec, ifile, k);
            let mut trace = [0i32; 4];
            let mut nameseen = [0i32; 4];
            for j in 0..4 {
                trace[j] = rec.trace.get(j).copied().unwrap_or(0);
                nameseen[j] = rec.nameseen.get(j).copied().unwrap_or(0);
            }
            out.push_str(&format!(
                "CASE {} {:4} {:3} {} {:1} {:1} {:1} {:1} {:4} {:4} {:4} {:4}\n",
                i + 1,
                ifile,
                k,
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
            if rec.mesno != 0 {
                out.push_str(&format!(
                    "MESAGE {:4} {:6} {}{}\n",
                    rec.mesno,
                    rec.mesparm,
                    a4(rec.mesnam[0]),
                    a4(rec.mesnam[1])
                ));
            }
        }
        out
    }

    #[test]
    fn skprec_parity() {
        let golden = include_str!("../../../../parity/golden/skprec.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "SKPREC output diverges from Fortran golden");
    }

    #[test]
    fn skprec_negative_k_skips_back_abs_k_times() {
        let mut rec = Recorder::default();
        skprec(&mut rec, 801, -3);
        assert_eq!(rec.trace, vec![1, 1, 1]);
        assert_eq!(rec.nameseen, vec![801, 801, 801]);
        assert_eq!(rec.mesno, 0);
    }

    #[test]
    fn skprec_zero_k_makes_no_calls() {
        let mut rec = Recorder::default();
        skprec(&mut rec, 802, 0);
        assert!(rec.trace.is_empty());
    }

    #[test]
    fn skprec_positive_k_skips_forward_k_times() {
        let mut rec = Recorder::default();
        skprec(&mut rec, 803, 2);
        assert_eq!(rec.trace, vec![2, 2]);
        assert_eq!(rec.mesno, 0);
    }

    #[test]
    fn skprec_forward_alternate_return_reports_minus_two_and_stops() {
        let mut rec = Recorder::default();
        skprec(&mut rec, 804, 2);
        // The first FWDREC fails, so the second is never attempted.
        assert_eq!(rec.trace, vec![2, 3]);
        assert_eq!(rec.mesno, -2);
        assert_eq!(rec.mesparm, 804);
        assert_eq!(rec.mesnam, NAME);
    }

    #[test]
    fn name_decodes_to_the_fortran_hollerith() {
        assert_eq!(a4(NAME[0]), "SKPR");
        assert_eq!(a4(NAME[1]), "EC  ");
    }
}
