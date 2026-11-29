//! Port of `mis/fname.f` — return the BCD descriptor of a file number.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE FNAME (FILE,NAME)
//!       INTEGER FIAT,FILE,FIST,NAME(2)
//!       COMMON /XFIST / FIST(2)
//!       COMMON /XFIAT / FIAT(1)
//!       DATA    NBLANK/ 4H    /
//!       DATA    NON1  , NON2  / 4H (NO,4HNE) /
//!       N = FIST(2)*2 + 2
//!       DO 10 J=3,N,2
//!       IF (FILE .EQ. FIST(J)) GO TO 20
//!    10 CONTINUE
//!       NAME(1) = NON1
//!       NAME(2) = NON2
//!       RETURN
//!    20 K = FIST(J+1)
//!       IF (K) 21,21,30
//!    21 CONTINUE
//!       NAME(1) = FILE
//!       NAME(2) = NBLANK
//!       RETURN
//!    30 IX = FIST(J+1) + 2
//!       NAME(1) = FIAT(IX  )
//!       NAME(2) = FIAT(IX+1)
//!       RETURN
//!       END
//! ```
//!
//! `FNAME` looks the file number up in the file-status table `FIST` and
//! returns the two-word BCD name in `NAME(2)`. Three arms:
//!
//! * the file is not in `FIST` — `NAME` is the literal ` (NONE)`;
//! * the file is in `FIST` but its `FIAT` pointer is zero or negative (the
//!   file is purged) — `NAME(1)` is the file number and `NAME(2)` is blank;
//! * the file is in `FIST` with a positive `FIAT` pointer — `NAME` is the
//!   two-word descriptor stored at `FIAT(IX)` and `FIAT(IX+1)`.
//!
//! The `COMMON /XFIST/` and `COMMON /XFIAT/` blocks are not ported as
//! globals. They are carried in [`FnameState`] and passed in explicitly, so
//! the caller owns the storage. Both are 1-based in the oracle, and the
//! accessors take the 1-based subscript so the transcription below reads
//! like the Fortran.
//!
//! The `DO 10 J=3,N,2` loop is a `while` loop here: when `N < 3` the body
//! never runs and the not-found arm is taken, which is exactly what the
//! Fortran does.
//!
//! The Fortran remains the oracle; `parity/golden/fname.txt` is captured
//! from `parity/drivers/fname.f` built against the pinned baseline.

use crate::mis::mesage::a4;

/// `DATA NBLANK / 4H    /` — four blanks.
pub const NBLANK: i32 = a4("    ");

/// `DATA NON1 / 4H (NO /` — the first word of ` (NONE)`.
pub const NON1: i32 = a4(" (NO");

/// `DATA NON2 / 4HNE) /` — the second word of ` (NONE)`.
///
/// The oracle's Hollerith field is `4HNE)`, so the fourth character is the
/// closing parenthesis and the fifth is the blank that terminates the
/// field: the stored word is `NE) `, not `NE  `. The golden records the
/// bytes the baseline actually stores.
pub const NON2: i32 = a4("NE) ");

/// The `COMMON /XFIST/` and `COMMON /XFIAT/` storage `FNAME` reads.
///
/// `FIST` is declared `FIST(2)` in the oracle but is indexed up to
/// `FIST(2)*2 + 2`, so it is modelled as a flat vector with 1-based
/// accessors. `FIAT` is the file-attribute table, also 1-based.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FnameState {
    /// `COMMON /XFIST/ FIST(...)` — the file-status table.
    pub fist: Vec<i32>,
    /// `COMMON /XFIAT/ FIAT(...)` — the file-attribute table.
    pub fiat: Vec<i32>,
}

impl FnameState {
    /// A state with both tables zeroed and sized by the caller.
    pub fn new(fist_len: usize, fiat_len: usize) -> Self {
        Self {
            fist: vec![0; fist_len],
            fiat: vec![0; fiat_len],
        }
    }

    /// `FIST(i)` with a 1-based Fortran subscript.
    #[inline]
    pub fn fist(&self, i: i32) -> i32 {
        self.fist[(i - 1) as usize]
    }

    /// `FIST(i) = value` with a 1-based Fortran subscript.
    #[inline]
    pub fn set_fist(&mut self, i: i32, value: i32) {
        self.fist[(i - 1) as usize] = value;
    }

    /// `FIAT(i)` with a 1-based Fortran subscript.
    #[inline]
    pub fn fiat(&self, i: i32) -> i32 {
        self.fiat[(i - 1) as usize]
    }

    /// `FIAT(i) = value` with a 1-based Fortran subscript.
    #[inline]
    pub fn set_fiat(&mut self, i: i32, value: i32) {
        self.fiat[(i - 1) as usize] = value;
    }
}

/// Port of `SUBROUTINE FNAME`.
///
/// ```text
/// N = FIST(2)*2 + 2
/// DO 10 J=3,N,2
/// IF (FILE .EQ. FIST(J)) GO TO 20
/// 10 CONTINUE
/// NAME(1) = NON1
/// NAME(2) = NON2
/// RETURN
/// 20 K = FIST(J+1)
/// IF (K) 21,21,30
/// 21 NAME(1) = FILE
///    NAME(2) = NBLANK
///    RETURN
/// 30 IX = FIST(J+1) + 2
///    NAME(1) = FIAT(IX  )
///    NAME(2) = FIAT(IX+1)
/// ```
///
/// The arithmetic `IF (K) 21,21,30` sends both the negative and the zero
/// case to label 21, so the test below is `k <= 0`, not `k < 0`.
#[inline]
pub fn fname(st: &FnameState, file: i32, name: &mut [i32; 2]) {
    // N = FIST(2)*2 + 2
    let n = st.fist(2) * 2 + 2;

    // DO 10 J=3,N,2
    let mut j = 3;
    while j <= n {
        // IF (FILE .EQ. FIST(J)) GO TO 20
        if file == st.fist(j) {
            // 20 K = FIST(J+1)
            let k = st.fist(j + 1);
            // IF (K) 21,21,30
            if k <= 0 {
                // 21 NAME(1) = FILE ; NAME(2) = NBLANK
                name[0] = file;
                name[1] = NBLANK;
            } else {
                // 30 IX = FIST(J+1) + 2
                let ix = st.fist(j + 1) + 2;
                // NAME(1) = FIAT(IX) ; NAME(2) = FIAT(IX+1)
                name[0] = st.fiat(ix);
                name[1] = st.fiat(ix + 1);
            }
            return;
        }
        j += 2;
    }

    // NAME(1) = NON1 ; NAME(2) = NON2
    name[0] = NON1;
    name[1] = NON2;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The `FIST`/`FIAT` image seeded by `parity/drivers/fname.f`.
    fn seeded() -> FnameState {
        let mut st = FnameState::new(40, 40);
        st.set_fist(2, 4);
        st.set_fist(3, 101);
        st.set_fist(4, 0);
        st.set_fist(5, 102);
        st.set_fist(6, -3);
        st.set_fist(7, 103);
        st.set_fist(8, 5);
        st.set_fist(9, 104);
        st.set_fist(10, 7);
        st.set_fiat(7, a4("ABCD"));
        st.set_fiat(8, a4("EFGH"));
        st.set_fiat(9, a4("IJKL"));
        st.set_fiat(10, a4("MNOP"));
        st
    }

    /// Reproduces the text `parity/drivers/fname.f` prints.
    fn driver_output() -> String {
        let st = seeded();
        let files = [101, 102, 103, 104, 999, 105];
        let mut out = String::new();
        for (k, file) in files.iter().enumerate() {
            let mut name = [-1, -1];
            fname(&st, *file, &mut name);
            out.push_str(&format!(
                "CASE{:2} {:6} {:12} {:12} {:08X} {:08X}\n",
                k + 1,
                file,
                name[0],
                name[1],
                name[0] as u32,
                name[1] as u32
            ));
        }
        out
    }

    #[test]
    fn fname_parity() {
        let golden = include_str!("../../../../parity/golden/fname.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "FNAME output diverges from Fortran golden");
    }

    #[test]
    fn fname_missing_file_is_the_none_literal() {
        let st = seeded();
        let mut name = [0, 0];
        fname(&st, 999, &mut name);
        assert_eq!(name, [NON1, NON2]);
        assert_eq!(name, [a4(" (NO"), a4("NE) ")]);
    }

    #[test]
    fn fname_zero_and_negative_fiat_pointers_are_purged() {
        let st = seeded();
        let mut name = [0, 0];
        fname(&st, 101, &mut name);
        assert_eq!(name, [101, NBLANK]);
        fname(&st, 102, &mut name);
        assert_eq!(name, [102, NBLANK]);
    }

    #[test]
    fn fname_positive_fiat_pointer_reads_the_descriptor() {
        let st = seeded();
        let mut name = [0, 0];
        fname(&st, 103, &mut name);
        assert_eq!(name, [a4("ABCD"), a4("EFGH")]);
        fname(&st, 104, &mut name);
        assert_eq!(name, [a4("IJKL"), a4("MNOP")]);
    }

    #[test]
    fn fname_empty_fist_takes_the_not_found_arm() {
        let st = FnameState::new(4, 4);
        let mut name = [0, 0];
        fname(&st, 101, &mut name);
        assert_eq!(name, [NON1, NON2]);
    }
}
