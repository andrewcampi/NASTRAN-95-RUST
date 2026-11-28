//! Port of `mis/pexit.f` — the end-of-job epilogue.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE PEXIT
//!       INTEGER         HH,SS,DATE(3)
//!       COMMON /OUTPUT/ LE(17)
//!       COMMON /MACHIN/ MACH
//!       COMMON /MSGX  / NMSG
//!       COMMON /RESDIC/ IRDICT
//!       COMMON /SYSTEM/ ISYSTM(100)
//!       EQUIVALENCE     (ISYSTM( 2),NOUT  ), (ISYSTM(76),NOSBE),
//!      1                (ISYSTM(82),ICPFLG),
//!      2                (ISYSTM(15),DATE  )
//!       IF (NMSG   .GT. 0) CALL MSGWRT
//!       IF (ICPFLG .NE. 0) WRITE (IRDICT,10)
//!    10 FORMAT ('$ END OF CHECKPOINT DICTIONARY')
//!       CALL WALTIM (I)
//!       HH = I/3600
//!       MM = (I-HH*3600)/60
//!       SS = I - HH*3600 - MM*60
//!       CALL CPUTIM (I,T,0)
//!       IF (MACH .EQ. 4) I = T
//!       IF (LE(1).EQ.-1 .AND. LE(2).EQ.-1) GO TO 70
//!       WRITE  (NOUT,20) LE,DATE,HH,MM,SS
//!    20 FORMAT (////40X,'* * * END OF JOB * * *', /1H1, /,' JOB TITLE = ',
//!      1       17A4, /,' DATE:',I3,1H/,I2,1H/,I2, /,' END TIME:',I3,1H:,
//!      2       I2,1H:,I2)
//!       IF (MACH.EQ.4 .OR. LE(1).EQ.-1) GO TO 50
//!       IF (MACH .LE. 5) WRITE (NOUT,30) I
//!       IF (MACH .GT. 5) WRITE (NOUT,40) I
//!    30 FORMAT (' TOTAL CPU TIME',I6,' SEC.')
//!    40 FORMAT (' TOTAL WALL CLOCK TIME',I7,' SEC.')
//!    50 WRITE  (NOUT,60)
//!    60 FORMAT (1H )
//!       IF (MACH.EQ.4 .AND. NOSBE.GT.0) CALL LINK (-1,NOSBE,1)
//!       GO TO 90
//!    70 J = 5
//!       IF (LE(9) .GE. 0) J = 3
//!       WRITE  (NOUT,80) (LE(I),I=J,8)
//!    80 FORMAT (//1X,6A4)
//!    90 CONTINUE
//!       CALL DBMSTF
//!       DO 100 I = 1,4
//!       CLOSE ( I )
//!   100 CONTINUE
//!       DO 200 I = 7,22
//!       CLOSE ( I )
//!   200 CONTINUE
//!       CALL EXIT( 0 )
//!       END
//! ```
//!
//! # What is and is not ported
//!
//! The `COMMON` blocks are not ported as globals: [`PexitInput`] carries the
//! words `PEXIT` reads, and [`PexitOutput`] carries everything it produces.
//! The machine/system routines are not ported either; the caller supplies
//! their results (`WALTIM`'s wall clock, `CPUTIM`'s CPU clock) and receives
//! the calls `PEXIT` would have made (`MSGWRT`, `NASLNK`, `DBMSTF`, `EXIT`).
//!
//! `LINK` is spelled `NASLNK` here because the pinned baseline applies
//! `patches/nastran95.patch`, whose only `pexit.f` hunk renames the gfortran
//! intrinsic `LINK` to `NASLNK`. The driver is built against that same
//! reviewed source.
//!
//! The `CLOSE` loops are file-system side effects with no observable value,
//! so they are not modelled; the unit numbers are recorded in
//! [`PexitOutput::closed_units`] so a caller can replay them.
//!
//! # `17A4` of an `INTEGER` array
//!
//! `LE` is `INTEGER LE(17)` but is written with `17A4`, so each word is
//! transferred as its four stored characters. On the pinned little-endian
//! baseline that is the word's bytes in increasing address order, which is
//! what [`a4`] decodes. The same applies to `(LE(I),I=J,8)` under `6A4`.
//!
//! The Fortran remains the oracle; `parity/golden/pexit.txt` is captured
//! from `parity/drivers/pexit.f` built against the pinned baseline.

/// Number of `INTEGER` words in `COMMON /OUTPUT/ LE(17)`.
pub const LE_LEN: usize = 17;

/// Number of `INTEGER` words in `DATE(3)`, equivalenced to `ISYSTM(15)`.
pub const DATE_LEN: usize = 3;

/// Decode one `INTEGER` word as the four characters `A4` transfers.
///
/// The pinned baseline is little-endian, so the characters are the word's
/// bytes in increasing address order.
pub fn a4(word: i32) -> String {
    let bytes = word.to_le_bytes();
    bytes.iter().map(|&b| b as char).collect()
}

/// The `COMMON` words and machine-routine results `PEXIT` reads.
#[derive(Clone, Debug)]
pub struct PexitInput {
    /// `COMMON /OUTPUT/ LE(17)` — the job title words, written with `17A4`.
    pub le: [i32; LE_LEN],
    /// `DATE(3)`, equivalenced to `ISYSTM(15)`.
    pub date: [i32; DATE_LEN],
    /// `COMMON /MACHIN/ MACH`.
    pub mach: i32,
    /// `COMMON /MSGX/ NMSG` — queued message count.
    pub nmsg: i32,
    /// `COMMON /RESDIC/ IRDICT` — checkpoint dictionary unit.
    pub irdict: i32,
    /// `ISYSTM(76)` — `NOSBE`.
    pub nosbe: i32,
    /// `ISYSTM(82)` — `ICPFLG`.
    pub icpflg: i32,
    /// `ISYSTM(2)` — `NOUT`, the output unit.
    pub nout: i32,
    /// The value `CALL WALTIM (I)` leaves in `I`, in seconds.
    pub waltim: i32,
    /// The value `CALL CPUTIM (I,T,0)` leaves in `I`, in seconds.
    pub cputim: i32,
    /// The value `CALL CPUTIM (I,T,0)` leaves in `T` — a `REAL`.
    pub cputim_t: f32,
}

/// Everything `PEXIT` produces.
#[derive(Clone, Debug, Default)]
pub struct PexitOutput {
    /// Text written to the `NOUT` unit, in write order.
    pub nout: String,
    /// Text written to the `IRDICT` unit, in write order.
    pub irdict: String,
    /// `CALL MSGWRT` was issued (`NMSG .GT. 0`).
    pub msgwrt_called: bool,
    /// `CALL NASLNK (-1,NOSBE,1)` was issued, with its arguments.
    pub naslnk: Option<[i32; 3]>,
    /// `CALL DBMSTF` was issued.
    pub dbmstf_called: bool,
    /// The `CALL EXIT` status.
    pub exit_code: i32,
    /// The units the two `CLOSE` loops cover, in order.
    pub closed_units: Vec<i32>,
}

/// Port of `SUBROUTINE PEXIT`.
///
/// Reproduces the epilogue's control flow exactly, including the two
/// `GO TO` targets: the `LE(1)=LE(2)=-1` short form at label 70 and the
/// common tail at label 90.
pub fn pexit(input: &PexitInput) -> PexitOutput {
    let mut out = PexitOutput::default();

    // IF (NMSG .GT. 0) CALL MSGWRT
    if input.nmsg > 0 {
        out.msgwrt_called = true;
    }

    // IF (ICPFLG .NE. 0) WRITE (IRDICT,10)
    //  10 FORMAT ('$ END OF CHECKPOINT DICTIONARY')
    if input.icpflg != 0 {
        out.irdict.push_str("$ END OF CHECKPOINT DICTIONARY\n");
    }

    // CALL WALTIM (I)
    let mut i = input.waltim;

    // HH = I/3600
    let hh = i / 3600;
    // MM = (I-HH*3600)/60
    let mm = (i - hh * 3600) / 60;
    // SS = I - HH*3600 - MM*60
    let ss = i - hh * 3600 - mm * 60;

    // CALL CPUTIM (I,T,0)
    i = input.cputim;
    let t = input.cputim_t;

    // IF (MACH .EQ. 4) I = T   (REAL -> INTEGER, truncation toward zero)
    if input.mach == 4 {
        i = t as i32;
    }

    // IF (LE(1).EQ.-1 .AND. LE(2).EQ.-1) GO TO 70
    if input.le[0] == -1 && input.le[1] == -1 {
        // 70 J = 5
        let mut j = 5;
        // IF (LE(9) .GE. 0) J = 3
        if input.le[8] >= 0 {
            j = 3;
        }
        // WRITE (NOUT,80) (LE(I),I=J,8)
        //  80 FORMAT (//1X,6A4)
        out.nout.push_str("\n\n ");
        for k in j..=8 {
            out.nout.push_str(&a4(input.le[(k - 1) as usize]));
        }
        out.nout.push('\n');
    } else {
        // WRITE (NOUT,20) LE,DATE,HH,MM,SS
        write_end_of_job(&mut out.nout, &input.le, &input.date, hh, mm, ss);

        // IF (MACH.EQ.4 .OR. LE(1).EQ.-1) GO TO 50
        if input.mach != 4 && input.le[0] != -1 {
            // IF (MACH .LE. 5) WRITE (NOUT,30) I
            //  30 FORMAT (' TOTAL CPU TIME',I6,' SEC.')
            if input.mach <= 5 {
                out.nout
                    .push_str(&format!(" TOTAL CPU TIME{:6} SEC.\n", i));
            }
            // IF (MACH .GT. 5) WRITE (NOUT,40) I
            //  40 FORMAT (' TOTAL WALL CLOCK TIME',I7,' SEC.')
            if input.mach > 5 {
                out.nout
                    .push_str(&format!(" TOTAL WALL CLOCK TIME{:7} SEC.\n", i));
            }
        }

        // 50 WRITE (NOUT,60)
        //  60 FORMAT (1H )
        out.nout.push_str(" \n");

        // IF (MACH.EQ.4 .AND. NOSBE.GT.0) CALL NASLNK (-1,NOSBE,1)
        if input.mach == 4 && input.nosbe > 0 {
            out.naslnk = Some([-1, input.nosbe, 1]);
        }
        // GO TO 90
    }

    // 90 CONTINUE
    // CALL DBMSTF
    out.dbmstf_called = true;

    // DO 100 I = 1,4 / CLOSE ( I ) / 100 CONTINUE
    for unit in 1..=4 {
        out.closed_units.push(unit);
    }
    // DO 200 I = 7,22 / CLOSE ( I ) / 200 CONTINUE
    for unit in 7..=22 {
        out.closed_units.push(unit);
    }

    // CALL EXIT( 0 )
    out.exit_code = 0;

    out
}

/// Emit the `FORMAT (20)` end-of-job banner.
///
/// ```text
///    20 FORMAT (////40X,'* * * END OF JOB * * *', /1H1, /,' JOB TITLE = ',
///      1       17A4, /,' DATE:',I3,1H/,I2,1H/,I2, /,' END TIME:',I3,1H:,
///      2       I2,1H:,I2)
/// ```
///
/// The leading `////` terminates the current record and then emits three
/// more, i.e. four empty records. `1H1` is a one-character Hollerith
/// constant holding the digit `1`, not a form feed.
fn write_end_of_job(out: &mut String, le: &[i32; LE_LEN], date: &[i32; DATE_LEN], hh: i32, mm: i32, ss: i32) {
    // ////
    out.push_str("\n\n\n\n");
    // 40X,'* * * END OF JOB * * *'
    out.push_str(&format!("{:40}* * * END OF JOB * * *\n", ""));
    // /1H1
    out.push_str("1\n");
    // /,' JOB TITLE = ',17A4
    out.push_str(" JOB TITLE = ");
    for word in le.iter() {
        out.push_str(&a4(*word));
    }
    out.push('\n');
    // /,' DATE:',I3,1H/,I2,1H/,I2
    out.push_str(&format!(" DATE:{:3}/{:2}/{:2}\n", date[0], date[1], date[2]));
    // /,' END TIME:',I3,1H:,I2,1H:,I2
    out.push_str(&format!(" END TIME:{:3}:{:2}:{:2}\n", hh, mm, ss));
}

#[cfg(test)]
mod tests {
    use super::{a4, pexit, PexitInput, LE_LEN};

    /// The driver's `CHARACTER*68 LECHR` overlay of `LE(1..17)`.
    const LECHR: &str = "JOB TITLE ONE   LINE TWO    LINE THREE  LINE FOUR   LINE FIVE   SIX ";

    /// Pack four characters into one `INTEGER` word the way the pinned
    /// little-endian baseline stores them.
    fn pack4(chunk: &[u8]) -> i32 {
        i32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]])
    }

    /// `LE(1..17)` as the driver seeds it.
    fn seed_le() -> [i32; LE_LEN] {
        let bytes = LECHR.as_bytes();
        assert_eq!(bytes.len(), 4 * LE_LEN, "LECHR must overlay LE exactly");
        let mut le = [0i32; LE_LEN];
        for (k, word) in le.iter_mut().enumerate() {
            *word = pack4(&bytes[4 * k..4 * k + 4]);
        }
        le
    }

    /// The driver's fixed per-case inputs, in driver order.
    fn case_input(k: usize) -> PexitInput {
        let mut input = PexitInput {
            le: seed_le(),
            date: [95, 7, 4],
            mach: 5,
            nmsg: 0,
            irdict: 6,
            nosbe: 0,
            icpflg: 0,
            nout: 6,
            waltim: 3725,
            cputim: 12345,
            cputim_t: 678.9,
        };
        match k {
            2 => input.mach = 6,
            3 => {
                input.mach = 4;
                input.nosbe = 7;
            }
            4 => {
                input.le[0] = -1;
                input.le[1] = -1;
                input.le[8] = 0;
            }
            5 => {
                input.le[0] = -1;
                input.le[1] = -1;
                input.le[8] = -1;
            }
            6 => {
                input.nmsg = 3;
                input.icpflg = 1;
            }
            _ => {}
        }
        input
    }

    /// Emit exactly the text produced by `parity/drivers/pexit.f`.
    ///
    /// The driver runs one case per process because the oracle ends with
    /// `CALL EXIT(0)`, so the golden is the concatenation of the six runs.
    /// The stand-in markers are interleaved in the order the driver's stubs
    /// print them: `MSGWRT` first, then the `IRDICT` record, then the
    /// `NOUT` text, then `NASLNK`, then `DBMSTF`.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=6usize {
            let result = pexit(&case_input(k));

            out.push_str(&format!("--- CASE {} BEGIN ---\n", k));
            if result.msgwrt_called {
                out.push_str("MSGWRT CALLED\n");
            }
            out.push_str(&result.irdict);
            out.push_str(&result.nout);
            if let Some([a, b, c]) = result.naslnk {
                out.push_str(&format!("NASLNK CALLED {:4}{:4}{:4}\n", a, b, c));
            }
            if result.dbmstf_called {
                out.push_str("DBMSTF CALLED\n");
            }
        }
        out
    }

    #[test]
    fn pexit_parity() {
        let golden = include_str!("../../../../parity/golden/pexit.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "PEXIT output diverges from Fortran golden");
    }

    #[test]
    fn a4_decodes_little_endian_words() {
        // 'JOB ' stored little-endian.
        assert_eq!(a4(pack4(b"JOB ")), "JOB ");
        assert_eq!(a4(-1), "\u{ff}\u{ff}\u{ff}\u{ff}");
    }

    #[test]
    fn pexit_end_time_splits_wall_clock_into_hms() {
        // 3725 s = 1h 2m 5s, and the header carries that split.
        let result = pexit(&case_input(1));
        assert!(result.nout.contains(" END TIME:  1: 2: 5\n"));
        // MACH = 5 takes the ' TOTAL CPU TIME' arm, not the wall clock arm.
        assert!(result.nout.contains(" TOTAL CPU TIME 12345 SEC.\n"));
        assert!(!result.nout.contains("TOTAL WALL CLOCK TIME"));
    }

    #[test]
    fn pexit_mach_above_five_reports_wall_clock() {
        let result = pexit(&case_input(2));
        assert!(result.nout.contains(" TOTAL WALL CLOCK TIME  12345 SEC.\n"));
        assert!(!result.nout.contains("TOTAL CPU TIME"));
    }

    #[test]
    fn pexit_mach_four_uses_cputim_real_and_calls_naslnk() {
        let result = pexit(&case_input(3));
        // MACH = 4 skips the CPU/wall clock line entirely.
        assert!(!result.nout.contains("TOTAL CPU TIME"));
        assert!(!result.nout.contains("TOTAL WALL CLOCK TIME"));
        // ... and issues NASLNK (-1,NOSBE,1).
        assert_eq!(result.naslnk, Some([-1, 7, 1]));
    }

    #[test]
    fn pexit_short_form_selects_j_from_le9() {
        // LE(9) .GE. 0 -> J = 3, so six A4 words are printed.
        let result = pexit(&case_input(4));
        assert!(result.nout.contains("\n\n E ONE   LINE TWO    LINE\n"));
        // LE(9) .LT. 0 -> J = 5, so only four A4 words are printed.
        let result = pexit(&case_input(5));
        assert!(result.nout.contains("\n\n LINE TWO    LINE\n"));
    }

    #[test]
    fn pexit_message_queue_and_dictionary_branches() {
        let result = pexit(&case_input(6));
        assert!(result.msgwrt_called);
        assert_eq!(result.irdict, "$ END OF CHECKPOINT DICTIONARY\n");
        // The quiet cases take neither branch.
        let quiet = pexit(&case_input(1));
        assert!(!quiet.msgwrt_called);
        assert_eq!(quiet.irdict, "");
    }

    #[test]
    fn pexit_always_closes_the_same_units_and_exits_zero() {
        let result = pexit(&case_input(1));
        let expected: Vec<i32> = (1..=4).chain(7..=22).collect();
        assert_eq!(result.closed_units, expected);
        assert_eq!(result.exit_code, 0);
        assert!(result.dbmstf_called);
    }
}
