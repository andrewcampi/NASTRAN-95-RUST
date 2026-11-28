//! Port of `mds/klock.f` — the current CPU time as an integer.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE KLOCK (ICPUSC)
//! C
//! C     THIS SUBROUTINE OBTAINS THE CURRENT CPU TIME AS AN INTEGER VALUE
//! C
//!       CALL CPUTIM (ICPUSC, ICPUSC, 0)
//!       RETURN
//!       END
//! ```
//!
//! `KLOCK` is a one-line adapter: it forwards the caller's variable to
//! `CPUTIM` twice and asks for the integer form (`IFLAG = 0`). The machine
//! dependent `CPUTIM` is not part of this ticket, so it is modelled as the
//! [`Cputim`] trait and supplied by the caller.
//!
//! Aliasing note: the Fortran passes the *same* variable as both `ICPUSC` and
//! `RCPUSC`. Rust cannot hand out two `&mut` to one word, so the trait is
//! given a single [`CpuWord`] that offers the integer and the `REAL` view of
//! that one word. A `CPUTIM` that writes the `REAL` view therefore overwrites
//! the integer view, exactly as the Fortran aliasing does.

/// The one storage word `KLOCK` passes to `CPUTIM` twice.
///
/// The Fortran variable is `INTEGER ICPUSC`, and the same word is also read
/// as `REAL RCPUSC` by `CPUTIM`. Both views are provided so a test double can
/// take either arm without the port inventing a second variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CpuWord(pub i32);

impl CpuWord {
    /// The `INTEGER ICPUSC` view.
    #[inline]
    pub fn as_int(self) -> i32 {
        self.0
    }

    /// `ICPUSC = value`.
    #[inline]
    pub fn set_int(&mut self, value: i32) {
        self.0 = value;
    }

    /// The `REAL RCPUSC` view of the same word.
    #[inline]
    pub fn as_real(self) -> f32 {
        f32::from_bits(self.0 as u32)
    }

    /// `RCPUSC = value`, which overwrites the integer view.
    #[inline]
    pub fn set_real(&mut self, value: f32) {
        self.0 = value.to_bits() as i32;
    }
}

/// The machine dependent `CPUTIM` that `KLOCK` calls.
///
/// The real routine is `mds/cputim.f` (an `ETIME` wrapper on the pinned
/// baseline) and is not part of this ticket.
pub trait Cputim {
    /// `CALL CPUTIM (ICPUSC, RCPUSC, IFLAG)` where `ICPUSC` and `RCPUSC` are
    /// the same word.
    fn cputim(&mut self, word: &mut CpuWord, iflag: i32);
}

/// Port of `SUBROUTINE KLOCK`.
///
/// ```text
/// CALL CPUTIM (ICPUSC, ICPUSC, 0)
/// ```
///
/// `word` is the caller's `ICPUSC`; `KLOCK` does not initialise it, it only
/// forwards it. `IFLAG` is the literal `0` from the source, which selects
/// `CPUTIM`'s integer form.
#[inline]
pub fn klock<C: Cputim>(cputim: &mut C, word: &mut CpuWord) {
    cputim.cputim(word, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test double for `mds/cputim.f`, matching the stub in
    /// `parity/drivers/klock.f`.
    struct RecordingCputim {
        iflag: i32,
        ncalls: i32,
    }

    impl Cputim for RecordingCputim {
        fn cputim(&mut self, word: &mut CpuWord, iflag: i32) {
            self.ncalls += 1;
            self.iflag = iflag;
            if iflag == 0 {
                word.set_int(100 * self.ncalls + 7);
            } else {
                word.set_real(1.5);
            }
        }
    }

    /// Reproduces the text `parity/drivers/klock.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=3 {
            let mut cputim = RecordingCputim {
                iflag: -99,
                ncalls: 0,
            };
            let mut word = CpuWord(-1);
            klock(&mut cputim, &mut word);
            out.push_str(&format!(
                "CASE {} {:12} {:3} {:3}\n",
                k,
                word.as_int(),
                cputim.iflag,
                cputim.ncalls
            ));
        }
        out
    }

    #[test]
    fn klock_parity() {
        let golden = include_str!("../../../../parity/golden/klock.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "KLOCK output diverges from Fortran golden");
    }

    #[test]
    fn klock_calls_cputim_once_with_iflag_zero() {
        let mut cputim = RecordingCputim {
            iflag: -99,
            ncalls: 0,
        };
        let mut word = CpuWord(-1);
        klock(&mut cputim, &mut word);
        assert_eq!(cputim.ncalls, 1, "KLOCK must call CPUTIM exactly once");
        assert_eq!(cputim.iflag, 0, "KLOCK must pass the literal IFLAG = 0");
        assert_eq!(word.as_int(), 107);
    }

    #[test]
    fn klock_does_not_initialise_the_word() {
        // KLOCK only forwards the caller's variable: a CPUTIM that writes
        // nothing leaves the incoming value untouched.
        struct Noop;
        impl Cputim for Noop {
            fn cputim(&mut self, _word: &mut CpuWord, _iflag: i32) {}
        }
        let mut word = CpuWord(-12345);
        klock(&mut Noop, &mut word);
        assert_eq!(word.as_int(), -12345);
    }

    #[test]
    fn cpu_word_real_view_aliases_the_integer_view() {
        // The Fortran passes one variable as both ICPUSC and RCPUSC, so a
        // write through the REAL view must be visible through the INTEGER
        // view.
        let mut word = CpuWord(0);
        word.set_real(1.5);
        assert_eq!(word.as_real(), 1.5);
        assert_eq!(word.as_int(), 1.5f32.to_bits() as i32);
        word.set_int(7);
        assert_eq!(word.as_int(), 7);
        assert_eq!(word.as_real(), f32::from_bits(7));
    }
}
