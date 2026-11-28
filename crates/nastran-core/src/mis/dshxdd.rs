//! Port of `mds/dshxdd.f` — copy an `INTEGER` array into `/DSBUFF/` and hex
//! dump it to unit 6.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSHXDD ( II,IARR, LEN)
//!       INTEGER    IARR( 10000)
//!       COMMON / DSBUFF / IIBUFF(2048)
//!       DO 10 K = 1, LEN
//! 10    IIBUFF(K) = IARR(K)
//!       WRITE ( 6, 901 ) II,(IIBUFF(I),I=1,LEN )
//! 901   FORMAT(I5,200(8(1X,Z8),/))
//!       RETURN
//!       END
//! ```
//!
//! `DSHXDD` is the labelled variant of [`crate::mis::dshxdp::dshxdp`]: it
//! first copies `LEN` words of `IARR` into the `/DSBUFF/` common block and
//! then dumps the **copy**, prefixed by the `I5` label `II`.
//!
//! The `COMMON /DSBUFF/` block is *not* ported as a global. `IIBUFF` is an
//! explicit `&mut [i32]` parameter of [`dshxdd`], so the caller owns the
//! storage and the copy is observable, exactly as the Fortran's common block
//! is. The copy is a forward loop over `K = 1, LEN`, so `LEN <= 0` copies
//! nothing.
//!
//! The format `I5,200(8(1X,Z8),/)` writes the `I5` label on the **same**
//! record as the first group of eight hex words, so the first line is the
//! label followed by eight `(1X,Z8)` fields. The group's trailing slash
//! terminates the record, so a word count that is an exact multiple of eight
//! (including zero) leaves an empty record pending, which gfortran flushes as
//! one blank line. A trailing partial group is terminated by the end of the
//! `WRITE` instead and gets no blank line.
//!
//! `I5` right-justifies the label in five columns; a value that does not fit
//! is printed as five asterisks, which is what gfortran does and what
//! `parity/golden/dshxdd.txt` pins for `II = 123456`.
//!
//! The Fortran remains the oracle; `parity/golden/dshxdd.txt` is captured
//! from `parity/drivers/dshxdd.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `IARR(10000)` dummy argument.
pub const IARR_LEN: usize = 10000;

/// Number of `INTEGER` words in `COMMON /DSBUFF/ IIBUFF(2048)`.
pub const IIBUFF_LEN: usize = 2048;

/// Words per line: the `8` in `8(1X,Z8)`.
pub const WORDS_PER_LINE: usize = 8;

/// Groups per format pass: the `200` in `200(8(1X,Z8),/)`.
pub const GROUPS_PER_PASS: usize = 200;

/// One `1X,Z8` field: a blank, then the word as uppercase hex
/// right-justified in eight columns with no leading zeros.
fn z8_field(value: i32) -> String {
    format!(" {:>8X}", value as u32)
}

/// One `I5` field: the value right-justified in five columns, or five
/// asterisks when the value does not fit, which is gfortran's behaviour for
/// an `I5` edit whose value overflows the field.
fn i5_field(value: i32) -> String {
    let text = value.to_string();
    if text.len() > 5 {
        "*****".to_string()
    } else {
        format!("{:>5}", text)
    }
}

/// Port of `SUBROUTINE DSHXDD ( II, IARR, LEN )`.
///
/// Copies `IARR(1..LEN)` into `iibuff` and returns the exact text the
/// Fortran writes to unit 6 for
/// `WRITE ( 6, 901 ) II,(IIBUFF(I),I=1,LEN)` with
/// `FORMAT(I5,200(8(1X,Z8),/))`.
///
/// * `ii` — the `I5` label written at the start of the first record.
/// * `iarr` — the `INTEGER IARR(10000)` dummy argument, 0-based here.
/// * `iibuff` — `COMMON /DSBUFF/ IIBUFF(2048)`, 0-based here. Words past
///   `LEN` are left untouched, as in the Fortran.
/// * `len` — the number of leading words to copy and dump. `len <= 0` copies
///   nothing and dumps nothing, but the `I5` label is still written.
///
/// # Panics
///
/// Panics if `len` exceeds either `iarr.len()` or `iibuff.len()`, which in
/// Fortran would be an out-of-bounds reference into `IARR` or `IIBUFF`.
pub fn dshxdd(ii: i32, iarr: &[i32], iibuff: &mut [i32], len: i32) -> String {
    // DO 10 K = 1, LEN
    // 10 IIBUFF(K) = IARR(K)
    let count = if len > 0 { len as usize } else { 0 };
    for k in 0..count {
        iibuff[k] = iarr[k];
    }

    // WRITE ( 6, 901 ) II,(IIBUFF(I),I=1,LEN )
    let mut out = String::new();
    // The I5 label shares the first record with the first group.
    out.push_str(&i5_field(ii));

    let mut written = 0usize;
    while written < count {
        // One group of the outer `200(...)` repeat: eight `1X,Z8` edits.
        let group = (count - written).min(WORDS_PER_LINE);
        for k in 0..group {
            out.push_str(&z8_field(iibuff[written + k]));
        }
        written += group;

        // The group's trailing slash terminates the record. It is only
        // reached when all eight edits of the group were consumed.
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

    /// The fixed `IARR` seed used by `parity/drivers/dshxdd.f`.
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

    /// The sentinel the driver pre-seeds `IIBUFF` with.
    const SENTINEL: i32 = -12345;

    /// Emits exactly the text `parity/drivers/dshxdd.f` writes: a
    /// `CASE n II=... LEN=...` header, the dump, then the two words past
    /// `LEN` (which must still hold the sentinel).
    fn driver_output() -> String {
        let iarr = seed();
        let lens: [i32; 4] = [20, 8, 1, 0];
        let iis: [i32; 4] = [7, -42, 123456, 0];

        let mut out = String::new();
        for j in 0..4 {
            let len = lens[j];
            let ii = iis[j];

            // RESET IIBUFF TO THE FIXED SENTINEL STATE
            let mut iibuff = vec![SENTINEL; IIBUFF_LEN];

            // WRITE(6,900) J, II, LEN
            //   FORMAT('CASE ',I1,' II=',I7,' LEN=',I3)
            out.push_str(&format!("CASE {} II={:>7} LEN={:>3}\n", j + 1, ii, len));
            out.push_str(&dshxdd(ii, &iarr, &mut iibuff, len));

            // WRITE(6,901) IIBUFF(LEN+1), IIBUFF(LEN+2)  --  FORMAT('TAIL',2I8)
            let tail = if len > 0 { len as usize } else { 0 };
            out.push_str(&format!(
                "TAIL{:>8}{:>8}\n",
                iibuff[tail], iibuff[tail + 1]
            ));
        }
        out
    }

    #[test]
    fn dshxdd_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dshxdd_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dshxdd.txt");
        assert_eq!(got, want, "DSHXDD output differs from Fortran golden");
    }

    #[test]
    fn dshxdd_copies_through_the_dsbuff_common_block() {
        // The dump reads IIBUFF, not IARR: a caller that passes a different
        // IIBUFF sees the copy, and the words past LEN are untouched.
        let iarr = seed();
        let mut iibuff = vec![SENTINEL; IIBUFF_LEN];
        let text = dshxdd(0, &iarr, &mut iibuff, 3);
        assert_eq!(&iibuff[0..3], &iarr[0..3]);
        assert_eq!(iibuff[3], SENTINEL);
        assert_eq!(text, format!("    0{}        1 7FFFFFFF\n", z8_field(0)));
    }

    #[test]
    fn dshxdd_i5_overflow_prints_asterisks() {
        // gfortran prints an I5 field that cannot hold the value as *****.
        assert_eq!(i5_field(123456), "*****");
        assert_eq!(i5_field(-123456), "*****");
        assert_eq!(i5_field(99999), "99999");
        assert_eq!(i5_field(-9999), "-9999");
        assert_eq!(i5_field(0), "    0");
    }

    #[test]
    fn dshxdd_exact_multiple_of_eight_leaves_a_blank_line() {
        let iarr = seed();
        let mut iibuff = vec![SENTINEL; IIBUFF_LEN];
        // Eight words: the I5 label plus one data line, then the flushed
        // empty record.
        let text = dshxdd(7, &iarr, &mut iibuff, 8);
        assert!(text.ends_with("\n\n"), "expected a trailing blank line");
        assert_eq!(text.matches('\n').count(), 2);
    }

    #[test]
    fn dshxdd_empty_list_still_writes_the_label() {
        let iarr = seed();
        let mut iibuff = vec![SENTINEL; IIBUFF_LEN];
        assert_eq!(dshxdd(0, &iarr, &mut iibuff, 0), "    0\n");
        // A non-positive LEN copies nothing.
        assert_eq!(dshxdd(0, &iarr, &mut iibuff, -3), "    0\n");
        assert_eq!(iibuff[0], SENTINEL);
    }
}
