//! Port of `mds/dsocff.f` — delete any existing file on `IUNIT` and reopen it
//! as a new direct-access unformatted dataset.
//!
//! The Fortran source, with trailing blanks stripped, is:
//!
//! ```text
//!       SUBROUTINE DSOCFF ( DSNAME, IUNIT, ISTATUS )
//!       CHARACTER*72      DSNAME
//!       COMMON / SYSTEM / SYSBUF, IWR
//!       COMMON / MACHIN / MAC(3), LQRO
//!       INCLUDE  'DSIOF.COM'
//!       OPEN  ( UNIT=IUNIT, FILE=DSNAME    , IOSTAT=ISTATUS, ERR=100
//!      &,       STATUS='UNKNOWN' )
//!   100 CLOSE ( UNIT=IUNIT, STATUS='DELETE', IOSTAT=ISTATUS, ERR=701 )
//!       nbuff4 = nbuff * ( MOD(LQRO,100) / 10 )
//!       OPEN  ( UNIT=IUNIT, FILE=DSNAME, RECL=NBUFF4, STATUS='NEW'
//!      &,       access='direct', form='unformatted',IOSTAT=ISTATUS
//!      &,       ERR=702 )
//!       GO TO 777
//!   701 WRITE ( IWR, 901 ) IUNIT, ISTATUS, DSNAME
//!   901 FORMAT(//,' FATAL ERROR IN DSOCFF, UNABLE TO CLOSE UNIT=',I4
//!      &,         ' STATUS='I4
//!      &,       /,' FILE NAME=',A72 )
//!       ICCERR = ISTATUS
//!       CALL DSMSG  ( 101 )
//!       CALL MESAGE ( -61, 0, 0 )
//!   702 WRITE ( IWR, 902 ) IUNIT, ISTATUS, DSNAME
//!   902 FORMAT(//,' FATAL ERROR IN DSOCFF, UNABLE TO OPEN UNIT=',I4
//!      &,         ' STATUS=',I4
//!      &,       /,' FILE NAME=',A72 )
//!       ICCERR = ISTATUS
//!       CALL DSMSG  ( 101 )
//!       CALL MESAGE ( -61, 0, 0 )
//!   777 RETURN
//!       END
//! ```
//!
//! Three details are load-bearing:
//!
//! * `100` is a labelled *statement*, not a branch target that skips ahead.
//!   After the `CLOSE` the code falls through into the second `OPEN`, so a
//!   failed first `OPEN` still attempts the `STATUS='NEW'` open.
//! * The `CLOSE` writes `ISTATUS`, so it overwrites the first `OPEN`'s status
//!   before the second `OPEN` runs. The first status is dead.
//! * `701` has no `GO TO 777`, so a failing `CLOSE` prints *both* messages and
//!   calls `DSMSG`/`MESAGE` twice.
//!
//! The `OPEN`/`CLOSE` statements, `DSMSG` and `MESAGE` are outside this
//! ticket, so they are modelled as the [`DsocffHost`] trait.
//!
//! The Fortran remains the oracle; `parity/golden/dsocff.txt` is captured
//! from `parity/drivers/dsocff.f` built against the pinned baseline.

/// `NBUFF4 = NBUFF * ( MOD(LQRO,100) / 10 )`.
///
/// Fortran `MOD` and integer `/` both truncate toward zero, which is what
/// Rust's `%` and `/` do for `i32`, so the expression is transcribed
/// verbatim.
#[inline]
pub fn nbuff4(nbuff: i32, lqro: i32) -> i32 {
    nbuff * ((lqro % 100) / 10)
}

/// Fortran `Iw` edit descriptor: right-justified in `w` columns, and the
/// whole number when it does not fit.
#[inline]
fn i_fmt(v: i32, w: usize) -> String {
    let s = v.to_string();
    if s.len() >= w {
        s
    } else {
        format!("{}{}", " ".repeat(w - s.len()), s)
    }
}

/// Fortran `Aw` edit descriptor: the first `w` characters, blank padded.
#[inline]
fn a_fmt(s: &str, w: usize) -> String {
    let mut out: String = s.chars().take(w).collect();
    while out.chars().count() < w {
        out.push(' ');
    }
    out
}

/// The `/SYSTEM/`, `/MACHIN/` and `/DSIO/` words `DSOCFF` reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsocffState {
    /// `IWR` from `/SYSTEM/`: the unit the fatal messages are written to.
    pub iwr: i32,
    /// `LQRO` from `/MACHIN/`: the machine word length.
    pub lqro: i32,
    /// `NBUFF` from `/DSIO/`: the buffer length in words.
    pub nbuf: i32,
    /// `ICCERR` from `/DSIO/`: set to `ISTATUS` on either error arm.
    pub iccerr: i32,
}

impl DsocffState {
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

impl Default for DsocffState {
    fn default() -> Self {
        Self::new()
    }
}

/// The five external effects `DSOCFF` performs.
pub trait DsocffHost {
    /// `OPEN ( UNIT=IUNIT, FILE=DSNAME, IOSTAT=ISTATUS, STATUS='UNKNOWN' )`.
    ///
    /// Returns the `IOSTAT` the runtime reported.
    fn open_sequential(&mut self, unit: i32, file: &str) -> i32;
    /// `CLOSE ( UNIT=IUNIT, STATUS='DELETE', IOSTAT=ISTATUS )`.
    ///
    /// Returns the `IOSTAT` the runtime reported.
    fn close_delete(&mut self, unit: i32) -> i32;
    /// `OPEN ( UNIT=IUNIT, FILE=DSNAME, RECL=NBUFF4, STATUS='NEW',
    /// ACCESS='DIRECT', FORM='UNFORMATTED', IOSTAT=ISTATUS )`.
    ///
    /// Returns the `IOSTAT` the runtime reported.
    fn open_direct_new(&mut self, unit: i32, file: &str, recl: i32) -> i32;
    /// `CALL DSMSG ( IMSG )`.
    fn dsmsg(&mut self, imsg: i32);
    /// `CALL MESAGE ( NO, PARM, NAME )`.
    fn mesage(&mut self, no: i32, parm: i32, name: [i32; 2]);
}

/// What `DSOCFF` produced: the `ISTATUS` it returned and the text it wrote to
/// `IWR` (empty on the success arm).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsocffResult {
    /// `ISTATUS`: `0` on success, the runtime `IOSTAT` on failure.
    pub istatus: i32,
    /// The `WRITE ( IWR, 901/902 )` text, or `""` when both opens succeeded.
    pub text: String,
}

/// Port of `SUBROUTINE DSOCFF`.
///
/// The control flow is transcribed statement by statement; see the module
/// docs for why `100` falls through and why `701` falls into `702`.
pub fn dsocff(
    state: &mut DsocffState,
    host: &mut dyn DsocffHost,
    dsname: &str,
    iunit: i32,
) -> DsocffResult {
    let mut text = String::new();

    // OPEN ( ... IOSTAT=ISTATUS, ERR=100 ... )
    //
    // 100 is the very next statement, so this status is overwritten by the
    // CLOSE before anything reads it. The call is still made.
    let _open_status = host.open_sequential(iunit, dsname);

    // 100 CLOSE ( UNIT=IUNIT, STATUS='DELETE', IOSTAT=ISTATUS, ERR=701 )
    let mut istatus = host.close_delete(iunit);

    // IF ( ISTAT .NE. 0 ) GO TO 701
    if istatus != 0 {
        // 701 WRITE ( IWR, 901 ) IUNIT, ISTATUS, DSNAME
        text.push_str(&format!(
            "\n\n FATAL ERROR IN DSOCFF, UNABLE TO CLOSE UNIT={} STATUS={}\n FILE NAME={}\n",
            i_fmt(iunit, 4),
            i_fmt(istatus, 4),
            a_fmt(dsname, 72)
        ));
        // ICCERR = ISTATUS
        state.iccerr = istatus;
        // CALL DSMSG  ( 101 )
        host.dsmsg(101);
        // CALL MESAGE ( -61, 0, 0 )
        host.mesage(-61, 0, [0, 0]);
        // No GO TO 777: control falls through into 702.
    }

    // nbuff4 = nbuff * ( MOD(LQRO,100) / 10 )
    let recl = nbuff4(state.nbuf, state.lqro);

    // OPEN ( ... RECL=NBUFF4, STATUS='NEW', ... IOSTAT=ISTATUS, ERR=702 )
    istatus = host.open_direct_new(iunit, dsname, recl);

    // GO TO 777
    if istatus == 0 {
        return DsocffResult { istatus, text };
    }

    // 702 WRITE ( IWR, 902 ) IUNIT, ISTATUS, DSNAME
    text.push_str(&format!(
        "\n\n FATAL ERROR IN DSOCFF, UNABLE TO OPEN UNIT={} STATUS={}\n FILE NAME={}\n",
        i_fmt(iunit, 4),
        i_fmt(istatus, 4),
        a_fmt(dsname, 72)
    ));
    // ICCERR = ISTATUS
    state.iccerr = istatus;
    // CALL DSMSG  ( 101 )
    host.dsmsg(101);
    // CALL MESAGE ( -61, 0, 0 )
    host.mesage(-61, 0, [0, 0]);

    // 777 RETURN
    DsocffResult { istatus, text }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the `DSMSG` / `MESAGE` calls and answers the `OPEN`/`CLOSE`
    /// statements with the `IOSTAT` the pinned baseline reported for the same
    /// inputs.
    #[derive(Default)]
    struct TraceHost {
        /// `(KND, ARG)` per call; `KND` is 1 for `DSMSG` and 2 for `MESAGE`.
        log: Vec<(i32, i32)>,
        /// When set, the first `OPEN` fails with this `IOSTAT`.
        first_open_istat: Option<i32>,
        /// When set, the `CLOSE` fails with this `IOSTAT`.
        close_istat: Option<i32>,
        /// When set, the second `OPEN` fails with this `IOSTAT`.
        new_open_istat: Option<i32>,
        /// The `(unit, file, recl)` the second `OPEN` was handed.
        opened: Option<(i32, String, i32)>,
    }

    impl DsocffHost for TraceHost {
        fn open_sequential(&mut self, _unit: i32, _file: &str) -> i32 {
            self.first_open_istat.unwrap_or(0)
        }
        fn close_delete(&mut self, _unit: i32) -> i32 {
            self.close_istat.unwrap_or(0)
        }
        fn open_direct_new(&mut self, unit: i32, file: &str, recl: i32) -> i32 {
            self.opened = Some((unit, file.to_string(), recl));
            if let Some(v) = self.new_open_istat {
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

    /// Emits exactly the text `parity/drivers/dsocff.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=3 {
            let mut s = DsocffState::new();
            s.iwr = 6;
            s.lqro = 50;
            s.nbuf = 100;
            let mut host = TraceHost::default();
            let mut dsname = "dsocff_drv.dat".to_string();
            if k == 2 {
                dsname = "/nonexistent-dir-gag50/dsocff.dat".to_string();
                // The first OPEN fails; the CLOSE of the unopened unit
                // reports 0, so control falls through to the second OPEN,
                // which also fails with 2.
                host.first_open_istat = Some(2);
                host.new_open_istat = Some(2);
            }
            if k == 3 {
                s.nbuf = 0;
            }
            let iunit = 50 + k;
            let r = dsocff(&mut s, &mut host, &dsname, iunit);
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
    fn dsocff_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsocff_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsocff.txt");
        assert_eq!(got, want, "DSOCFF output differs from Fortran golden");
    }

    #[test]
    fn nbuff4_truncates_the_integer_division() {
        assert_eq!(nbuff4(100, 50), 500);
        assert_eq!(nbuff4(100, 9), 0);
        assert_eq!(nbuff4(100, 10), 100);
        assert_eq!(nbuff4(0, 50), 0);
    }

    #[test]
    fn dsocff_success_arm_writes_nothing() {
        let mut s = DsocffState::new();
        s.nbuf = 100;
        s.lqro = 50;
        let mut host = TraceHost::default();
        let r = dsocff(&mut s, &mut host, "dsocff_drv.dat", 51);
        assert_eq!(r.istatus, 0);
        assert_eq!(r.text, "");
        assert!(host.log.is_empty());
        assert_eq!(s.iccerr, 0);
        assert_eq!(host.opened, Some((51, "dsocff_drv.dat".to_string(), 500)));
    }

    #[test]
    fn dsocff_failed_first_open_still_attempts_the_new_open() {
        // 100 is a labelled statement, so the CLOSE and the second OPEN both
        // run even when the first OPEN failed.
        let mut s = DsocffState::new();
        s.nbuf = 100;
        s.lqro = 50;
        let mut host = TraceHost::default();
        host.first_open_istat = Some(2);
        let r = dsocff(&mut s, &mut host, "x.dat", 52);
        assert_eq!(host.opened, Some((52, "x.dat".to_string(), 500)));
        // The second OPEN succeeded, so the first failure is never reported.
        assert_eq!(r.istatus, 0);
        assert_eq!(r.text, "");
        assert!(host.log.is_empty());
    }

    #[test]
    fn dsocff_close_failure_prints_both_messages() {
        // 701 has no GO TO 777, so a failing CLOSE falls into 702 and both
        // messages are written and both DSMSG/MESAGE pairs are issued.
        let mut s = DsocffState::new();
        s.nbuf = 100;
        s.lqro = 50;
        let mut host = TraceHost::default();
        host.close_istat = Some(7);
        // NBUFF=0 makes the second OPEN fail too, so 702 is reached.
        s.nbuf = 0;
        let r = dsocff(&mut s, &mut host, "x.dat", 53);
        assert!(r.text.contains("UNABLE TO CLOSE UNIT=  53 STATUS=   7\n"));
        assert!(r.text.contains("UNABLE TO OPEN UNIT=  53 STATUS=5002\n"));
        assert_eq!(host.log, vec![(1, 101), (2, -61), (1, 101), (2, -61)]);
        // ICCERR ends up holding the second arm's status.
        assert_eq!(s.iccerr, 5002);
        assert_eq!(r.istatus, 5002);
    }

    #[test]
    fn dsocff_pads_a_short_name_to_72_columns() {
        let mut s = DsocffState::new();
        s.nbuf = 0;
        let mut host = TraceHost::default();
        let r = dsocff(&mut s, &mut host, "AB", 7);
        let last = r.text.lines().last().unwrap();
        assert_eq!(last, format!(" FILE NAME=AB{}", " ".repeat(70)));
    }
}
