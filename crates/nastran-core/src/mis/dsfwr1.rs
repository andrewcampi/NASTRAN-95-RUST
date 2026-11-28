//! Port of `mds/dsfwr1.f` — is the next open-core word an end-of-file marker?
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSFWR1
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!       CALL DSSKRC
//!       ID     = IAND( IBASE( INDCLR-1 ), MASKQ1 )
//!       IF ( ID .EQ. IDSEF ) GO TO 10
//!       IRETRN = 0
//!       GO TO 7000
//! 10    IRETRN = 1
//! 7000  RETURN
//!       END
//! ```
//!
//! `DSFWR1` has no dummy arguments. It first calls `DSSKRC`, which walks the
//! open-core buffer and leaves `INDCLR` pointing at the next clear word, then
//! masks the word **before** that position with `MASKQ1` and compares it with
//! `IDSEF`. The result is stored in `IRETRN`: 1 when the preceding word is an
//! end-of-file control word, 0 otherwise.
//!
//! `DSSKRC` is a separate module and is *not* part of this ticket, so the
//! port takes the state `DSSKRC` leaves behind as an explicit parameter:
//! [`dsfwr1`] receives the post-`DSSKRC` `indclr` and returns the `IRETRN`
//! value. The caller is responsible for running the `DSSKRC` port first, in
//! the same way the Fortran caller relies on the `CALL DSSKRC` inside
//! `DSFWR1`.
//!
//! The `COMMON` blocks (`/DSIO/` from `DSIOF.COM`, `/ZZZZZZ/` from
//! `XNSTRN.COM`) are *not* ported as globals. `IBASE`, `INDCLR`, `MASKQ1` and
//! `IDSEF` are explicit parameters, so the routine has no hidden state.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `IBASE` is 1-based in the oracle, so `IBASE(INDCLR-1)` is
//!   `ibase[indclr - 2]`. The `-1` is applied to the 1-based subscript, not
//!   to the 0-based index.
//! * The mask is applied **before** the comparison, so a word whose high byte
//!   is `EF` matches `IDSEF` even when its low bytes are non-zero, and a word
//!   whose `EF` byte is not in the high position does not match.
//!
//! The Fortran remains the oracle; `parity/golden/dsfwr1.txt` is captured
//! from `parity/drivers/dsfwr1.f` built against the pinned baseline.

/// 0-based index of the 1-based Fortran word `IBASE(i)`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE DSFWR1`.
///
/// Returns the `IRETRN` value the Fortran stores: 1 when the word before the
/// next clear word is an end-of-file control word, 0 otherwise.
///
/// * `ibase` — `COMMON /ZZZZZZ/ IBASE(700000)` from `XNSTRN.COM`, 0-based
///   here; the 1-based subscripts of the oracle are converted with [`at`].
/// * `indclr` — `INDCLR` from `COMMON /DBM/` **after** the `CALL DSSKRC` at
///   the top of `DSFWR1` has run.
/// * `maskq1` — `MASKQ1` from `COMMON /DSIO/`.
/// * `idsef` — `IDSEF` from `COMMON /DSIO/`.
///
/// The statements are in the exact source order of `mds/dsfwr1.f`; the
/// mask-then-compare order and the 1-based `IBASE(INDCLR-1)` subscript are
/// preserved verbatim.
///
/// # Panics
///
/// Panics if `indclr - 1` falls outside `ibase`, which in Fortran would be an
/// out-of-bounds reference into the `ZZZZZZ` common block.
pub fn dsfwr1(ibase: &[i32], indclr: i32, maskq1: i32, idsef: i32) -> i32 {
    // CALL DSSKRC  --  performed by the caller; `indclr` is its result.

    // ID = IAND( IBASE( INDCLR-1 ), MASKQ1 )
    let id = ibase[at(indclr - 1)] & maskq1;

    // IF ( ID .EQ. IDSEF ) GO TO 10
    if id == idsef {
        // 10 IRETRN = 1
        1
    } else {
        // IRETRN = 0
        0
    }
    // 7000 RETURN
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::dsiodd::DsioddState;

    /// `INDCLR` the driver's `DSSKRC` stub leaves behind, so `DSFWR1` reads
    /// `IBASE(4)`.
    const INDCLR: i32 = 5;

    /// The five `IBASE(INDCLR-1)` seeds used by `parity/drivers/dsfwr1.f`.
    const SEED: [u32; 5] = [
        0xEF00_0000, // ID = IDSEF exactly            -> IRETRN = 1
        0xEB00_0000, // ID = IDSEB                    -> IRETRN = 0
        0xEF12_3456, // masked to IDSEF               -> IRETRN = 1
        0x00EF_0000, // masked to 0                   -> IRETRN = 0
        0x0000_0000, // masked to 0                   -> IRETRN = 0
    ];

    /// Emits exactly the text `parity/drivers/dsfwr1.f` writes: one
    /// `CASE n <IBASE(4)> <INDCLR> <IRETRN>` line per call.
    fn driver_output() -> String {
        let s = DsioddState::with_ginox_defaults();
        let mut out = String::new();

        for (k, seed) in SEED.iter().enumerate() {
            // IBASE(5) and IBASE(6) are seeded with distinct sentinels so an
            // off-by-one in the 1-based INDCLR-1 subscript shows up.
            let mut ibase = vec![0i32; 16];
            ibase[at(5)] = 0x1111_1111u32 as i32;
            ibase[at(6)] = 0x2222_2222u32 as i32;
            ibase[at(INDCLR - 1)] = *seed as i32;

            let iret = dsfwr1(&ibase, INDCLR, s.maskq1, s.idsef);

            // WRITE(6,900) K, IBASE(4), INDCLR, IRETRN
            //   FORMAT('CASE ',I1,1X,Z8.8,1X,I3,1X,I3)
            out.push_str(&format!(
                "CASE {} {:08X} {:>3} {:>3}\n",
                k + 1,
                ibase[at(INDCLR - 1)] as u32,
                INDCLR,
                iret
            ));
        }
        out
    }

    #[test]
    fn dsfwr1_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsfwr1_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsfwr1.txt");
        assert_eq!(got, want, "DSFWR1 output differs from Fortran golden");
    }

    #[test]
    fn dsfwr1_masks_before_comparing() {
        let s = DsioddState::with_ginox_defaults();
        let mut ibase = vec![0i32; 16];

        // The low bytes are irrelevant: only the MASKQ1 byte is compared.
        ibase[at(4)] = 0xEF12_3456u32 as i32;
        assert_eq!(dsfwr1(&ibase, INDCLR, s.maskq1, s.idsef), 1);

        // An EF byte outside the MASKQ1 position does not match.
        ibase[at(4)] = 0x00EF_0000u32 as i32;
        assert_eq!(dsfwr1(&ibase, INDCLR, s.maskq1, s.idsef), 0);

        // A neighbouring control word does not match either.
        ibase[at(4)] = s.idseb;
        assert_eq!(dsfwr1(&ibase, INDCLR, s.maskq1, s.idsef), 0);
    }

    #[test]
    fn dsfwr1_reads_the_word_before_indclr() {
        let s = DsioddState::with_ginox_defaults();
        let mut ibase = vec![0i32; 16];

        // IBASE(INDCLR) is an end-of-file word but IBASE(INDCLR-1) is not:
        // the answer must be 0, proving the -1 is applied.
        ibase[at(INDCLR)] = s.idsef;
        ibase[at(INDCLR - 1)] = 0;
        assert_eq!(dsfwr1(&ibase, INDCLR, s.maskq1, s.idsef), 0);

        // And the other way round: IBASE(INDCLR-1) is the end-of-file word.
        ibase[at(INDCLR)] = 0;
        ibase[at(INDCLR - 1)] = s.idsef;
        assert_eq!(dsfwr1(&ibase, INDCLR, s.maskq1, s.idsef), 1);
    }
}
