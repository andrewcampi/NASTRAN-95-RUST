//! Port of `mds/nastim.f` — the clock split into hours, minutes, seconds.
//!
//! Literal transcription of the Fortran oracle (as built by
//! `scripts/build-baseline.sh`, i.e. after `patches/nastran95.patch`):
//!
//! ```text
//!       SUBROUTINE NASTIM (IHR, IMN, ISC, CPUSEC)
//!       REAL ARRAY(2), T
//!       CALL ETIME(ARRAY,T)
//!       SECS   = ARRAY(2)
//!       IHR    = SECS / 3600.
//!       IMN    = ( SECS - 3600.*IHR ) / 60.
//!       ISC    = SECS - ( 3600.*IHR ) - ( 60.*IMN )
//!       CPUSEC = SECS
//!       RETURN
//!       END
//! ```
//!
//! `ETIME` is the machine dependent clock and is not part of this ticket, so
//! it is modelled as the [`Etime`] trait and supplied by the caller. The
//! arithmetic is transcribed verbatim: single precision throughout, the
//! `REAL` to `INTEGER` assignments truncate toward zero, and the operand
//! order of `ISC` is the Fortran left-to-right
//! `SECS - (3600.*IHR) - (60.*IMN)`. No FMA, no fast-math, no reordering.

/// What the machine dependent `ETIME` returns.
///
/// `CALL ETIME(ARRAY,T)` fills `ARRAY(1)` with the user time, `ARRAY(2)` with
/// the system time, and `T` with the total. `NASTIM` reads `ARRAY(2)` only,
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

/// The machine dependent `ETIME` that `NASTIM` calls.
///
/// The real routine is the `ETIME` intrinsic on the pinned baseline and is
/// not part of this ticket.
pub trait Etime {
    /// `CALL ETIME(ARRAY,T)`.
    fn etime(&mut self) -> EtimeReading;
}

/// Port of `SUBROUTINE NASTIM (IHR, IMN, ISC, CPUSEC)`.
///
/// `SECS` is `ARRAY(2)` from `ETIME`. `IHR`, `IMN` and `ISC` are `INTEGER`
/// dummies, so each `REAL` expression is truncated toward zero on assignment;
/// `CPUSEC` receives `SECS` unchanged.
#[inline]
pub fn nastim<E: Etime>(
    etime: &mut E,
    ihr: &mut i32,
    imn: &mut i32,
    isc: &mut i32,
    cpu_sec: &mut f32,
) {
    let reading = etime.etime();
    let secs = reading.system;

    // IHR = SECS / 3600.
    *ihr = (secs / 3600.0) as i32;
    // IMN = ( SECS - 3600.*IHR ) / 60.
    *imn = ((secs - 3600.0 * *ihr as f32) / 60.0) as i32;
    // ISC = SECS - ( 3600.*IHR ) - ( 60.*IMN )
    *isc = (secs - (3600.0 * *ihr as f32) - (60.0 * *imn as f32)) as i32;
    // CPUSEC = SECS
    *cpu_sec = secs;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for the `ETIME` intrinsic, matching `DRVETIME` in
    /// `parity/drivers/nastim.f`: `ARRAY(1) = SECS*0.25`, `ARRAY(2) = SECS`,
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

    /// The fixed clock readings `parity/drivers/nastim.f` feeds to `NASTIM`.
    const CASES: [f32; 7] = [
        0.0, 0.5, 59.99, 3600.0, 3725.75, 12345.678, 86399.5,
    ];

    /// Emit exactly the text produced by `parity/drivers/nastim.f`.
    fn driver_output() -> String {
        let mut out = String::new();
        for (i, secs) in CASES.iter().enumerate() {
            let mut etime = FixedEtime { secs: *secs };
            let (mut ihr, mut imn, mut isc) = (-1_i32, -1_i32, -1_i32);
            let mut cpu_sec = -1.0_f32;
            nastim(&mut etime, &mut ihr, &mut imn, &mut isc, &mut cpu_sec);
            out.push_str(&format!(
                "CASE {} {:>6} {:>3} {:>3} {}\n",
                i + 1,
                ihr,
                imn,
                isc,
                es24_16e3(cpu_sec)
            ));
        }
        out
    }

    #[test]
    fn nastim_matches_fortran_golden() {
        let golden = include_str!("../../../../parity/golden/nastim.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "NASTIM output diverges from Fortran golden");
    }

    #[test]
    fn nastim_splits_seconds_like_the_oracle() {
        // 3725.75 s = 1 h 2 min 5.75 s; the seconds field truncates to 5.
        let mut etime = FixedEtime { secs: 3725.75 };
        let (mut ihr, mut imn, mut isc) = (0_i32, 0_i32, 0_i32);
        let mut cpu_sec = 0.0_f32;
        nastim(&mut etime, &mut ihr, &mut imn, &mut isc, &mut cpu_sec);
        assert_eq!((ihr, imn, isc), (1, 2, 5));
        assert_eq!(cpu_sec, 3725.75_f32);
    }

    #[test]
    fn nastim_reads_array_two_not_the_total() {
        // NASTIM takes SECS from ARRAY(2); the total T is ignored.
        struct SplitEtime;
        impl Etime for SplitEtime {
            fn etime(&mut self) -> EtimeReading {
                EtimeReading {
                    user: 1.0,
                    system: 7200.0,
                    total: 999_999.0,
                }
            }
        }
        let (mut ihr, mut imn, mut isc) = (0_i32, 0_i32, 0_i32);
        let mut cpu_sec = 0.0_f32;
        nastim(&mut SplitEtime, &mut ihr, &mut imn, &mut isc, &mut cpu_sec);
        assert_eq!((ihr, imn, isc), (2, 0, 0));
        assert_eq!(cpu_sec, 7200.0_f32);
    }
}
