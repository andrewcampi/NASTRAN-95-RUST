//! Port of `mds/dshxdp.f` — hex dump of an `INTEGER` array to unit 6.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSHXDP ( IARR, LEN )
//!       INTEGER    IARR( 10000)
//!       WRITE ( 6, 901 ) (IARR(I),I=1,LEN )
//! 901   FORMAT(200(8(1X,Z8),/))
//!       RETURN
//!       END
//! ```
//!
//! `DSHXDP` is a debug dump: it writes `LEN` words of `IARR` to unit 6 as
//! eight `Z8` fields per line, each preceded by one blank. It has no
//! `COMMON` state and no side effects beyond the write, so the port is a
//! pure function returning the text the Fortran would have written.
//!
//! The format `200(8(1X,Z8),/)` is an outer repeat of 200 groups; each
//! group is eight `(1X,Z8)` edits followed by a slash. The slash
//! terminates the current record, so a **complete** group of eight words
//! ends its line and leaves an empty record pending. gfortran flushes that
//! pending record at the end of the `WRITE`, which is why a word count that
//! is an exact multiple of eight (including zero) is followed by one blank
//! line. A trailing partial group is terminated by the end of the `WRITE`
//! instead, so it gets no blank line. Both behaviours are pinned by
//! `parity/golden/dshxdp.txt`.
//!
//! `Z8` prints the 32-bit two's-complement word in uppercase hex,
//! right-justified in eight columns with **no** leading zeros, so `0`
//! prints as `       0` and `-1` prints as `FFFFFFFF`.
//!
//! The Fortran remains the oracle; `parity/golden/dshxdp.txt` is captured
//! from `parity/drivers/dshxdp.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `IARR(10000)` dummy argument.
pub const IARR_LEN: usize = 10000;

/// Words per line: the `8` in `8(1X,Z8)`.
pub const WORDS_PER_LINE: usize = 8;

/// Groups per format pass: the `200` in `200(8(1X,Z8),/)`.
pub const GROUPS_PER_PASS: usize = 200;

/// One `1X,Z8` field: a blank, then the word as uppercase hex
/// right-justified in eight columns with no leading zeros.
///
/// `Z8` in Fortran prints the two's-complement bit pattern of the
/// `INTEGER`, so the value is reinterpreted as `u32` before formatting.
fn z8_field(value: i32) -> String {
    format!(" {:>8X}", value as u32)
}

/// Port of `SUBROUTINE DSHXDP ( IARR, LEN )`.
///
/// Returns the exact text the Fortran writes to unit 6 for
/// `WRITE ( 6, 901 ) (IARR(I),I=1,LEN)` with
/// `FORMAT(200(8(1X,Z8),/))`.
///
/// * `iarr` — the `INTEGER IARR(10000)` dummy argument, 0-based here.
/// * `len` — the number of leading words to dump. `len <= 0` dumps nothing,
///   matching the implied `DO` with a non-positive trip count; the Fortran
///   still writes one empty record in that case, and so does this port.
///
/// The words are emitted in order, eight per line. A complete group of
/// eight is followed by a newline from the group's trailing slash; a
/// trailing partial group is followed by a newline from the end of the
/// `WRITE`. When `len` is an exact multiple of eight the pending empty
/// record is flushed as one extra blank line, exactly as gfortran does.
///
/// # Panics
///
/// Panics if `len` exceeds `iarr.len()`, which in Fortran would be an
/// out-of-bounds reference into the `IARR` dummy argument.
pub fn dshxdp(iarr: &[i32], len: i32) -> String {
    let mut out = String::new();

    // The implied DO `(IARR(I),I=1,LEN)` has no iterations for LEN <= 0.
    let count = if len > 0 { len as usize } else { 0 };

    // WRITE ( 6, 901 ) (IARR(I),I=1,LEN )
    let mut written = 0usize;
    while written < count {
        // One group of the outer `200(...)` repeat: eight `1X,Z8` edits.
        let group = (count - written).min(WORDS_PER_LINE);
        for k in 0..group {
            out.push_str(&z8_field(iarr[written + k]));
        }
        written += group;

        // The group's trailing slash terminates the record. It is only
        // reached when all eight edits of the group were consumed, so a
        // partial group does not get here.
        if group == WORDS_PER_LINE {
            out.push('\n');
        }
    }

    // A trailing partial group is terminated by the end of the WRITE.
    if count % WORDS_PER_LINE != 0 {
        out.push('\n');
    }

    // An exact multiple of eight (including zero) leaves an empty record
    // pending after the last slash; gfortran flushes it as a blank line.
    if count % WORDS_PER_LINE == 0 {
        out.push('\n');
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fixed `IARR` seed used by `parity/drivers/dshxdp.f`: words that
    /// exercise the sign bit, the all-ones word, zero, and a mix of high and
    /// low bytes, so the golden pins the two's-complement `Z8` rendering.
    fn seed() -> Vec<i32> {
        let mut iarr = vec![0i32; IARR_LEN];
        let words: [u32; 20] = [
            0x0000_0000,
            0x0000_0001,
            0x7FFF_FFFF,
            0x8000_0000,
            0xFFFF_FFFF,
            0x1234_ABCD,
            0xDEAD_BEEF,
            0x0000_FFFF,
            0xFFFF_0000,
            0x00FF_00FF,
            0xFF00_FF00,
            0x0102_0304,
            0xA5A5_A5A5,
            0x5A5A_5A5A,
            0x0000_000A,
            0x0000_00FF,
            0x0000_0100,
            0x0000_1000,
            0x0001_0000,
            0x0010_0000,
        ];
        for (i, w) in words.iter().enumerate() {
            iarr[i] = *w as i32;
        }
        iarr
    }

    /// Emits exactly the text `parity/drivers/dshxdp.f` writes: a
    /// `CASE n LEN=...` header per call, then the dump itself.
    ///
    /// The five lengths cover a partial trailing group (20), exact group
    /// boundaries that leave a blank line (8 and 16), a single word (1) and
    /// the empty list (0).
    fn driver_output() -> String {
        let iarr = seed();
        let lens: [i32; 5] = [20, 8, 1, 0, 16];

        let mut out = String::new();
        for (j, &len) in lens.iter().enumerate() {
            // WRITE(6,900) J, LEN  --  FORMAT('CASE ',I1,' LEN=',I3)
            out.push_str(&format!("CASE {} LEN={:>3}\n", j + 1, len));
            out.push_str(&dshxdp(&iarr, len));
        }
        out
    }

    #[test]
    fn dshxdp_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dshxdp_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dshxdp.txt");
        assert_eq!(got, want, "DSHXDP output differs from Fortran golden");
    }

    #[test]
    fn dshxdp_z8_is_unsigned_hex_without_leading_zeros() {
        // Z8 prints the two's-complement bit pattern, right-justified in
        // eight columns, with no zero padding.
        assert_eq!(z8_field(0), "        0");
        assert_eq!(z8_field(1), "        1");
        assert_eq!(z8_field(-1), " FFFFFFFF");
        assert_eq!(z8_field(i32::MIN), " 80000000");
        assert_eq!(z8_field(i32::MAX), " 7FFFFFFF");
        assert_eq!(z8_field(0x0000_FFFFu32 as i32), "     FFFF");
    }

    #[test]
    fn dshxdp_exact_multiple_of_eight_leaves_a_blank_line() {
        let iarr = seed();
        // Eight words: one data line plus the flushed empty record.
        assert_eq!(dshxdp(&iarr, 8), format!("{}\n\n", line_of(&iarr, 0, 8)));
        // Sixteen words: two data lines plus the flushed empty record.
        assert_eq!(
            dshxdp(&iarr, 16),
            format!("{}\n{}\n\n", line_of(&iarr, 0, 8), line_of(&iarr, 8, 8))
        );
    }

    #[test]
    fn dshxdp_partial_group_has_no_blank_line() {
        let iarr = seed();
        // Nine words: one full line, then a one-word line, no blank line.
        assert_eq!(
            dshxdp(&iarr, 9),
            format!("{}\n{}\n", line_of(&iarr, 0, 8), line_of(&iarr, 8, 1))
        );
    }

    #[test]
    fn dshxdp_empty_list_writes_one_empty_record() {
        let iarr = seed();
        assert_eq!(dshxdp(&iarr, 0), "\n");
        // A non-positive LEN has no implied-DO iterations either.
        assert_eq!(dshxdp(&iarr, -3), "\n");
    }

    /// The eight-field line the Fortran writes for `iarr[start..start+n]`.
    fn line_of(iarr: &[i32], start: usize, n: usize) -> String {
        (0..n).map(|k| z8_field(iarr[start + k])).collect()
    }
}
