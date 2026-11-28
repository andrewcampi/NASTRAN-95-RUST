//! Port of `mis/tmtogo.f` — seconds of run time remaining.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE TMTOGO (TOGO)
//! C
//! C     TO COMPUTE THE TIME (IN SECONDS) REMAINING
//! C
//!       INTEGER TBEGIN, TPROB,TNOW,TOGO
//!       COMMON /SYSTEM/ XSYS(17),TMBEGN
//!       COMMON /STIME / TPROB
//! C
//! C     GET PRESENT TIME
//! C
//!       CALL KLOCK (TNOW)
//! C
//! C     COMPUTE TIME TO GO
//! C
//!       TBEGIN = TMBEGN
//!       TOGO = TPROB - (TNOW - TBEGIN)
//!       RETURN
//!       END
//! ```
//!
//! The only external dependency is `KLOCK`, the machine clock. It is not
//! ported: the caller supplies the current clock reading `TNOW`, which is
//! exactly what `KLOCK` returns. `TPROB` (from `COMMON /STIME/`) is likewise
//! an explicit parameter, so the routine has no hidden state.
//!
//! # The `TMBEGN` implicit-typing quirk
//!
//! `TMBEGN` is **not** in the `INTEGER TBEGIN, TPROB,TNOW,TOGO` declaration
//! and the routine has no `IMPLICIT NONE`, so the implicit `T -> REAL` rule
//! makes `TMBEGN` a `REAL` word of `COMMON /SYSTEM/`. The statement
//! `TBEGIN = TMBEGN` is therefore a `REAL -> INTEGER` conversion, which
//! truncates toward zero. That is the oracle's behaviour and it is
//! reproduced here: [`tmtogo`] takes `tmbegin` as an `f32` and truncates it
//! with `as i32`, which is the same truncation-toward-zero conversion.
//!
//! The arithmetic is otherwise transcribed verbatim: `TBEGIN = TMBEGN` is a
//! separate assignment, and the subtraction is `TPROB - (TNOW - TBEGIN)`
//! with the parenthesised difference evaluated first. No reassociation is
//! applied.
//!
//! The Fortran remains the oracle; `parity/golden/tmtogo.txt` is captured
//! from `parity/drivers/tmtogo.f` built against the pinned baseline.

/// Port of `SUBROUTINE TMTOGO ( TOGO )`.
///
/// `tnow` is the value `KLOCK` would have returned, `tmbegin` is `TMBEGN`
/// from `COMMON /SYSTEM/` — a `REAL` because of implicit typing — and
/// `tprob` is `TPROB` from `COMMON /STIME/`. Returns `TOGO`, the seconds
/// remaining.
pub fn tmtogo(tnow: i32, tmbegin: f32, tprob: i32) -> i32 {
    // TBEGIN = TMBEGN   (REAL -> INTEGER, truncation toward zero)
    let tbegin = tmbegin as i32;

    // TOGO = TPROB - (TNOW - TBEGIN)
    tprob - (tnow - tbegin)
}

#[cfg(test)]
mod tests {
    use super::tmtogo;

    /// Emit exactly the text produced by `parity/drivers/tmtogo.f`.
    ///
    /// The driver's `KLOCK` stand-in returns the fixed `TNOW` below, so the
    /// clock reading is an input, not a source of nondeterminism. `TMBEGN`
    /// is printed with `F10.3`, matching the driver's `FORMAT`.
    fn driver_output() -> String {
        // (TMBEGN, TNOW, TPROB) per case, in driver order.
        let cases: [(f32, i32, i32); 7] = [
            (1000.0, 1300, 5000),
            (1000.75, 1300, 5000),
            (1000.0, 1000, 5000),
            (1000.0, 900, 5000),
            (1000.0, 2000, 500),
            (-2.5, 0, 100),
            (0.0, 0, 0),
        ];

        let mut out = String::new();
        for (k, &(tmbegin, tnow, tprob)) in cases.iter().enumerate() {
            let togo = tmtogo(tnow, tmbegin, tprob);
            out.push_str(&format!(
                "CASE {} TBEGIN={:10.3} TNOW={:8} TPROB={:8} TOGO={:8}\n",
                k + 1,
                tmbegin,
                tnow,
                tprob,
                togo
            ));
        }
        out
    }

    #[test]
    fn tmtogo_parity() {
        let golden = include_str!("../../../../parity/golden/tmtogo.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "TMTOGO output diverges from Fortran golden");
    }

    #[test]
    fn tmtogo_elapsed_is_measured_from_tmbegin() {
        // Elapsed = TNOW - TBEGIN, so a clock that has not advanced leaves
        // the full TPROB remaining.
        assert_eq!(tmtogo(1000, 1000.0, 5000), 5000);
        // A clock that went backwards adds the difference back.
        assert_eq!(tmtogo(900, 1000.0, 5000), 5100);
        // The parenthesised difference is evaluated first: 500 - (2000-1000).
        assert_eq!(tmtogo(2000, 1000.0, 500), -500);
    }

    #[test]
    fn tmtogo_tmbegin_is_real_and_truncates_toward_zero() {
        // TMBEGN is implicitly REAL, so TBEGIN = TMBEGN truncates toward
        // zero: 1000.75 -> 1000 and -2.5 -> -2.
        assert_eq!(tmtogo(1300, 1000.75, 5000), 4700);
        assert_eq!(tmtogo(0, -2.5, 100), 98);
        // A fractional part alone must not shift the result.
        assert_eq!(tmtogo(1300, 1000.0, 5000), tmtogo(1300, 1000.75, 5000));
    }
}
