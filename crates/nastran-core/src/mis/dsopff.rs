//! Port of `mds/dsopff.f` — open a formatted-sequential scratch file and
//! reopen it as a direct-access unformatted file.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSOPFF ( DSNAME, IUNIT, ISTATUS )
//!       CHARACTER*72 DSNAME
//!       COMMON / SYSTEM / SYSBUF, IWR
//!       COMMON / MACHIN / MAC(3), LQRO
//!       INCLUDE 'DSIOF.COM'
//!       NBUFF4 = NBUFF * ( MOD(LQRO,100) / 10 )
//!       OPEN ( UNIT=IUNIT, FILE=DSNAME, RECL=NBUFF4, FORM='UNFORMATTED',
//!      &       ACCESS='DIRECT', IOSTAT=ISTATUS, ERR=701, STATUS='UNKNOWN' )
//!       GO TO 777
//!   701 WRITE ( IWR, 901 ) IUNIT, ISTATUS, DSNAME
//!   901 FORMAT(//,' FATAL ERROR IN DSOPFF, UNABLE TO OPEN UNIT=',I4,
//!      & ' IOSTAT=',I5,/,' FILE NAME=',A72 )
//!       ICCERR = ISTATUS
//!       CALL DSMSG  ( 101 )
//!       CALL MESAGE ( -61, 0, 0 )
//!   777 RETURN
//!       END
//! ```
//!
//! `NBUFF4` is the record length in words. `MOD(LQRO,100) / 10` is *integer*
//! division, so a machine word whose low two decimal digits are below ten
//! yields a zero record length and the `OPEN` fails. The port keeps the
//! truncating division exactly.
//!
//! The `OPEN` itself, `DSMSG` and `MESAGE` are outside this ticket, so they
//! are modelled as the [`DsopffHost`] trait. The `OPEN` returns the `IOSTAT`
//! the runtime reported; a non-zero value takes the `ERR=701` arm.
//!
//! The Fortran remains the oracle; `parity/golden/dsopff.txt` is captured
//! from `parity/drivers/dsopff.f` built against the pinned baseline.

/// `NBUFF4 = NBUFF * ( MOD(LQRO,100) / 10 )`.
///
/// Fortran `MOD` and integer `/` both truncate toward zero, which is what
/// Rust's `%` and `/` do for `i32`, so the expression is transcribed
/// verbatim.
#[inline]
pub fn nbuff4(nbuff: i32, lqro: i32) -> i32 {
    nbuff * ((lqro % 100) / 10)
}

/// The `/SYSTEM/`, `/MACHIN/` and `/DSIO/` words `DSOPFF` reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsopffState {
    /// `IWR` from `/SYSTEM/`: the unit the fatal message is written to.
    pub iwr: i32,
    /// `LQRO` from `/MACHIN/`: the machine word length.
    pub lqro: i32,
    /// `NBUFF` from `/DSIO/`: the buffer length in words.
    pub nbuf: i32,
    /// `ICCERR` from `/DSIO/`: set to `ISTATUS` on the error arm.
    pub iccerr: i32,
}

impl DsopffState {
    /// A zeroed state.
    pub fn new() -> Self {
        Self {
            iwr: 0,
            lqro: 0,
            nbuf: 0,
            iccerr: 0,
        }
    }
}

impl Default for DsopffState {
    fn default() -> Self {
        Self::new()
    }
}

/// The three external effects `DSOPFF` performs.
pub trait DsopffHost {
    /// `OPEN ( UNIT=IUNIT, FILE=DSNAME, RECL=NBUFF4, FORM='UNFORMATTED',
    /// ACCESS='DIRECT', IOSTAT=ISTATUS, STATUS='UNKNOWN' )`.
    ///
    /// Returns the `IOSTAT` the runtime reported; `0` means the file is open.
    fn open_direct(&mut self, unit: i32, file: &str, recl: i32) -> i32;
    /// `CALL DSMSG ( IMSG )`.
    fn dsmsg(&mut self, imsg: i32);
    /// `CALL MESAGE ( NO, PARM, NAME )`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);
}

/// What `DSOPFF` produced: the `ISTATUS` it returned and the text it wrote to
/// `IWR` (empty on the success arm).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsopffResult {
    /// `ISTATUS`: `0` on success, the runtime `IOSTAT` on failure.
    pub istatus: i32,
    /// The `WRITE ( IWR, 901 )` text, or `""` when the open succeeded.
    pub text: String,
}

/// Fortran `Iw` edit descriptor: right-justified in `w` columns, and the
/// whole number when it does not fit.
#[inline]
pub fn i_fmt(v: i32, w: usize) -> String {
    let s = v.to_string();
    if s.len() >= w {
        s
    } else {
        format!("{}{}", " ".repeat(w - s.len()), s)
    }
}

/// Fortran `Aw` edit descriptor: the first `w` characters, blank padded.
#[inline]
pub fn a_fmt(s: &str, w: usize) -> String {
    let mut out: String = s.chars().take(w).collect();
    while out.chars().count() < w {
        out.push(' ');
    }
    out
}

/// Port of `SUBROUTINE DSOPFF`.
///
/// ```text
/// NBUFF4 = NBUFF * ( MOD(LQRO,100) / 10 )
/// OPEN ( UNIT=IUNIT, FILE=DSNAME, RECL=NBUFF4, ... IOSTAT=ISTATUS, ERR=701 )
/// GO TO 777
/// 701 WRITE ( IWR, 901 ) IUNIT, ISTATUS, DSNAME
///     ICCERR = ISTATUS
///     CALL DSMSG  ( 101 )
///     CALL MESAGE ( -61, 0, 0 )
/// 777 RETURN
/// ```
///
/// `DSNAME` is `CHARACTER*72`; the `A72` edit descriptor pads a shorter name
/// with blanks, which [`a_fmt`] reproduces.
pub fn dsopff(
    state: &mut DsopffState,
    host: &mut dyn DsopffHost,
    dsname: &str,
    iunit: i32,
) -> DsopffResult {
    // NBUFF4 = NBUFF * ( MOD(LQRO,100) / 10 )
    let recl = nbuff4(state.nbuf, state.lqro);

    // OPEN ( ... IOSTAT=ISTATUS, ERR=701 ... )
    let istatus = host.open_direct(iunit, dsname, recl);

    // GO TO 777
    if istatus == 0 {
        return DsopffResult {
            istatus,
            text: String::new(),
        };
    }

    // 701 WRITE ( IWR, 901 ) IUNIT, ISTATUS, DSNAME
    let text = format!(
        "\n\n FATAL ERROR IN DSOPFF, UNABLE TO OPEN UNIT={} IOSTAT={}\n FILE NAME={}\n",
        i_fmt(iunit, 4),
        i_fmt(istatus, 5),
        a_fmt(dsname, 72)
    );

    // ICCERR = ISTATUS
    state.iccerr = istatus;
    // CALL DSMSG  ( 101 )
    host.dsmsg(101);
    // CALL MESAGE ( -61, 0, 0 )
    host.mesage(-61, 0, [0, 0]);

    DsopffResult { istatus, text }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the `DSMSG` / `MESAGE` calls and answers the `OPEN` with the
    /// `IOSTAT` the pinned baseline reported for the same inputs.
    #[derive(Default)]
    struct TraceHost {
        /// `(KND, ARG)` per call; `KND` is 1 for `DSMSG` and 2 for `MESAGE`.
        log: Vec<(i32, i32)>,
        /// When set, the `OPEN` fails with this `IOSTAT` regardless of `RECL`.
        force_istat: Option<i32>,
        /// The `(unit, file, recl)` the `OPEN` was handed.
        opened: Option<(i32, String, i32)>,
    }

    impl DsopffHost for TraceHost {
        fn open_direct(&mut self, unit: i32, file: &str, recl: i32) -> i32 {
            self.opened = Some((unit, file.to_string(), recl));
            if let Some(v) = self.force_istat {
                return v;
            }
            // gfortran rejects a non-positive RECL with IOSTAT 5002.
            if recl <= 0 {
                5002
            } else {
                0
            }
        }
        fn dsmsg(&mut self, imsg: i32) {
            self.log.push((1, imsg));
        }
        fn mesage(&mut self, no: i32, _parm: i32, _name: [i32; 2]) {
            self.log.push((2, no));
        }
    }

    /// Emits exactly the text `parity/drivers/dsopff.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=4 {
            let mut s = DsopffState::new();
            s.iwr = 6;
            s.lqro = 50;
            s.nbuf = 100;
            let mut host = TraceHost::default();
            let mut dsname = "dsopff_drv.dat".to_string();
            if k == 2 {
                s.nbuf = 0;
            }
            if k == 3 {
                s.lqro = 9;
            }
            if k == 4 {
                dsname = "/nonexistent-dir-gag50/dsopff.dat".to_string();
                host.force_istat = Some(2);
            }
            let iunit = 40 + k;
            let r = dsopff(&mut s, &mut host, &dsname, iunit);
            out.push_str(&r.text);
            out.push_str(&format!(
                "CASE {} UNIT={} ISTATUS={} NTRACE={} {} {} {} {}\n",
                k,
                i_fmt(iunit, 3),
                i_fmt(r.istatus, 6),
                i_fmt(host.log.len() as i32, 1),
                i_fmt(host.log.first().map(|c| c.0).unwrap_or(0), 1),
                i_fmt(host.log.first().map(|c| c.1).unwrap_or(0), 6),
                i_fmt(host.log.get(1).map(|c| c.0).unwrap_or(0), 1),
                i_fmt(host.log.get(1).map(|c| c.1).unwrap_or(0), 6)
            ));
        }
        out
    }

    #[test]
    fn dsopff_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsopff_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsopff.txt");
        assert_eq!(got, want, "DSOPFF output differs from Fortran golden");
    }

    #[test]
    fn nbuff4_truncates_the_integer_division() {
        // MOD(LQRO,100)/10 is integer division: 9/10 is 0, not 0.9.
        assert_eq!(nbuff4(100, 50), 500);
        assert_eq!(nbuff4(100, 9), 0);
        assert_eq!(nbuff4(100, 10), 100);
        assert_eq!(nbuff4(100, 99), 900);
        assert_eq!(nbuff4(0, 50), 0);
        // MOD(150,100) = 50, so the hundreds digit is ignored.
        assert_eq!(nbuff4(100, 150), 500);
    }

    #[test]
    fn dsopff_success_arm_writes_nothing() {
        let mut s = DsopffState::new();
        s.nbuf = 100;
        s.lqro = 50;
        let mut host = TraceHost::default();
        let r = dsopff(&mut s, &mut host, "dsopff_drv.dat", 41);
        assert_eq!(r.istatus, 0);
        assert_eq!(r.text, "");
        assert!(host.log.is_empty());
        assert_eq!(s.iccerr, 0);
        assert_eq!(
            host.opened,
            Some((41, "dsopff_drv.dat".to_string(), 500))
        );
    }

    #[test]
    fn dsopff_error_arm_reports_101_and_minus_61() {
        let mut s = DsopffState::new();
        s.nbuf = 0;
        s.lqro = 50;
        let mut host = TraceHost::default();
        let r = dsopff(&mut s, &mut host, "dsopff_drv.dat", 42);
        assert_eq!(r.istatus, 5002);
        assert_eq!(s.iccerr, 5002);
        assert_eq!(host.log, vec![(1, 101), (2, -61)]);
        assert!(r.text.starts_with("\n\n FATAL ERROR IN DSOPFF"));
        assert!(r.text.contains("UNABLE TO OPEN UNIT=  42 IOSTAT= 5002\n"));
    }

    #[test]
    fn dsopff_pads_a_short_name_to_72_columns() {
        let mut s = DsopffState::new();
        s.nbuf = 0;
        let mut host = TraceHost::default();
        let r = dsopff(&mut s, &mut host, "AB", 7);
        let last = r.text.lines().last().unwrap();
        assert_eq!(last, format!(" FILE NAME=AB{}", " ".repeat(70)));
    }
}
