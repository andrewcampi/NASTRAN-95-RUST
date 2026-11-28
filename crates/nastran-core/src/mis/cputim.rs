//! Port of `mds/cputim.f` — the current CPU time in seconds.
//!
//! Literal transcription of the universal version of the Fortran oracle (as
//! built by `scripts/build-baseline.sh`, i.e. after
//! `patches/nastran95.patch`):
//!
//! ```text
//!       SUBROUTINE CPUTIM (ICPUSC,RCPUSC,IFLAG)
//!       REAL ARRAY(2), T
//!       CALL ETIME(ARRAY,T)
//!       T=ARRAY(2)
//!       IF (IFLAG .NE. 0) GO TO 30
//!       ICPUSC = T + .49
//!       GO TO 40
//!    30 SAVE   = RCPUSC
//!       RCPUSC = T
//!       IF (RCPUSC .LE. SAVE) RCPUSC = RCPUSC + 0.0001
//!    40 RETURN
//!       END
//! ```
//!
//! `IFLAG = 0` returns the time as an `INTEGER` in `ICPUSC`; any other
//! `IFLAG` returns it as a `REAL` in `RCPUSC`, bumped by `0.0001` when the
//! new reading is not greater than the value the caller passed in (the
//! "current call must be bigger than the previous one" requirement).
//!
//! `ETIME` is the machine dependent clock and is not part of this ticket, so
//! it is modelled as the [`Etime`] trait and supplied by the caller. The
//! arithmetic is single precision throughout, `ICPUSC = T + .49` truncates
//! toward zero on assignment, and `0.0001` is a single precision literal. No
//! FMA, no fast-math, no reordering.

/// What the machine dependent `ETIME` returns.
///
/// `CALL ETIME(ARRAY,T)` fills `ARRAY(1)` with the user time, `ARRAY(2)` with
/// the system time, and `T` with the total. `CPUTIM` reads `ARRAY(2)` only,
/// but the whole reading is modelled so the port keeps the call contract.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EtimeReading {
    /// `ARRAY(1)` — user time in seconds.
    pub user: f32,
    /// `ARRAY(2)` — system time in seconds.
    pub system: f32,
    /// `T` — the total, `ARRAY(1) + ARRAY(2)`.
    pub total: f32,
}

/// The machine dependent `ETIME` that `CPUTIM` calls.
///
/// The real routine is the `ETIME` intrinsic on the pinned baseline and is
/// not part of this ticket.
pub trait Etime {
    /// `CALL ETIME(ARRAY,T)`.
    fn etime(&mut self) -> EtimeReading;
}

/// Port of `SUBROUTINE CPUTIM (ICPUSC,RCPUSC,IFLAG)`.
///
/// `T` is `ARRAY(2)` from `ETIME`. With `iflag == 0` the integer form is
/// written and `rcpusc` is left untouched; otherwise the real form is written
/// and `icpusc` is left untouched.
#[inline]
pub fn cputim<E: Etime>(etime: &mut E, icpusc: &mut i32, rcpusc: &mut f32, iflag: i32) {
    let reading = etime.etime();
    let t = reading.system;

    if iflag != 0 {
        // 30 SAVE = RCPUSC
        let save = *rcpusc;
        // RCPUSC = T
        *rcpusc = t;
        // IF (RCPUSC .LE. SAVE) RCPUSC = RCPUSC + 0.0001
        if *rcpusc <= save {
            *rcpusc += 0.0001;
        }
    } else {
        // ICPUSC = T + .49
        *icpusc = (t + 0.49) as i32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the `ETIME` intrinsic, matching `DRVETIME` in
    /// `parity/drivers/cputim.f`: `ARRAY(1) = SECS*0.25`, `ARRAY(2) = SECS`,
    /// `T = ARRAY(1) + ARRAY(2)`.
    struct FixedEtime {
        secs: f32,
    }

    impl Etime for FixedEtime {
        fn etime(&mut self) -> EtimeReading {
            let user = self.secs * 0.25;
            let system = self.secs;
            EtimeReading {
                user,
                system,
                total: user + system,
            }
        }
    }

    /// Reproduce Fortran `ES24.16E3`: 16 fractional digits, 3-digit signed
    /// exponent, right-justified in a 24-character field.
    fn es24_16e3(v: f32) -> String {
        let s = format!("{:.16E}", v);
        let (mantissa, exp) = s.split_once('E').expect("exponent marker");
        let exp: i32 = exp.parse().expect("exponent value");
        format!("{:>24}", format!("{}E{:+04}", mantissa, exp))
    }

    /// The `(IFLAG, SECS, RCPUSC in)` triples `parity/drivers/cputim.f` uses.
    const CASES: [(i32, f32, f32); 9] = [
        (0, 0.0, 0.0),
        (0, 0.5, 0.0),
        (0, 0.51, 0.0),
        (0, 3725.75, 0.0),
        (1, 1.5, 0.0),
        (1, 1.5, 2.0),
        (1, 1.5, 1.5),
        (1, 0.0, -1.0),
        (1, 3725.75, 3725.75),
    ];

    /// Emit exactly the text produced by `parity/drivers/cputim.f`.
    fn driver_output() -> String {
        let mut out = String::new();
        for (i, (iflag, secs, rcpusc_in)) in CASES.iter().enumerate() {
            let mut etime = FixedEtime { secs: *secs };
            let mut icpusc = -1_i32;
            let mut rcpusc = *rcpusc_in;
            cputim(&mut etime, &mut icpusc, &mut rcpusc, *iflag);
            out.push_str(&format!(
                "CASE {} {} {:>12} {}\n",
                i + 1,
                iflag,
                icpusc,
                es24_16e3(rcpusc)
            ));
        }
        out
    }

    #[test]
    fn cputim_matches_fortran_golden() {
        let golden = include_str!("../../../../parity/golden/cputim.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "CPUTIM output diverges from Fortran golden");
    }

    #[test]
    fn cputim_integer_arm_truncates_t_plus_049() {
        // 0.51 + 0.49 = 1.0 exactly, so the integer form is 1, not 0.
        let mut etime = FixedEtime { secs: 0.51 };
        let mut icpusc = -1_i32;
        let mut rcpusc = 7.5_f32;
        cputim(&mut etime, &mut icpusc, &mut rcpusc, 0);
        assert_eq!(icpusc, 1);
        assert_eq!(rcpusc, 7.5_f32, "IFLAG = 0 must not touch RCPUSC");
    }

    #[test]
    fn cputim_real_arm_bumps_only_when_not_greater() {
        // New reading 1.5 > incoming 0.0: no bump.
        let mut etime = FixedEtime { secs: 1.5 };
        let mut icpusc = -1_i32;
        let mut rcpusc = 0.0_f32;
        cputim(&mut etime, &mut icpusc, &mut rcpusc, 1);
        assert_eq!(rcpusc, 1.5_f32);
        assert_eq!(icpusc, -1, "IFLAG != 0 must not touch ICPUSC");

        // New reading 1.5 <= incoming 1.5: bump by 0.0001.
        let mut etime = FixedEtime { secs: 1.5 };
        let mut rcpusc = 1.5_f32;
        cputim(&mut etime, &mut icpusc, &mut rcpusc, 1);
        assert_eq!(rcpusc, 1.5_f32 + 0.0001_f32);
    }

    #[test]
    fn cputim_bump_can_round_away_in_single_precision() {
        // At 3725.75 the f32 spacing is 0.000244, so adding the single
        // precision literal 0.0001 rounds back to the same value. The oracle
        // does the same, which is why the golden pins this case.
        let mut etime = FixedEtime { secs: 3725.75 };
        let mut icpusc = -1_i32;
        let mut rcpusc = 3725.75_f32;
        cputim(&mut etime, &mut icpusc, &mut rcpusc, 1);
        assert_eq!(rcpusc, 3725.75_f32);
    }
}
