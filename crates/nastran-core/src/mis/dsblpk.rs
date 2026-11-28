//! Port of `mds/dsblpk.f` — begin a packed matrix string (block form).
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSBLPK ( BLOCK )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'PAKBLK.COM'
//!       INCLUDE 'XNSTRN.COM'
//!       INTEGER           BLOCK(15)
//!       BLOCK( 1 ) = NAME
//!       BLOCK( 2 ) = ITYPO
//!       IF ( ITRAIL .EQ. -1 ) GO TO 10
//!       BLOCK( 3 ) = 0
//!       GO TO 20
//! 10    BLOCK( 3 ) = 1
//! 20    CONTINUE
//!       BLOCK( 4 ) = 0
//!       BLOCK( 7 ) = 0
//!       BLOCK( 8 ) = -1
//!       BLOCK(10 ) = 0
//!       BLOCK(12 ) = BLOCK( 12 )  + 1
//!       BLOCK(13 ) = ITYPI
//!       CALL PUTSTR( BLOCK )
//!       IFLAG =  FCB( 8, IFILEX )
//!       IF ( IFLAG .NE. 0 ) GO TO 700
//!       BLOCK( 12 ) = 1
//!       FCB( 8, IFILEX ) = 1
//!       IBASE( INDCLR + 2 ) = 1
//!       GO TO 700
//! 700   RETURN
//!       END
//! ```
//!
//! `DSBLPK` fills the string control block for a "begin packed" record and
//! hands it to `PUTSTR`. On the first string written to a file
//! (`FCB(8,IFILEX) = 0`) it also resets the column counter to 1 and records
//! that the file now has matrix strings.
//!
//! The `COMMON` blocks (`/DSIO/` from `DSIOF.COM`, `/PAKBLK/` from
//! `PAKBLK.COM`, `/ZZZZZZ/` from `XNSTRN.COM`) are *not* ported as globals.
//! `NAME`, `ITYPI`, `ITYPO`, `ITRAIL`, `FCB`, `IBASE`, `IFILEX` and `INDCLR`
//! are explicit parameters, so the routine has no hidden state.
//!
//! `PUTSTR` is a separate module and is *not* part of this ticket, so the
//! call is modelled as a caller-supplied callback that receives the block as
//! it stands at the call — after `BLOCK(12)` has already been incremented.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `BLOCK(12)` is incremented **before** `PUTSTR`, so the callback sees the
//!   bumped column number.
//! * The `FCB(8,IFILEX)` test happens **after** `PUTSTR`, so the early-out
//!   path still hands the block to `PUTSTR` and only skips the three
//!   first-string assignments.
//!
//! The Fortran remains the oracle; `parity/golden/dsblpk.txt` is captured
//! from `parity/drivers/dsblpk.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// `MAXFCB` from `DSIOF.COM`: the number of columns of `FCB`.
pub const MAXFCB: usize = 89;

/// First dimension of `FCB(17,MAXFCB)` from `DSIOF.COM`.
pub const FCB_ROWS: usize = 17;

/// The `ITRAIL` value that marks a trailing string: `IF ( ITRAIL .EQ. -1 )`.
pub const ITRAIL_TRAILING: i32 = -1;

/// 0-based index of the 1-based Fortran element `i`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// 0-based index of the 1-based Fortran element `FCB(i,j)`.
///
/// `FCB` is stored column-major, exactly as Fortran lays out
/// `FCB(17,MAXFCB)`: element `FCB(i,j)` lives at `(j-1)*FCB_ROWS + (i-1)`.
#[inline]
fn fcb_word(i: i32, j: i32) -> usize {
    ((j - 1) as usize) * FCB_ROWS + ((i - 1) as usize)
}

/// Port of `SUBROUTINE DSBLPK ( BLOCK )`.
///
/// * `block` — the `INTEGER BLOCK(15)` string control block, 0-based here.
/// * `fcb` — the flat column-major `FCB(17,MAXFCB)` array; `FCB(8,IFILEX)` is
///   read and, on the first-string path, set to 1.
/// * `ibase` — `COMMON /ZZZZZZ/ IBASE(700000)` from `XNSTRN.COM`, 0-based
///   here; `IBASE(INDCLR+2)` is set to 1 on the first-string path.
/// * `ifilex` — `IFILEX` from `COMMON /DBM/`.
/// * `indclr` — `INDCLR` from `COMMON /DBM/`.
/// * `name` — `NAME` from `COMMON /DBM/`, stamped into `BLOCK(1)`.
/// * `itypi` — `ITYPI` from `COMMON /PAKBLK/`, stamped into `BLOCK(13)`.
/// * `itypo` — `ITYPO` from `COMMON /PAKBLK/`, stamped into `BLOCK(2)`.
/// * `itrail` — `ITRAIL` from `COMMON /PAKBLK/`; `-1` marks a trailing
///   string and sets `BLOCK(3) = 1`.
/// * `putstr` — the `PUTSTR` entry point, called with the block after
///   `BLOCK(12)` has been incremented.
///
/// The statements are in the exact source order of `mds/dsblpk.f`; the
/// increment-before-`PUTSTR` order and the `FCB(8,IFILEX)` test after the
/// call are preserved verbatim.
///
/// # Panics
///
/// Panics if `INDCLR + 2` falls outside `ibase`, which in Fortran would be an
/// out-of-bounds reference into the `ZZZZZZ` common block.
pub fn dsblpk<F>(
    block: &mut [i32; BLOCK_LEN],
    fcb: &mut [i32],
    ibase: &mut [i32],
    ifilex: i32,
    indclr: i32,
    name: i32,
    itypi: i32,
    itypo: i32,
    itrail: i32,
    mut putstr: F,
) where
    F: FnMut(&[i32; BLOCK_LEN]),
{
    // BLOCK( 1 ) = NAME
    block[at(1)] = name;

    // BLOCK( 2 ) = ITYPO
    block[at(2)] = itypo;

    // IF ( ITRAIL .EQ. -1 ) GO TO 10
    // BLOCK( 3 ) = 0
    // GO TO 20
    // 10 BLOCK( 3 ) = 1
    block[at(3)] = if itrail == ITRAIL_TRAILING { 1 } else { 0 };

    // 20 CONTINUE
    // BLOCK( 4 ) = 0
    block[at(4)] = 0;
    // BLOCK( 7 ) = 0
    block[at(7)] = 0;
    // BLOCK( 8 ) = -1
    block[at(8)] = -1;
    // BLOCK( 10 ) = 0
    block[at(10)] = 0;
    // BLOCK( 12 ) = BLOCK( 12 ) + 1
    block[at(12)] += 1;
    // BLOCK( 13 ) = ITYPI
    block[at(13)] = itypi;

    // CALL PUTSTR( BLOCK )
    putstr(block);

    // IFLAG = FCB( 8, IFILEX )
    let iflag = fcb[fcb_word(8, ifilex)];

    // IF ( IFLAG .NE. 0 ) GO TO 700
    if iflag == 0 {
        // BLOCK( 12 ) = 1
        block[at(12)] = 1;
        // FCB( 8, IFILEX ) = 1
        fcb[fcb_word(8, ifilex)] = 1;
        // IBASE( INDCLR + 2 ) = 1
        ibase[at(indclr + 2)] = 1;
    }
    // 700 RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `NAME` used by `parity/drivers/dsblpk.f`.
    const NAME: i32 = 101;
    /// `ITYPI` used by the driver.
    const ITYPI: i32 = 3;
    /// `ITYPO` used by the driver.
    const ITYPO: i32 = 2;
    /// `INDCLR` used by the driver, so `IBASE(INDCLR+2)` is `IBASE(12)`.
    const INDCLR: i32 = 10;

    /// Emits exactly the text `parity/drivers/dsblpk.f` writes.
    ///
    /// Three cases: `ITRAIL = -1` with `FCB(8,IFILEX) = 0` (the full
    /// first-string path), `ITRAIL = 0` with `FCB(8,IFILEX) = 0`, and
    /// `ITRAIL = -1` with `FCB(8,IFILEX) = 5` (the early-out path).
    fn driver_output() -> String {
        // (ITRAIL, FCB(8,1)) per case.
        let cases: [(i32, i32); 3] = [(-1, 0), (0, 0), (-1, 5)];

        // IBASE is seeded once, before the loop, exactly as the driver does.
        let mut ibase = vec![0i32; 32];
        ibase[at(11)] = 0x1111_1111u32 as i32;
        ibase[at(13)] = 0x2222_2222u32 as i32;

        let mut out = String::new();
        for (k, &(itrail, fcb8)) in cases.iter().enumerate() {
            let mut block = [-999i32; BLOCK_LEN];
            block[at(12)] = 3;
            // IBASE(INDCLR+2) is reset per case so the early-out path shows.
            ibase[at(12)] = -777;

            let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
            let ifilex = 1;
            fcb[fcb_word(8, 1)] = fcb8;

            let mut putb = [-999i32; BLOCK_LEN];
            dsblpk(
                &mut block,
                &mut fcb,
                &mut ibase,
                ifilex,
                INDCLR,
                NAME,
                ITYPI,
                ITYPO,
                itrail,
                |b| putb = *b,
            );

            // WRITE(6,900) K, ITRAIL, FCB(8,1)
            out.push_str(&format!(
                "CASE {} ITRAIL={:>3} FCB8={:>3}\n",
                k + 1,
                itrail,
                fcb8
            ));
            // WRITE(6,901) (PUTB(I), I = 1, 13)  --  FORMAT('PUT ',13I6)
            out.push_str("PUT ");
            for v in putb.iter().take(13) {
                out.push_str(&format!("{:>6}", v));
            }
            out.push('\n');
            // WRITE(6,902) BLOCK(12), FCB(8,1), IBASE(12)  --  FORMAT('AFT ',3I8)
            out.push_str(&format!(
                "AFT {:>8}{:>8}{:>8}\n",
                block[at(12)],
                fcb[fcb_word(8, 1)],
                ibase[at(12)]
            ));
        }
        out
    }

    #[test]
    fn dsblpk_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsblpk_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsblpk.txt");
        assert_eq!(got, want, "DSBLPK output differs from Fortran golden");
    }

    #[test]
    fn dsblpk_itrail_selects_block3() {
        // ITRAIL = -1 marks a trailing string; anything else does not.
        for &(itrail, want) in &[(-1, 1), (0, 0), (1, 0), (-2, 0)] {
            let mut block = [0i32; BLOCK_LEN];
            let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
            let mut ibase = vec![0i32; 32];
            dsblpk(
                &mut block,
                &mut fcb,
                &mut ibase,
                1,
                INDCLR,
                NAME,
                ITYPI,
                ITYPO,
                itrail,
                |_| {},
            );
            assert_eq!(block[at(3)], want, "ITRAIL = {}", itrail);
        }
    }

    #[test]
    fn dsblpk_increments_block12_before_putstr() {
        // PUTSTR sees the bumped column number, not the caller's value.
        let mut block = [0i32; BLOCK_LEN];
        block[at(12)] = 3;
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
        let mut ibase = vec![0i32; 32];
        let mut seen = -999;
        dsblpk(
            &mut block,
            &mut fcb,
            &mut ibase,
            1,
            INDCLR,
            NAME,
            ITYPI,
            ITYPO,
            -1,
            |b| seen = b[at(12)],
        );
        assert_eq!(seen, 4);
    }

    #[test]
    fn dsblpk_first_string_path_resets_the_column_counter() {
        // FCB(8,IFILEX) = 0: BLOCK(12) is reset to 1, FCB(8,IFILEX) becomes 1
        // and IBASE(INDCLR+2) becomes 1.
        let mut block = [0i32; BLOCK_LEN];
        block[at(12)] = 3;
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
        let mut ibase = vec![0i32; 32];
        dsblpk(
            &mut block,
            &mut fcb,
            &mut ibase,
            1,
            INDCLR,
            NAME,
            ITYPI,
            ITYPO,
            -1,
            |_| {},
        );
        assert_eq!(block[at(12)], 1);
        assert_eq!(fcb[fcb_word(8, 1)], 1);
        assert_eq!(ibase[at(INDCLR + 2)], 1);
    }

    #[test]
    fn dsblpk_early_out_still_calls_putstr() {
        // FCB(8,IFILEX) != 0: PUTSTR still runs, but the three first-string
        // assignments are skipped.
        let mut block = [0i32; BLOCK_LEN];
        block[at(12)] = 3;
        let mut fcb = vec![0i32; FCB_ROWS * MAXFCB];
        fcb[fcb_word(8, 1)] = 5;
        let mut ibase = vec![0i32; 32];
        ibase[at(INDCLR + 2)] = -777;
        let mut called = false;
        dsblpk(
            &mut block,
            &mut fcb,
            &mut ibase,
            1,
            INDCLR,
            NAME,
            ITYPI,
            ITYPO,
            -1,
            |_| called = true,
        );
        assert!(called, "PUTSTR must still be called on the early-out path");
        assert_eq!(block[at(12)], 4);
        assert_eq!(fcb[fcb_word(8, 1)], 5);
        assert_eq!(ibase[at(INDCLR + 2)], -777);
    }
}
