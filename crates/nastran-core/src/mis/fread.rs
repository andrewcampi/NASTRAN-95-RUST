//! Port of `mis/fread.f` — read a record and report a fatal read error.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE FREAD (FILE,BLOCK,N,EOR)
//! C
//!       INTEGER FILE,EOR
//!       REAL BLOCK(1),SUBNAM(2)
//!       DATA SUBNAM / 4H FRE,4HAD  /
//! C
//!       CALL READ (*100,*101,FILE,BLOCK,N,EOR,K)
//!       RETURN
//!   100 K = -2
//!       GO TO 110
//!   101 K = -3
//!   110 CALL MESAGE (K,FILE,SUBNAM)
//!       GO TO 110
//!       END
//! ```
//!
//! `FREAD` is a thin wrapper over `READ`: the normal return is passed
//! straight through, and the two alternate returns turn into a fatal
//! `MESAGE` with code `-2` (end of file) or `-3` (end of record).
//!
//! `READ` and `MESAGE` are separate modules and are not part of this ticket,
//! so they are modelled as the [`FreadCalls`] trait.
//!
//! The trailing `GO TO 110` is an infinite loop in the Fortran: `MESAGE`
//! never returns for a negative code, so the loop is unreachable in practice.
//! The port keeps the loop and gives [`FreadCalls::mesage`] the diverging
//! return type `!`, which states the same fact to the compiler.

/// The `DATA SUBNAM / 4H FRE,4HAD  /` name `FREAD` reports to `MESAGE`.
pub const SUBNAM: [i32; 2] = [0x4552_4620, 0x2020_4441];

/// Which return `READ` took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadReturn {
    /// Normal return: the record was read.
    Normal,
    /// Alternate return 1: end of file.
    Alt1,
    /// Alternate return 2: end of record.
    Alt2,
}

/// The two routines `FREAD` calls.
pub trait FreadCalls {
    /// `CALL READ (*100,*101,FILE,BLOCK,N,EOR,K)`.
    ///
    /// `block` is the `REAL BLOCK(1)` argument; the Fortran passes it as a
    /// `REAL` array even though `READ` declares `INTEGER IDATA(1)`.
    fn read(&mut self, file: i32, block: &mut [f32], n: i32, eor: &mut i32) -> ReadReturn;

    /// `CALL MESAGE (K,FILE,SUBNAM)`.
    ///
    /// Diverges: the real `MESAGE` aborts the job for a negative code.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) -> !;
}

/// Port of `SUBROUTINE FREAD`.
///
/// ```text
/// CALL READ (*100,*101,FILE,BLOCK,N,EOR,K)
/// RETURN
/// 100 K = -2
///     GO TO 110
/// 101 K = -3
/// 110 CALL MESAGE (K,FILE,SUBNAM)
///     GO TO 110
/// ```
///
/// The normal return leaves `BLOCK`, `N` and `EOR` exactly as `READ` left
/// them. The alternate returns report `-2` and `-3` respectively, with the
/// file number as the message parameter and `' FRE' 'AD  '` as the name.
#[inline]
pub fn fread<S: FreadCalls>(calls: &mut S, file: i32, block: &mut [f32], n: i32, eor: &mut i32) {
    match calls.read(file, block, n, eor) {
        ReadReturn::Normal => {}
        ReadReturn::Alt1 => loop {
            calls.mesage(-2, file, SUBNAM);
        },
        ReadReturn::Alt2 => loop {
            calls.mesage(-3, file, SUBNAM);
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mis::pexit::a4;

    /// Test double for `READ` and `MESAGE`, matching the stubs in
    /// `parity/drivers/fread.f`.
    struct Recorder {
        ncalls: i32,
        argseen: [i32; 3],
        mesage: Option<(i32, i32, [i32; 2])>,
        ret: ReadReturn,
    }

    impl Recorder {
        fn new(ret: ReadReturn) -> Self {
            Self {
                ncalls: 0,
                argseen: [0; 3],
                mesage: None,
                ret,
            }
        }
    }

    impl FreadCalls for Recorder {
        fn read(&mut self, file: i32, block: &mut [f32], n: i32, eor: &mut i32) -> ReadReturn {
            self.ncalls += 1;
            self.argseen = [file, n, *eor];
            if self.ret == ReadReturn::Normal {
                block[0] = 1.5;
                block[1] = 2.5;
                block[2] = 3.5;
                block[3] = 4.5;
                *eor = 1;
            }
            self.ret
        }

        fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]) -> ! {
            self.mesage = Some((no, parm, name));
            // The real MESAGE aborts the job for a negative code.
            panic!("FREAD: fatal MESAGE {no}");
        }
    }

    /// Reproduces the text `parity/drivers/fread.f` prints.
    fn driver_output() -> String {
        let mut out = String::new();

        // CASE 1: READ returns normally.
        let mut block = [-1.0f32; 8];
        let mut eor = -9;
        let mut rec = Recorder::new(ReadReturn::Normal);
        fread(&mut rec, 201, &mut block, 4, &mut eor);
        out.push_str(&format!(
            "CASE {} {:4} {:4} {:2} {:4} {:4} {:4} {:6.1} {:6.1} {:6.1} {:6.1} {:6.1}\n",
            1,
            201,
            eor,
            rec.ncalls,
            rec.argseen[0],
            rec.argseen[1],
            rec.argseen[2],
            block[0],
            block[1],
            block[2],
            block[3],
            block[4]
        ));

        // CASE 2: READ takes alternate return 1; MESAGE is fatal.
        let mut block = [-1.0f32; 8];
        let mut eor = -9;
        let mut rec = Recorder::new(ReadReturn::Alt1);
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fread(&mut rec, 202, &mut block, 4, &mut eor);
        }));
        assert!(caught.is_err(), "FREAD must not return after a fatal MESAGE");
        let (no, parm, name) = rec.mesage.expect("MESAGE must have been called");
        out.push_str(&format!(
            "MESAGE {:4} {:6} {}{}\n",
            no,
            parm,
            a4(name[0]),
            a4(name[1])
        ));
        out
    }

    #[test]
    fn fread_parity() {
        let golden = include_str!("../../../../parity/golden/fread.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "FREAD output diverges from Fortran golden");
    }

    #[test]
    fn fread_normal_return_leaves_the_arguments_alone() {
        let mut block = [-1.0f32; 8];
        let mut eor = -9;
        let mut rec = Recorder::new(ReadReturn::Normal);
        fread(&mut rec, 201, &mut block, 4, &mut eor);
        assert_eq!(rec.ncalls, 1);
        assert_eq!(rec.argseen, [201, 4, -9]);
        assert_eq!(eor, 1, "EOR is whatever READ left in it");
        assert_eq!(block[4], -1.0, "FREAD must not touch BLOCK itself");
    }

    #[test]
    fn fread_alternate_return_one_reports_minus_two() {
        let mut block = [-1.0f32; 8];
        let mut eor = -9;
        let mut rec = Recorder::new(ReadReturn::Alt1);
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fread(&mut rec, 202, &mut block, 4, &mut eor);
        }));
        assert!(caught.is_err());
        assert_eq!(rec.mesage, Some((-2, 202, SUBNAM)));
    }

    #[test]
    fn fread_alternate_return_two_reports_minus_three() {
        let mut block = [-1.0f32; 8];
        let mut eor = -9;
        let mut rec = Recorder::new(ReadReturn::Alt2);
        let caught = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fread(&mut rec, 203, &mut block, 4, &mut eor);
        }));
        assert!(caught.is_err());
        assert_eq!(rec.mesage, Some((-3, 203, SUBNAM)));
    }

    #[test]
    fn subnam_decodes_to_the_fortran_hollerith() {
        assert_eq!(a4(SUBNAM[0]), " FRE");
        assert_eq!(a4(SUBNAM[1]), "AD  ");
    }
}
