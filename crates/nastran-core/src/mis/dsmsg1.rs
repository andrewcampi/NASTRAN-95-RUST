//! Port of `mds/dsmsg1.f` — dump the PAK/UNPAK string control blocks.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSMSG1( BLOCK )
//!       COMMON / ZBLPKX / A1(4), IROW1
//!       COMMON / ZNTPKX / A2(4), IROW2, IEOL2, IEOR2
//!       COMMON / PACKX  / ITIN3, ITOUT3, IROW3, NROW3, INCR3
//!       COMMON / UNPAKX / ITOUT4, IROW4, NROW4, INCR4
//!       COMMON / SYSTEM / NONE, IWR
//!       INTEGER           BLOCK(15)
//!       WRITE( IWR, 9000 )
//!       WRITE( IWR, 9010 )
//!       WRITE( IWR, 9015 ) BLOCK
//!       WRITE( IWR, 9020 )
//!       WRITE( IWR, 9015 ) A1, IROW1
//!       WRITE( IWR, 9030 )
//!       WRITE( IWR, 9015 ) A2, IROW2, IEOL2, IEOR2
//!       WRITE( IWR, 9040 )
//!       WRITE( IWR, 9015 ) ITIN3, ITOUT3, IROW3, NROW3, INCR3
//!       WRITE( IWR, 9050 )
//!       WRITE( IWR, 9015 ) ITOUT4, IROW4, NROW4, INCR4
//!       RETURN
//!  9000 FORMAT(' *** ERROR OCCURRED IN PAKUNPK I/O SUBSYSTEM ***')
//!  9010 FORMAT(' CONTENTS OF THE STRING CONTROL BLOCK')
//!  9015 FORMAT(10(5(1X,Z8),/))
//!  9020 FORMAT(' CONTENTS OF /ZBLPKX/')
//!  9030 FORMAT(' CONTENTS OF /ZNTPKX/')
//!  9040 FORMAT(' CONTENTS OF /PACKX/ ')
//!  9050 FORMAT(' CONTENTS OF /UNPAKX/')
//!         END
//! ```
//!
//! `DSMSG1` has no hidden state: the four `COMMON` blocks it reads are
//! explicit parameters here, and the `IWR` stream it writes is returned as a
//! `String` so the parity test can compare it byte-for-byte with the golden.
//!
//! Two gfortran behaviours are reproduced deliberately because the golden was
//! captured from gfortran:
//!
//! * `Z8` blanks the unused columns instead of zero-filling them, and prints
//!   upper-case hexadecimal.
//! * `A1`/`A2` are `REAL` in the oracle, and gfortran's `Z` edit descriptor
//!   reinterprets the *bit pattern* of the real rather than converting it, so
//!   `1.0` prints as `3F800000`.
//!
//! The Fortran remains the oracle; `parity/golden/dsmsg1.txt` is captured from
//! `parity/drivers/dsmsg1.f` built against the pinned baseline.

/// `COMMON / ZBLPKX /` — the string control block for `ZBLPKX`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Zblpkx {
    /// `A1(4)`, `REAL` in the oracle.
    pub a1: [f32; 4],
    /// `IROW1`.
    pub irow1: i32,
}

/// `COMMON / ZNTPKX /` — the string control block for `ZNTPKX`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Zntpkx {
    /// `A2(4)`, `REAL` in the oracle.
    pub a2: [f32; 4],
    /// `IROW2`.
    pub irow2: i32,
    /// `IEOL2`.
    pub ieol2: i32,
    /// `IEOR2`.
    pub ieor2: i32,
}

/// `COMMON / PACKX /` — the string control block for `PACKX`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Packx {
    /// `ITIN3`.
    pub itin3: i32,
    /// `ITOUT3`.
    pub itout3: i32,
    /// `IROW3`.
    pub irow3: i32,
    /// `NROW3`.
    pub nrow3: i32,
    /// `INCR3`.
    pub incr3: i32,
}

/// `COMMON / UNPAKX /` — the string control block for `UNPAKX`.
#[derive(Clone, Copy, Debug, Default)]
pub struct Unpakx {
    /// `ITOUT4`.
    pub itout4: i32,
    /// `IROW4`.
    pub irow4: i32,
    /// `NROW4`.
    pub nrow4: i32,
    /// `INCR4`.
    pub incr4: i32,
}

/// `Zw`: right-justified upper-case hexadecimal in a field of `w` columns.
///
/// gfortran blanks the unused columns instead of zero-filling them, and the
/// golden was captured from gfortran, so the blanks are reproduced here.
fn z_fmt(w: usize, v: i32) -> String {
    let s = format!("{:X}", v as u32);
    if s.len() > w {
        "*".repeat(w)
    } else {
        format!("{:>width$}", s, width = w)
    }
}

/// `FORMAT(10(5(1X,Z8),/))` applied to a list of integer words.
///
/// The repeat group is `5(1X,Z8),/`, so five values share a line and the
/// trailing `/` ends the record. When the value count is an exact multiple of
/// five the format reversion emits that `/` *before* it discovers the end of
/// the data list, which leaves one extra blank line — gfortran does the same,
/// and the golden records it.
fn dump_words(out: &mut String, words: &[i32]) {
    for chunk in words.chunks(5) {
        for w in chunk {
            out.push(' ');
            out.push_str(&z_fmt(8, *w));
        }
        out.push('\n');
    }
    if !words.is_empty() && words.len() % 5 == 0 {
        out.push('\n');
    }
}

/// Port of `SUBROUTINE DSMSG1( BLOCK )`.
///
/// Returns the text the oracle writes to `IWR`. `block` is `BLOCK(15)`; the
/// four string control blocks are passed explicitly because they are `COMMON`
/// in the oracle.
pub fn dsmsg1(
    block: &[i32; 15],
    zblpkx: &Zblpkx,
    zntpkx: &Zntpkx,
    packx: &Packx,
    unpakx: &Unpakx,
) -> String {
    let mut out = String::new();

    // WRITE( IWR, 9000 )
    out.push_str(" *** ERROR OCCURRED IN PAKUNPK I/O SUBSYSTEM ***\n");
    // WRITE( IWR, 9010 )
    out.push_str(" CONTENTS OF THE STRING CONTROL BLOCK\n");
    // WRITE( IWR, 9015 ) BLOCK
    dump_words(&mut out, block);

    // WRITE( IWR, 9020 )
    out.push_str(" CONTENTS OF /ZBLPKX/\n");
    // WRITE( IWR, 9015 ) A1, IROW1
    let mut words = [0i32; 5];
    for (i, a) in zblpkx.a1.iter().enumerate() {
        // gfortran's Z edit descriptor reinterprets the REAL bit pattern.
        words[i] = a.to_bits() as i32;
    }
    words[4] = zblpkx.irow1;
    dump_words(&mut out, &words);

    // WRITE( IWR, 9030 )
    out.push_str(" CONTENTS OF /ZNTPKX/\n");
    // WRITE( IWR, 9015 ) A2, IROW2, IEOL2, IEOR2
    let mut words = [0i32; 7];
    for (i, a) in zntpkx.a2.iter().enumerate() {
        words[i] = a.to_bits() as i32;
    }
    words[4] = zntpkx.irow2;
    words[5] = zntpkx.ieol2;
    words[6] = zntpkx.ieor2;
    dump_words(&mut out, &words);

    // WRITE( IWR, 9040 )
    out.push_str(" CONTENTS OF /PACKX/ \n");
    // WRITE( IWR, 9015 ) ITIN3, ITOUT3, IROW3, NROW3, INCR3
    let words = [
        packx.itin3,
        packx.itout3,
        packx.irow3,
        packx.nrow3,
        packx.incr3,
    ];
    dump_words(&mut out, &words);

    // WRITE( IWR, 9050 )
    out.push_str(" CONTENTS OF /UNPAKX/\n");
    // WRITE( IWR, 9015 ) ITOUT4, IROW4, NROW4, INCR4
    let words = [unpakx.itout4, unpakx.irow4, unpakx.nrow4, unpakx.incr4];
    dump_words(&mut out, &words);

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The exact fixed input of `parity/drivers/dsmsg1.f`.
    fn driver_output() -> String {
        let mut block = [0i32; 15];
        for (i, b) in block.iter_mut().enumerate() {
            *b = (i as i32 + 1) * 17 - 100;
        }
        block[14] = -1;

        let zblpkx = Zblpkx {
            a1: [1.0, -2.0, 0.5, 0.0],
            irow1: 7,
        };
        let zntpkx = Zntpkx {
            a2: [3.0, 0.0, -0.25, 1024.0],
            irow2: 11,
            ieol2: 1,
            ieor2: 0,
        };
        let packx = Packx {
            itin3: 1,
            itout3: 2,
            irow3: 3,
            nrow3: 4,
            incr3: 5,
        };
        let unpakx = Unpakx {
            itout4: 6,
            irow4: 7,
            nrow4: 8,
            incr4: 9,
        };

        dsmsg1(&block, &zblpkx, &zntpkx, &packx, &unpakx)
    }

    #[test]
    fn dsmsg1_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsmsg1_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsmsg1.txt");
        assert_eq!(got, want, "DSMSG1 output differs from Fortran golden");
    }

    #[test]
    fn dsmsg1_prints_five_words_per_line() {
        let out = driver_output();
        let lines: Vec<&str> = out.lines().collect();
        // Header, then the 15-word BLOCK as three lines of five.
        assert_eq!(lines[0], " *** ERROR OCCURRED IN PAKUNPK I/O SUBSYSTEM ***");
        assert_eq!(lines[1], " CONTENTS OF THE STRING CONTROL BLOCK");
        assert_eq!(lines[2], " FFFFFFAD FFFFFFBE FFFFFFCF FFFFFFE0 FFFFFFF1");
        assert_eq!(lines[3], "        2       13       24       35       46");
        assert_eq!(lines[4], "       57       68       79       8A FFFFFFFF");
        // A full group of five is followed by the format's `/`, so the record
        // ends and the next line is blank.
        assert_eq!(lines[5], "");
    }

    #[test]
    fn dsmsg1_reinterprets_real_words_as_bits() {
        let out = driver_output();
        // A1 = 1.0, -2.0, 0.5, 0.0 then IROW1 = 7.
        assert!(out.contains(" 3F800000 C0000000 3F000000        0        7\n"));
        // A2 = 3.0, 0.0, -0.25, 1024.0 then IROW2, IEOL2, IEOR2.
        assert!(out.contains(" 40400000        0 BE800000 44800000        B\n"));
        assert!(out.contains("        1        0\n"));
    }

    #[test]
    fn dsmsg1_does_not_pad_a_partial_group() {
        // Four values fill one line and stop mid-group, so no extra blank line
        // is emitted after /UNPAKX/.
        let out = driver_output();
        assert!(out.ends_with(" CONTENTS OF /UNPAKX/\n        6        7        8        9\n"));
    }
}
