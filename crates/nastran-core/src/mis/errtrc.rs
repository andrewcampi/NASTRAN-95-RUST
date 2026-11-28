//! Port of `mds/errtrc.f` — diagnostic trace of a named integer.
//!
//! The Fortran source is:
//!
//! ```text
//!        SUBROUTINE ERRTRC ( NAME, IVAL )
//!        CHARACTER *(*) NAME
//!        COMMON / SYSTEM / ISYSBF, NOUT
//!        WRITE ( NOUT, * ) ' ERRTRC CALLED'
//!        WRITE ( NOUT, * ) ' NAME=',NAME
//!        WRITE ( NOUT, * ) ' IVAL=',IVAL
//!        RETURN
//!        END
//! ```
//!
//! `ERRTRC` has no computation at all: it is three list-directed `WRITE`s to
//! the `NOUT` unit of `COMMON /SYSTEM/`. The port therefore returns the exact
//! bytes the Fortran would have written, so a caller can route them to
//! whatever unit it owns. `NOUT` and `ISYSBF` are not read by the routine
//! body, so they are not parameters here.
//!
//! The list-directed formatting is reproduced literally, because it is the
//! only thing the routine does:
//!
//! * every record starts with the list-directed record separator, one blank;
//! * a character item is emitted with no separating blank, blank-padded to
//!   the declared length of the actual argument — so the caller passes the
//!   already-padded name, exactly as `CHARACTER*(*)` receives it;
//! * an integer item is emitted right-justified in a 12-column field.
//!
//! The Fortran remains the oracle; `parity/golden/errtrc.txt` is captured
//! from `parity/drivers/errtrc.f` built against the pinned baseline.

/// Width of the list-directed integer field gfortran uses for `INTEGER`.
pub const LIST_INT_WIDTH: usize = 12;

/// Port of `SUBROUTINE ERRTRC ( NAME, IVAL )`.
///
/// Returns the text the Fortran writes to `NOUT`:
///
/// ```text
///  ERRTRC CALLED
///  NAME=<name>
///  IVAL=<ival>
/// ```
///
/// `name` must already be blank-padded to the declared length of the Fortran
/// actual argument, because `CHARACTER*(*)` sees the padded value.
pub fn errtrc(name: &str, ival: i32) -> String {
    let mut out = String::new();
    // WRITE ( NOUT, * ) ' ERRTRC CALLED'
    out.push_str("  ERRTRC CALLED\n");
    // WRITE ( NOUT, * ) ' NAME=',NAME
    out.push_str("  NAME=");
    out.push_str(name);
    out.push('\n');
    // WRITE ( NOUT, * ) ' IVAL=',IVAL
    out.push_str("  IVAL=");
    out.push_str(&format!("{:>width$}", ival, width = LIST_INT_WIDTH));
    out.push('\n');
    out
}

#[cfg(test)]
mod tests {
    use super::errtrc;

    /// Emit exactly the text produced by `parity/drivers/errtrc.f`.
    ///
    /// The driver declares `CHARACTER*12 NAME12`, `CHARACTER*4 NAME4` and
    /// `CHARACTER*1 NAME1`, so the names below are already blank-padded to
    /// the declared length, exactly as `CHARACTER*(*)` receives them.
    fn driver_output() -> String {
        // (declared name, IVAL) per case, in driver order.
        let cases: [(&str, i32); 4] = [
            ("ALPHA       ", 7),
            ("BETA", -3),
            ("Z", 0),
            ("GAMMA-DELTA ", 123456),
        ];

        let mut out = String::new();
        for &(name, ival) in cases.iter() {
            out.push_str(&errtrc(name, ival));
        }
        out
    }

    #[test]
    fn errtrc_parity() {
        let golden = include_str!("../../../../parity/golden/errtrc.txt");
        let got = driver_output();
        // Printed so the parity diff can be reproduced from the test run.
        print!("{}", got);
        assert_eq!(got, golden, "ERRTRC output diverges from Fortran golden");
    }

    #[test]
    fn errtrc_integer_field_is_twelve_columns() {
        // The list-directed integer field is 12 columns wide and
        // right-justified, so a negative value keeps its sign in the field.
        assert_eq!(errtrc("X", -3), "  ERRTRC CALLED\n  NAME=X\n  IVAL=          -3\n");
        assert_eq!(errtrc("X", 0), "  ERRTRC CALLED\n  NAME=X\n  IVAL=           0\n");
    }
}
