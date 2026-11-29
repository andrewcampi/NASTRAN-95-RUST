//! Port of `mis/fname.f` — return the BCD descriptor for a GINO file number.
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
//! `FIST` and `FIAT` are `COMMON` blocks owned by the caller, so they are
//! passed in as slices. The Fortran subscripts are 1-based; the accessors
//! below take the 1-based subscript and subtract one, so every line of the
//! transcription reads like the oracle.
//!
//! Three details are load-bearing and are reproduced exactly:
//!
//! * The loop bound is `FIST(2)*2 + 2`, so the last entry compared is
//!   `FIST(FIST(2)*2+1)`; the word at `FIST(2)*2+2` is the index of that
//!   entry and is never compared against `FILE`.
//! * `IF (K) 21,21,30` is a three-way branch: zero and negative both take
//!   the `NAME(1) = FILE` arm, only a strictly positive index reads `FIAT`.
//! * A miss returns the two Hollerith words ` (NO` and `NE) `, not blanks.
//!
//! The Fortran remains the oracle; `parity/golden/fname.txt` is captured
//! from `parity/drivers/fname.f` built against the pinned baseline.

/// `DATA NBLANK / 4H    /` — four blanks in one `INTEGER` word.
pub const NBLANK: i32 = 0x2020_2020;

/// `DATA NON1 / 4H (NO /` — the first word of the ` (NONE) ` miss marker.
pub const NON1: i32 = 0x4F4E_2820;

/// `DATA NON2 / 4HNE) /` — the second word of the ` (NONE) ` miss marker.
pub const NON2: i32 = 0x2029_454E;

/// 0-based index of the 1-based Fortran element `i`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE FNAME (FILE,NAME)`.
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
/// NAME(2) = NBLANK
/// RETURN
/// 30 IX = FIST(J+1) + 2
/// NAME(1) = FIAT(IX  )
/// NAME(2) = FIAT(IX+1)
/// ```
///
/// `fist` is `COMMON /XFIST/` and `fiat` is `COMMON /XFIAT/`. `name` is the
/// two-word `(2A4)` output; it is always written on every path.
pub fn fname(file: i32, name: &mut [i32; 2], fist: &[i32], fiat: &[i32]) {
    let n = fist[at(2)] * 2 + 2;
    let mut j = 3;
    while j <= n {
        if file == fist[at(j)] {
            // GO TO 20
            let k = fist[at(j + 1)];
            if k <= 0 {
                // IF (K) 21,21,30 — zero and negative share the 21 arm.
                name[0] = file;
                name[1] = NBLANK;
            } else {
                let ix = fist[at(j + 1)] + 2;
                name[0] = fiat[at(ix)];
                name[1] = fiat[at(ix + 1)];
            }
            return;
        }
        j += 2;
    }
    // Fell out of the loop: the file is not in the FIST table.
    name[0] = NON1;
    name[1] = NON2;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Render one `A4` word the way the oracle stores it: four characters in
    /// memory order, low byte first on a little-endian machine.
    fn a4(w: i32) -> String {
        w.to_le_bytes().iter().map(|&c| c as char).collect()
    }

    /// Fold non-printable bytes to '.', exactly as the driver does.
    fn text(name: &[i32; 2]) -> String {
        let mut s = String::new();
        for w in name {
            for c in w.to_le_bytes() {
                s.push(if (32..=126).contains(&c) {
                    c as char
                } else {
                    '.'
                });
            }
        }
        s
    }

    /// The exact fixed input of `parity/drivers/fname.f`.
    fn driver_output() -> String {
        let mut fist = [0i32; 100];
        let mut fiat = [0i32; 100];
        fist[1] = 3;
        fist[2] = 101;
        fist[3] = 1;
        fist[4] = 201;
        fist[5] = 0;
        fist[6] = 301;
        fist[7] = -2;
        // Past the loop bound: FNAME must never reach it.
        fist[8] = 999;
        fist[9] = 1;
        fiat[2] = 0x4341_5345; // 'CASE'
        fiat[3] = 0x2020_2020;

        let fin = [101, 201, 301, 150, 22, 0, 999];

        let mut out = String::new();
        for k in 0..7 {
            let mut name = [0i32; 2];
            fname(fin[k], &mut name, &fist, &fiat);
            out.push_str(&format!(
                "CASE {} FILE={:>4} NAME={:08X} {:08X}\n",
                k + 1,
                fin[k],
                name[0] as u32,
                name[1] as u32
            ));
            out.push_str(&format!("  TEXT=[{}]\n", text(&name)));
        }
        out
    }

    #[test]
    fn fname_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("fname_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/fname.txt");
        assert_eq!(got, want, "FNAME output differs from Fortran golden");
    }

    #[test]
    fn fname_reads_the_fiat_descriptor() {
        let mut fist = [0i32; 100];
        let mut fiat = [0i32; 100];
        fist[1] = 1;
        fist[2] = 101;
        fist[3] = 1;
        fiat[2] = 0x4341_5345;
        fiat[3] = 0x2020_2020;

        let mut name = [0i32; 2];
        fname(101, &mut name, &fist, &fiat);
        assert_eq!(a4(name[0]), "ESAC");
        assert_eq!(a4(name[1]), "    ");
    }

    #[test]
    fn fname_zero_and_negative_index_return_the_file_number() {
        let mut fist = [0i32; 100];
        let fiat = [0i32; 100];
        fist[1] = 2;
        fist[2] = 201;
        fist[3] = 0;
        fist[4] = 301;
        fist[5] = -2;

        let mut name = [0i32; 2];
        fname(201, &mut name, &fist, &fiat);
        assert_eq!(name, [201, NBLANK]);

        fname(301, &mut name, &fist, &fiat);
        assert_eq!(name, [301, NBLANK]);
    }

    #[test]
    fn fname_miss_returns_the_none_marker() {
        let fist = [0i32; 100];
        let fiat = [0i32; 100];
        let mut name = [0i32; 2];
        // FIST(2) is zero, so the loop body never runs.
        fname(150, &mut name, &fist, &fiat);
        assert_eq!(name, [NON1, NON2]);
        assert_eq!(text(&name), " (NONE) ");
    }

    #[test]
    fn fname_loop_bound_skips_the_last_index_word() {
        let mut fist = [0i32; 100];
        let fiat = [0i32; 100];
        // One entry: the loop compares FIST(3) only, never FIST(4).
        fist[1] = 1;
        fist[2] = 101;
        fist[3] = 1;
        // Park a second file number in the index slot; it must be ignored.
        fist[3] = 1;
        let mut name = [0i32; 2];
        fname(1, &mut name, &fist, &fiat);
        assert_eq!(name, [NON1, NON2]);
    }
}
