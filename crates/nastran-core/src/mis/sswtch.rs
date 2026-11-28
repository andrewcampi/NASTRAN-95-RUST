//! Port of `mis/sswtch.f` — sense-switch query and link diagnostic setup.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE SSWTCH (NBIT,L)
//!       EXTERNAL        LSHIFT,RSHIFT,ANDF
//!       INTEGER         SWITCH,ANDF,RSHIFT,RENTER
//!       COMMON /SYSTEM/ XSYS(78),SWITCH(3)
//!       COMMON /XLINK / LXLINK,MAXLNK
//!       COMMON /SEM   / DUMMY(3),NS(1)
//!       DATA    RENTER/ 4HREEN /
//!       L = 0
//!       IF (IRET .EQ.  1) RETURN
//!       IF (NBIT .GT. 31) GO TO 10
//!       IF (ANDF(LSHIFT(1,NBIT-1),SWITCH(1)) .NE. 0) L = 1
//!       RETURN
//!    10 NBIT2 = NBIT - 31
//!       IF (ANDF(LSHIFT(1,NBIT2-1),SWITCH(2)) .NE. 0) L = 1
//!       RETURN
//!       ENTRY PRESSW (NBIT,L)
//!       IRET = 0
//!       IF (NBIT .EQ. RENTER) RETURN
//!       IF (SWITCH(3)+SWITCH(2) .EQ. 0) IRET = 1
//!       I = 32 - MAXLNK
//!       IF (RSHIFT(SWITCH(2),I) .EQ. 0) GO TO 40
//!       DO 20 I = 1,MAXLNK
//!       IF (NBIT .EQ. NS(I)) GO TO 30
//!    20 CONTINUE
//!       I = 0
//!       IF (NBIT .EQ. NS (16)) I = 5
//!       IF (NBIT .EQ. NS (17)) I = 8
//!       IF (NBIT .EQ. NS (18)) I = 13
//!       IF (NBIT .EQ. NS (19)) I = 6
//!       IF (NBIT .EQ. NS (20)) I = 2
//!       IF (NBIT .EQ. NS (21)) I = 9
//!       IF (NBIT .EQ. NS (22)) I = 11
//!       IF (NBIT .EQ. NS (23)) I = 15
//!       IF (I .NE. 0) GO TO 30
//!       GO TO 40
//!    30 NBIT2 = I + 31 - MAXLNK
//!       IF (ANDF(LSHIFT(1,NBIT2),SWITCH(2)) .EQ. 0) IRET = 1
//!    40 IF (IRET .EQ. 0) SWITCH(1) = SWITCH(3)
//!       RETURN
//!       END
//! ```
//!
//! # State
//!
//! `SSWTCH` and `PRESSW` are two entry points into one routine, so they share
//! one set of local variables. `IRET` in particular persists between calls:
//! once `PRESSW` sets it to 1, every later `SSWTCH` returns 0 without looking
//! at any switch bit. [`Sswtch`] is that shared state, and the two methods are
//! the two entry points.
//!
//! `L` is an `INTEGER` output argument. `SSWTCH` always assigns it; `PRESSW`
//! never does, so a caller of `PRESSW` keeps whatever it passed in. Both
//! methods therefore take `l: &mut i32` and only `sswtch` writes it.
//!
//! # Machine bit routines
//!
//! `LSHIFT`, `RSHIFT` and `ANDF` are machine routines in the oracle. They are
//! reproduced as [`lshift`], [`rshift`] and [`andf`] with the semantics the
//! pinned baseline's machine layer has: a logical shift of the 32-bit word
//! and a bitwise AND. `RSHIFT` is a *logical* shift, so it zero-fills.
//!
//! # `NS` bounds
//!
//! The oracle declares `NS(1)` but indexes `NS(16)`..`NS(23)`; the real
//! `COMMON /SEM/` block is larger than the declaration says. [`Sswtch::ns`]
//! must therefore hold at least 23 words, and indexing is unchecked in the
//! Fortran sense — a short vector panics rather than silently reading zero.
//!
//! The Fortran remains the oracle; `parity/golden/sswtch.txt` is captured
//! from `parity/drivers/sswtch.f` built against the pinned baseline.

/// `DATA RENTER / 4HREEN /` — the four characters `R`,`E`,`E`,`N` stored
/// little-endian in one `INTEGER` word.
pub const RENTER: i32 = i32::from_le_bytes([b'R', b'E', b'E', b'N']);

/// Number of `INTEGER` words in `COMMON /SYSTEM/ SWITCH(3)`.
pub const SWITCH_LEN: usize = 3;

/// Smallest `NS` length the routine can index: it reads `NS(23)`.
pub const NS_MIN_LEN: usize = 23;

/// `LSHIFT ( I, N )` — logical left shift of the 32-bit word.
#[inline]
pub fn lshift(i: i32, n: i32) -> i32 {
    ((i as u32) << n) as i32
}

/// `RSHIFT ( I, N )` — logical right shift of the 32-bit word, zero-filling.
#[inline]
pub fn rshift(i: i32, n: i32) -> i32 {
    ((i as u32) >> n) as i32
}

/// `ANDF ( I, J )` — bitwise AND.
#[inline]
pub fn andf(i: i32, j: i32) -> i32 {
    i & j
}

/// The shared state of `SSWTCH` / `PRESSW`.
///
/// Holds the `COMMON` words the routine reads and writes plus the local
/// `IRET` that persists between calls because both entry points share one
/// set of local storage.
#[derive(Clone, Debug)]
pub struct Sswtch {
    /// `COMMON /SYSTEM/ SWITCH(3)` — the three sense-switch words.
    pub switch: [i32; SWITCH_LEN],
    /// `COMMON /XLINK/ MAXLNK` — the number of link names in `NS`.
    pub maxlnk: i32,
    /// `COMMON /SEM/ NS(1)` — the link name table. Must hold at least
    /// [`NS_MIN_LEN`] words.
    pub ns: Vec<i32>,
    /// The local `IRET`, shared by both entry points.
    pub iret: i32,
}

impl Sswtch {
    /// Build the state from the `COMMON` words. `iret` starts at 0, which is
    /// what the first `PRESSW` call establishes anyway.
    pub fn new(switch: [i32; SWITCH_LEN], maxlnk: i32, ns: Vec<i32>) -> Self {
        assert!(
            ns.len() >= NS_MIN_LEN,
            "NS must hold at least {} words, the oracle indexes NS(23)",
            NS_MIN_LEN
        );
        Self {
            switch,
            maxlnk,
            ns,
            iret: 0,
        }
    }
}

impl Sswtch {
    /// Port of `SUBROUTINE SSWTCH ( NBIT, L )`.
    ///
    /// Sets `*l = 1` when sense-switch bit `nbit` is on, else `*l = 0`.
    /// Bits 1..31 live in `SWITCH(1)`; bits 32..63 live in `SWITCH(2)` with
    /// the bit number rebased by 31.
    pub fn sswtch(&mut self, nbit: i32, l: &mut i32) {
        // L = 0
        *l = 0;

        // IF (IRET .EQ. 1) RETURN
        if self.iret == 1 {
            return;
        }

        // IF (NBIT .GT. 31) GO TO 10
        if nbit > 31 {
            // 10 NBIT2 = NBIT - 31
            let nbit2 = nbit - 31;
            // IF (ANDF(LSHIFT(1,NBIT2-1),SWITCH(2)) .NE. 0) L = 1
            if andf(lshift(1, nbit2 - 1), self.switch[1]) != 0 {
                *l = 1;
            }
            return;
        }

        // IF (ANDF(LSHIFT(1,NBIT-1),SWITCH(1)) .NE. 0) L = 1
        if andf(lshift(1, nbit - 1), self.switch[0]) != 0 {
            *l = 1;
        }
    }
}

impl Sswtch {
    /// Port of `ENTRY PRESSW ( NBIT, L )`.
    ///
    /// Sets up the diagnostic bits for one link. `l` is *not* assigned by
    /// this entry point, exactly as in the oracle.
    pub fn pressw(&mut self, nbit: i32, _l: &mut i32) {
        // IRET = 0
        self.iret = 0;

        // IF (NBIT .EQ. RENTER) RETURN
        if nbit == RENTER {
            return;
        }

        // IF (SWITCH(3)+SWITCH(2) .EQ. 0) IRET = 1
        if self.switch[2].wrapping_add(self.switch[1]) == 0 {
            self.iret = 1;
        }

        // I = 32 - MAXLNK
        let mut i = 32 - self.maxlnk;

        // IF (RSHIFT(SWITCH(2),I) .EQ. 0) GO TO 40
        if rshift(self.switch[1], i) == 0 {
            self.pressw_tail();
            return;
        }

        // DO 20 I = 1,MAXLNK / IF (NBIT .EQ. NS(I)) GO TO 30 / 20 CONTINUE
        let mut matched = 0;
        let mut k = 1;
        while k <= self.maxlnk {
            if nbit == self.ns[(k - 1) as usize] {
                matched = k;
                break;
            }
            k += 1;
        }

        if matched == 0 {
            // I = 0
            i = 0;
            // The eight special-case names, in oracle order.
            if nbit == self.ns[15] {
                i = 5;
            }
            if nbit == self.ns[16] {
                i = 8;
            }
            if nbit == self.ns[17] {
                i = 13;
            }
            if nbit == self.ns[18] {
                i = 6;
            }
            if nbit == self.ns[19] {
                i = 2;
            }
            if nbit == self.ns[20] {
                i = 9;
            }
            if nbit == self.ns[21] {
                i = 11;
            }
            if nbit == self.ns[22] {
                i = 15;
            }
            // IF (I .NE. 0) GO TO 30 / GO TO 40
            if i == 0 {
                self.pressw_tail();
                return;
            }
        } else {
            i = matched;
        }

        // 30 NBIT2 = I + 31 - MAXLNK
        let nbit2 = i + 31 - self.maxlnk;
        // IF (ANDF(LSHIFT(1,NBIT2),SWITCH(2)) .EQ. 0) IRET = 1
        if andf(lshift(1, nbit2), self.switch[1]) == 0 {
            self.iret = 1;
        }

        self.pressw_tail();
    }

    /// Label 40: `IF (IRET .EQ. 0) SWITCH(1) = SWITCH(3)`.
    fn pressw_tail(&mut self) {
        if self.iret == 0 {
            self.switch[0] = self.switch[2];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{andf, lshift, rshift, Sswtch, RENTER};

    /// The driver's `NS` table: `NS(1..8)` are the link names searched by the
    /// `DO 20` loop, `NS(16..23)` the special-case names, the rest zero.
    fn seed_ns() -> Vec<i32> {
        let mut ns = vec![0i32; 23];
        for k in 1..=8 {
            ns[k - 1] = 1000 + k as i32;
        }
        for k in 16..=23 {
            ns[k - 1] = 2000 + k as i32;
        }
        ns
    }

    /// The driver's fixed initial state: `MAXLNK = 8`, all switches zero.
    fn seed() -> Sswtch {
        Sswtch::new([0, 0, 0], 8, seed_ns())
    }

    /// Emit exactly the text produced by `parity/drivers/sswtch.f`.
    ///
    /// The driver starts with `PRESSW(RENTER)` so the shared `IRET` is
    /// defined before any `SSWTCH` call, then walks the thirteen steps below.
    /// `L` is reset to -7 before every call, which is how the golden shows
    /// that `PRESSW` never assigns it.
    fn driver_output() -> String {
        let mut s = seed();
        let mut out = String::new();

        // (step, call, nbit, switch(1), switch(2), switch(3)) — switch values
        // are applied before the call; None means "leave as is".
        let steps: [(bool, i32, Option<i32>, Option<i32>, Option<i32>); 13] = [
            (false, RENTER, None, None, None),
            (true, 1, Some(1), None, None),
            (true, 1, Some(0), None, None),
            (true, 31, Some(1073741824), None, None),
            (true, 32, None, Some(1), None),
            (true, 63, None, Some(i32::MIN), None),
            (false, 1001, None, Some(0), Some(0)),
            (true, 1, Some(1), None, None),
            (false, RENTER, None, None, None),
            (false, 1001, Some(0), Some(16777216), Some(55)),
            (false, 1001, Some(0), Some(33554432), Some(66)),
            (false, 2016, Some(0), Some(268435456), Some(77)),
            (false, 9999, Some(0), Some(16777216), Some(88)),
        ];

        for (k, &(is_sswtch, nbit, s1, s2, s3)) in steps.iter().enumerate() {
            if let Some(v) = s1 {
                s.switch[0] = v;
            }
            if let Some(v) = s2 {
                s.switch[1] = v;
            }
            if let Some(v) = s3 {
                s.switch[2] = v;
            }

            let mut l = -7;
            if is_sswtch {
                s.sswtch(nbit, &mut l);
            } else {
                s.pressw(nbit, &mut l);
            }

            out.push_str(&format!(
                "STEP {:2} L={:2} SWITCH={:12}{:12}{:12}\n",
                k + 1,
                l,
                s.switch[0],
                s.switch[1],
                s.switch[2]
            ));
        }
        out
    }

    #[test]
    fn sswtch_parity() {
        let golden = include_str!("../../../../parity/golden/sswtch.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "SSWTCH output diverges from Fortran golden");
    }

    #[test]
    fn bit_routines_are_logical_shifts() {
        assert_eq!(lshift(1, 0), 1);
        assert_eq!(lshift(1, 30), 1073741824);
        assert_eq!(lshift(1, 31), i32::MIN);
        // RSHIFT zero-fills, so the sign bit does not propagate.
        assert_eq!(rshift(i32::MIN, 31), 1);
        assert_eq!(rshift(-1, 24), 255);
        assert_eq!(andf(0b1100, 0b1010), 0b1000);
    }

    #[test]
    fn sswtch_reads_switch1_below_32_and_switch2_above() {
        let mut s = seed();
        let mut l = 0;

        // Bit 1 is SWITCH(1) bit 0.
        s.switch[0] = 1;
        s.sswtch(1, &mut l);
        assert_eq!(l, 1);

        // Bit 31 is SWITCH(1) bit 30.
        s.switch[0] = 1073741824;
        s.sswtch(31, &mut l);
        assert_eq!(l, 1);

        // Bit 32 is SWITCH(2) bit 0, i.e. rebased by 31.
        s.switch[0] = 0;
        s.switch[1] = 1;
        s.sswtch(32, &mut l);
        assert_eq!(l, 1);

        // Bit 63 is SWITCH(2) bit 31.
        s.switch[1] = i32::MIN;
        s.sswtch(63, &mut l);
        assert_eq!(l, 1);

        // A clear bit yields 0.
        s.switch[1] = 0;
        s.sswtch(63, &mut l);
        assert_eq!(l, 0);
    }

    #[test]
    fn sswtch_returns_zero_immediately_once_iret_is_one() {
        let mut s = seed();
        let mut l = 0;

        // PRESSW with SWITCH(3)+SWITCH(2) = 0 latches IRET = 1.
        s.pressw(1001, &mut l);
        assert_eq!(s.iret, 1);

        // The bit is set, but SSWTCH short-circuits before reading it.
        s.switch[0] = 1;
        s.sswtch(1, &mut l);
        assert_eq!(l, 0);

        // PRESSW(RENTER) clears IRET again.
        s.pressw(RENTER, &mut l);
        assert_eq!(s.iret, 0);
        s.sswtch(1, &mut l);
        assert_eq!(l, 1);
    }

    #[test]
    fn pressw_never_assigns_l() {
        let mut s = seed();
        let mut l = -7;
        s.pressw(RENTER, &mut l);
        assert_eq!(l, -7);
        s.pressw(1001, &mut l);
        assert_eq!(l, -7);
    }

    #[test]
    fn pressw_copies_switch3_into_switch1_only_when_iret_is_zero() {
        let mut s = seed();
        let mut l = 0;

        // Bit 24 of SWITCH(2) is set, so the DO 20 loop runs and NS(1)
        // matches; NBIT2 = 1 + 31 - 8 = 24 is set, so IRET stays 0.
        s.switch = [0, 16777216, 55];
        s.pressw(1001, &mut l);
        assert_eq!(s.iret, 0);
        assert_eq!(s.switch[0], 55);

        // Same match, but bit 24 clear -> IRET = 1 and SWITCH(1) untouched.
        s.switch = [0, 33554432, 66];
        s.pressw(1001, &mut l);
        assert_eq!(s.iret, 1);
        assert_eq!(s.switch[0], 0);
    }

    #[test]
    fn pressw_special_case_ns16_maps_to_i_five() {
        let mut s = seed();
        let mut l = 0;
        // NS(16) = 2016 -> I = 5 -> NBIT2 = 5 + 31 - 8 = 28.
        s.switch = [0, 268435456, 77];
        s.pressw(2016, &mut l);
        assert_eq!(s.iret, 0);
        assert_eq!(s.switch[0], 77);
    }
}
