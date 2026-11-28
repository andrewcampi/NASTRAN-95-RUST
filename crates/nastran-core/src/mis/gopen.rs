//! Port of `mis/gopen.f` — open a file and prime its header record.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE GOPEN (FILE,BUFFER,OPTION)
//! C
//!       INTEGER FILE,OPTION,ERR,OUTREW,OUTNOR
//!       REAL    BUFFER(1),SUBNAM(2),HEADER(2)
//!       DATA    SUBNAM / 4H GOP,4HEN  /
//!       DATA    OUTREW,INPNOR,OUTNOR  / 1,2,3 /
//! C
//!       CALL OPEN (*200,FILE,BUFFER,OPTION)
//!       IF (OPTION.EQ.INPNOR .OR. OPTION.EQ.OUTNOR) GO TO 150
//!       IF (OPTION.EQ.OUTREW)  GO TO 110
//!       CALL READ (*201,*202,FILE,HEADER,2,1,ERR)
//!       GO TO 150
//!   110 CALL FNAME (FILE,HEADER)
//!       CALL WRITE (FILE,HEADER,2,1)
//!   150 RETURN
//! C
//!   200 ERR = -1
//!       GO TO 210
//!   201 ERR = -2
//!       GO TO 210
//!   202 ERR = -3
//!   210 CALL MESAGE (ERR,FILE,SUBNAM)
//! C
//!       RETURN
//!       END
//! ```
//!
//! `OPEN`, `READ`, `WRITE`, `FNAME` and `MESAGE` are separate modules and
//! are not part of this ticket, so they are modelled as the [`GopenCalls`]
//! trait.
//!
//! `HEADER` is a local `REAL(2)` that is always written before it is read
//! (`FNAME` fills it on the `OUTREW` arm, `READ` fills it on the input arm),
//! so the port can start it at zero without changing any observable value.

/// The `DATA SUBNAM / 4H GOP,4HEN  /` name `GOPEN` reports to `MESAGE`.
pub const SUBNAM: [i32; 2] = [0x504F_4720, 0x2020_4E45];

/// `DATA OUTREW,INPNOR,OUTNOR / 1,2,3 /`.
pub const OUTREW: i32 = 1;
/// `DATA OUTREW,INPNOR,OUTNOR / 1,2,3 /`.
pub const INPNOR: i32 = 2;
/// `DATA OUTREW,INPNOR,OUTNOR / 1,2,3 /`.
pub const OUTNOR: i32 = 3;

/// Which return `OPEN` took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OpenReturn {
    /// Normal return: the file is open.
    Normal,
    /// Alternate return 1: the open failed.
    Alt1,
}

/// Which return `READ` took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadReturn {
    /// Normal return: the header was read.
    Normal,
    /// Alternate return 1: end of file.
    Alt1,
    /// Alternate return 2: end of record.
    Alt2,
}

/// The five routines `GOPEN` calls.
pub trait GopenCalls {
    /// `CALL OPEN (*200,FILE,BUFFER,OPTION)`.
    fn open(&mut self, file: i32, buffer: &mut [f32], option: i32) -> OpenReturn;
    /// `CALL READ (*201,*202,FILE,HEADER,2,1,ERR)`.
    fn read(&mut self, file: i32, header: &mut [f32], n: i32, eor: i32) -> ReadReturn;
    /// `CALL FNAME (FILE,HEADER)`.
    fn fname(&mut self, file: i32, header: &mut [f32]);
    /// `CALL WRITE (FILE,HEADER,2,1)`.
    fn write(&mut self, file: i32, header: &[f32], n: i32, eor: i32);
    /// `CALL MESAGE (ERR,FILE,SUBNAM)`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);
}

/// Port of `SUBROUTINE GOPEN`.
///
/// ```text
/// CALL OPEN (*200,FILE,BUFFER,OPTION)
/// IF (OPTION.EQ.INPNOR .OR. OPTION.EQ.OUTNOR) GO TO 150
/// IF (OPTION.EQ.OUTREW)  GO TO 110
/// CALL READ (*201,*202,FILE,HEADER,2,1,ERR)
/// GO TO 150
/// 110 CALL FNAME (FILE,HEADER)
///     CALL WRITE (FILE,HEADER,2,1)
/// 150 RETURN
/// 200 ERR = -1
/// 201 ERR = -2
/// 202 ERR = -3
/// 210 CALL MESAGE (ERR,FILE,SUBNAM)
/// ```
///
/// The `OPEN` alternate return is tested first, so a failed open never
/// reaches the option dispatch. `INPNOR` and `OUTNOR` are tested together
/// before `OUTREW`, and any other option value falls through to the `READ`
/// arm. `MESAGE` returns here (unlike in `FREAD`), so the error arms fall
/// through to the common `RETURN`.
#[inline]
pub fn gopen<S: GopenCalls>(calls: &mut S, file: i32, buffer: &mut [f32], option: i32) {
    if calls.open(file, buffer, option) == OpenReturn::Alt1 {
        calls.mesage(-1, file, SUBNAM);
        return;
    }
    if option == INPNOR || option == OUTNOR {
        return;
    }
    let mut header = [0.0f32; 2];
    if option == OUTREW {
        calls.fname(file, &mut header);
        calls.write(file, &header, 2, 1);
        return;
    }
    match calls.read(file, &mut header, 2, 1) {
        ReadReturn::Normal => {}
        ReadReturn::Alt1 => calls.mesage(-2, file, SUBNAM),
        ReadReturn::Alt2 => calls.mesage(-3, file, SUBNAM),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::pexit::a4;

    /// Test double for the five callees, matching the stubs in
    /// `parity/drivers/gopen.f`. The alternate returns are selected by the
    /// file number, exactly as the Fortran stubs do.
    #[derive(Default)]
    struct Recorder {
        trace: Vec<i32>,
        nameseen: Vec<i32>,
        // The Fortran driver indexes these by NTRACE, i.e. by the position
        // of the MESAGE call in the trace, not by the message count.
        mesno: [i32; 5],
        mesparm: [i32; 5],
        mesnam: [[i32; 2]; 5],
    }

    impl Recorder {
        fn record(&mut self, which: i32, seen: i32) {
            self.trace.push(which);
            self.nameseen.push(seen);
        }
    }

    impl GopenCalls for Recorder {
        fn open(&mut self, file: i32, _buffer: &mut [f32], _option: i32) -> OpenReturn {
            self.record(1, file);
            if file == 705 {
                OpenReturn::Alt1
            } else {
                OpenReturn::Normal
            }
        }

        fn read(&mut self, file: i32, header: &mut [f32], _n: i32, _eor: i32) -> ReadReturn {
            self.record(2, file);
            if file == 706 {
                return ReadReturn::Alt1;
            }
            if file == 707 {
                return ReadReturn::Alt2;
            }
            header[0] = 11.0;
            header[1] = 12.0;
            ReadReturn::Normal
        }

        fn fname(&mut self, file: i32, header: &mut [f32]) {
            self.record(3, file);
            header[0] = file as f32;
            header[1] = 0.0;
        }

        fn write(&mut self, file: i32, _header: &[f32], _n: i32, _eor: i32) {
            self.record(4, file);
        }

        fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) {
            self.record(5, 0);
            let i = self.trace.len() - 1;
            self.mesno[i] = no;
            self.mesparm[i] = parm;
            self.mesnam[i] = name;
        }
    }

    /// Reproduces the text `parity/drivers/gopen.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=7 {
            let mut buffer = [-1.0f32; 4];
            let file = 700 + k as i32;
            let option = match k {
                2 => 1,
                3 => 2,
                4 => 3,
                _ => 0,
            };
            let mut rec = Recorder::default();
            gopen(&mut rec, file, &mut buffer, option);

            let mut trace = [0i32; 5];
            let mut nameseen = [0i32; 5];
            for i in 0..5 {
                trace[i] = rec.trace.get(i).copied().unwrap_or(0);
                nameseen[i] = rec.nameseen.get(i).copied().unwrap_or(0);
            }
            let mesno = rec.mesno;
            let mesparm = rec.mesparm;
            out.push_str(&format!(
                "CASE {} {:4} {:2} {} {:1} {:1} {:1} {:1} {:1} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4} {:4}\n",
                k,
                file,
                option,
                rec.trace.len(),
                trace[0],
                trace[1],
                trace[2],
                trace[3],
                trace[4],
                nameseen[0],
                nameseen[1],
                nameseen[2],
                nameseen[3],
                nameseen[4],
                mesno[0],
                mesno[1],
                mesno[2],
                mesno[3],
                mesno[4],
                mesparm[0],
                mesparm[1],
                mesparm[2],
                mesparm[3],
                mesparm[4]
            ));
            if let Some(&last) = rec.trace.last() {
                if last == 5 {
                    let i = rec.trace.len() - 1;
                    let name = rec.mesnam[i];
                    out.push_str(&format!(
                        "MESAGE {:4} {:6} {}{}\n",
                        rec.mesno[i],
                        rec.mesparm[i],
                        a4(name[0]),
                        a4(name[1])
                    ));
                }
            }
        }
        out
    }

    #[test]
    fn gopen_parity() {
        let golden = include_str!("../../../../parity/golden/gopen.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "GOPEN output diverges from Fortran golden");
    }

    #[test]
    fn gopen_input_option_reads_the_header() {
        let mut buffer = [-1.0f32; 4];
        let mut rec = Recorder::default();
        gopen(&mut rec, 701, &mut buffer, 0);
        assert_eq!(rec.trace, vec![1, 2]);
        assert_eq!(rec.mesno, [0; 5]);
    }

    #[test]
    fn gopen_rewind_option_writes_the_header() {
        let mut buffer = [-1.0f32; 4];
        let mut rec = Recorder::default();
        gopen(&mut rec, 702, &mut buffer, OUTREW);
        assert_eq!(rec.trace, vec![1, 3, 4]);
        assert_eq!(rec.mesno, [0; 5]);
    }

    #[test]
    fn gopen_normal_options_do_no_header_io() {
        for option in [INPNOR, OUTNOR] {
            let mut buffer = [-1.0f32; 4];
            let mut rec = Recorder::default();
            gopen(&mut rec, 703, &mut buffer, option);
            assert_eq!(rec.trace, vec![1], "option {option} must stop after OPEN");
        }
    }

    #[test]
    fn gopen_open_failure_reports_minus_one() {
        let mut buffer = [-1.0f32; 4];
        let mut rec = Recorder::default();
        gopen(&mut rec, 705, &mut buffer, 0);
        assert_eq!(rec.trace, vec![1, 5]);
        assert_eq!(rec.mesno[1], -1);
        assert_eq!(rec.mesparm[1], 705);
        assert_eq!(rec.mesnam[1], SUBNAM);
    }

    #[test]
    fn gopen_read_alternate_returns_report_minus_two_and_minus_three() {
        for (file, want) in [(706, -2), (707, -3)] {
            let mut buffer = [-1.0f32; 4];
            let mut rec = Recorder::default();
            gopen(&mut rec, file, &mut buffer, 0);
            assert_eq!(rec.trace, vec![1, 2, 5]);
            assert_eq!(rec.mesno[2], want);
            assert_eq!(rec.mesparm[2], file);
        }
    }

    #[test]
    fn subnam_decodes_to_the_fortran_hollerith() {
        assert_eq!(a4(SUBNAM[0]), " GOP");
        assert_eq!(a4(SUBNAM[1]), "EN  ");
    }
}
