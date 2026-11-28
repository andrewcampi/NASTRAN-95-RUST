//! Port of `mds/bldpkn.f` — begin a packed matrix string, choosing the
//! string control block.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE BLDPKN ( FILE, BLOCK,  MCB )
//!       INCLUDE 'PAKBLK.COM'
//!       INCLUDE 'DSIOF.COM'
//!       INTEGER FILE, BLOCK( 15 ), MCB( 7 )
//!       NAME = FILE
//!       IF ( BLOCK( 1) .EQ. 0 ) GO TO 10
//!       CALL DSBPNK ( BLOCK, MCB )
//!       GO TO 20
//! 10    CALL DSBPNK ( IBLKA, MCB )
//! 20    CONTINUE
//!       RETURN
//!       END
//! ```
//!
//! `BLDPKN` is a thin dispatcher: it stores `FILE` in `NAME` and then hands
//! either the caller's `BLOCK` or the internal `IBLKA` (from `COMMON
//! /PAKBLK/`) to `DSBPNK`, depending on whether `BLOCK(1)` is zero.
//!
//! The `COMMON` blocks (`/PAKBLK/` from `PAKBLK.COM`, `/DSIO/` from
//! `DSIOF.COM`) are *not* ported as globals. `IBLKA` is an explicit
//! parameter and `NAME` is passed to the callback, so the routine has no
//! hidden state.
//!
//! `DSBPNK` is a separate module and is *not* part of this ticket, so the
//! call is modelled as a caller-supplied callback. It receives the chosen
//! block, the `MCB` array, and `NAME` (which the real `DSBPNK` reads from
//! `COMMON /DBM/`).
//!
//! The Fortran remains the oracle; `parity/golden/bldpkn.txt` is captured
//! from `parity/drivers/bldpkn.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// Number of `INTEGER` words in the Fortran `MCB(7)` dummy argument.
pub const MCB_LEN: usize = 7;

/// 0-based index of the 1-based Fortran element `i`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE BLDPKN ( FILE, BLOCK, MCB )`.
///
/// * `file` — the `FILE` argument; stored in `NAME` and passed to `DSBPNK`.
/// * `block` — the caller's `INTEGER BLOCK(15)` string control block.
/// * `iblka` — `IBLKA` from `COMMON /PAKBLK/`, used when `BLOCK(1)` is zero.
/// * `mcb` — the `INTEGER MCB(7)` matrix control block, passed through.
/// * `dsbpnk` — the `DSBPNK` entry point, called with the chosen block, the
///   `MCB` array, and `NAME`.
///
/// The statements are in the exact source order of `mds/bldpkn.f`.
pub fn bldpkn<F>(
    file: i32,
    block: &mut [i32; BLOCK_LEN],
    iblka: &mut [i32; BLOCK_LEN],
    mcb: &mut [i32; MCB_LEN],
    mut dsbpnk: F,
) where
    F: FnMut(&mut [i32; BLOCK_LEN], &mut [i32; MCB_LEN], i32),
{
    // NAME = FILE
    let name = file;

    // IF ( BLOCK( 1) .EQ. 0 ) GO TO 10
    if block[at(1)] == 0 {
        // 10 CALL DSBPNK ( IBLKA, MCB )
        dsbpnk(iblka, mcb, name);
    } else {
        // CALL DSBPNK ( BLOCK, MCB )
        dsbpnk(block, mcb, name);
    }
    // 20 CONTINUE
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `FILE` used by `parity/drivers/bldpkn.f`.
    const FILE: i32 = 101;

    /// Emits exactly the text `parity/drivers/bldpkn.f` writes.
    ///
    /// Three cases cover both branches of the `BLOCK(1)` test: non-zero
    /// (the caller's block is used), zero (the internal `IBLKA` is used),
    /// and a negative non-zero value (still the caller's block).
    fn driver_output() -> String {
        // BLOCK(1) on entry; 0 selects the internal IBLKA.
        let b1: [i32; 3] = [7, 0, -3];

        let mut out = String::new();
        for (k, &b1k) in b1.iter().enumerate() {
            let mut block = [-999i32; BLOCK_LEN];
            let mut iblka = [-777i32; BLOCK_LEN];
            let mut mcb = [-999i32; MCB_LEN];
            block[at(1)] = b1k;
            block[at(8)] = 11;
            iblka[at(1)] = 55;
            iblka[at(8)] = 22;
            mcb[at(2)] = 3;
            mcb[at(7)] = 40;

            let mut seen1 = -999;
            let mut seen8 = -999;
            let mut seenm2 = -999;
            let mut seenm7 = -999;

            bldpkn(FILE, &mut block, &mut iblka, &mut mcb, |b, m, _name| {
                seen1 = b[at(1)];
                seen8 = b[at(8)];
                seenm2 = m[at(2)];
                seenm7 = m[at(7)];
            });

            out.push_str(&format!(
                "CASE {} B1={:>5} B8={:>5} M2={:>5} M7={:>5}\n",
                k + 1,
                seen1,
                seen8,
                seenm2,
                seenm7
            ));
        }
        out
    }

    #[test]
    fn bldpkn_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("bldpkn_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/bldpkn.txt");
        assert_eq!(got, want, "BLDPKN output differs from Fortran golden");
    }

    #[test]
    fn bldpkn_uses_iblka_only_when_block1_is_zero() {
        let mut block = [0i32; BLOCK_LEN];
        let mut iblka = [0i32; BLOCK_LEN];
        let mut mcb = [0i32; MCB_LEN];
        block[at(1)] = 0;
        iblka[at(1)] = 55;

        let mut which = 0;
        bldpkn(FILE, &mut block, &mut iblka, &mut mcb, |b, _m, _n| {
            which = b[at(1)];
        });
        assert_eq!(which, 55);

        block[at(1)] = 7;
        bldpkn(FILE, &mut block, &mut iblka, &mut mcb, |b, _m, _n| {
            which = b[at(1)];
        });
        assert_eq!(which, 7);
    }

    #[test]
    fn bldpkn_passes_name_to_dsbpnk() {
        let mut block = [0i32; BLOCK_LEN];
        let mut iblka = [0i32; BLOCK_LEN];
        let mut mcb = [0i32; MCB_LEN];
        block[at(1)] = 1;

        let mut seen_name = 0;
        bldpkn(FILE, &mut block, &mut iblka, &mut mcb, |_b, _m, name| {
            seen_name = name;
        });
        assert_eq!(seen_name, FILE);
    }
}
