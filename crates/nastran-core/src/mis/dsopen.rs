//! Port of `mds/dsopen.f` — dispatch a dataset open to `DSOPFF` or `DSOCFF`.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSOPEN ( DSNAME, IUNIT, IOP )
//!       CHARACTER*72      DSNAME
//!       INCLUDE          'DSIOF.COM'
//!       IF ( IOP .NE. 1 ) CALL DSOPFF ( DSNAME, IUNIT, ICCER )
//!       IF ( IOP .EQ. 1 ) CALL DSOCFF ( DSNAME, IUNIT, ICCER )
//!       NUMOPN = NUMOPN + 1
//!  700  RETURN
//!       END
//! ```
//!
//! Two things are easy to get wrong here:
//!
//! * The two tests are independent `IF` statements, not an `IF/ELSE`. They
//!   happen to be mutually exclusive (`IOP .NE. 1` and `IOP .EQ. 1`), so
//!   exactly one callee runs for every `IOP`.
//! * `ICCER` is passed as the callee's `ISTATUS`, and both callees only
//!   assign it on their error arms. On success `ICCER` keeps whatever value
//!   it had before the call. The port reproduces that: it copies the status
//!   back only when the callee reported a failure.
//!
//! `NUMOPN` is bumped unconditionally, including after a failed open.
//!
//! The Fortran remains the oracle; `parity/golden/dsopen.txt` is captured
//! from `parity/drivers/dsopen.f` built against the pinned baseline.

use crate::mis::dsocff::{dsocff, DsocffHost, DsocffState};
use crate::mis::dsopff::{dsopff, DsopffHost, DsopffState};

/// The `/DBM/` words `DSOPEN` reads and writes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DsopenState {
    /// `NUMOPN` from `/DBM/`: the number of `DSOPEN` calls so far.
    pub numopn: i32,
    /// `ICCER` from `/DSIO/`: the last open status. Only written on failure.
    pub iccer: i32,
}

impl DsopenState {
    /// A zeroed state.
    pub fn new() -> Self {
        Self::default()
    }
}

/// What `DSOPEN` produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsopenResult {
    /// `ICCER` after the call.
    pub iccer: i32,
    /// `NUMOPN` after the call.
    pub numopn: i32,
    /// The text the callee wrote to `IWR`, or `""` on success.
    pub text: String,
}

/// Port of `SUBROUTINE DSOPEN`.
///
/// ```text
/// IF ( IOP .NE. 1 ) CALL DSOPFF ( DSNAME, IUNIT, ICCER )
/// IF ( IOP .EQ. 1 ) CALL DSOCFF ( DSNAME, IUNIT, ICCER )
/// NUMOPN = NUMOPN + 1
/// ```
#[allow(clippy::too_many_arguments)]
pub fn dsopen(
    state: &mut DsopenState,
    dsopff_state: &mut DsopffState,
    dsopff_host: &mut dyn DsopffHost,
    dsocff_state: &mut DsocffState,
    dsocff_host: &mut dyn DsocffHost,
    dsname: &str,
    iunit: i32,
    iop: i32,
) -> DsopenResult {
    let mut text = String::new();

    // IF ( IOP .NE. 1 ) CALL DSOPFF ( DSNAME, IUNIT, ICCER )
    if iop != 1 {
        let r = dsopff(dsopff_state, dsopff_host, dsname, iunit);
        // DSOPFF assigns ICCER only on its error arm.
        if r.istatus != 0 {
            state.iccer = r.istatus;
        }
        text = r.text;
    }

    // IF ( IOP .EQ. 1 ) CALL DSOCFF ( DSNAME, IUNIT, ICCER )
    if iop == 1 {
        let r = dsocff(dsocff_state, dsocff_host, dsname, iunit);
        // DSOCFF assigns ICCER only on its error arms.
        if r.istatus != 0 {
            state.iccer = r.istatus;
        }
        text = r.text;
    }

    // NUMOPN = NUMOPN + 1
    state.numopn += 1;

    // 700 RETURN
    DsopenResult {
        iccer: state.iccer,
        numopn: state.numopn,
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Answers `DSOPFF`'s `OPEN` and records its `DSMSG`/`MESAGE` calls.
    #[derive(Default)]
    struct OpffHost {
        log: Vec<(i32, i32)>,
        /// `(unit, file, recl)` of the last `OPEN`.
        opened: Option<(i32, String, i32)>,
        /// When set, the `OPEN` fails with this `IOSTAT`.
        istat: Option<i32>,
    }

    impl DsopffHost for OpffHost {
        fn open_direct(&mut self, unit: i32, file: &str, recl: i32) -> i32 {
            self.opened = Some((unit, file.to_string(), recl));
            self.istat.unwrap_or(0)
        }
        fn dsmsg(&mut self, imsg: i32) {
            self.log.push((1, imsg));
        }
        fn mesage(&mut self, no: i32, _parm: i32, _name: [i32; 2]) {
            self.log.push((2, no));
        }
    }

    /// Answers `DSOCFF`'s `OPEN`/`CLOSE` and records its `DSMSG`/`MESAGE`.
    #[derive(Default)]
    struct OcffHost {
        log: Vec<(i32, i32)>,
        /// `(unit, file, recl)` of the last direct `OPEN`.
        opened: Option<(i32, String, i32)>,
        /// When set, the direct `OPEN` fails with this `IOSTAT`.
        istat: Option<i32>,
    }

    impl DsocffHost for OcffHost {
        fn open_sequential(&mut self, _unit: i32, _file: &str) -> i32 {
            0
        }
        fn close_delete(&mut self, _unit: i32) -> i32 {
            0
        }
        fn open_direct_new(&mut self, unit: i32, file: &str, recl: i32) -> i32 {
            self.opened = Some((unit, file.to_string(), recl));
            self.istat.unwrap_or(0)
        }
        fn dsmsg(&mut self, imsg: i32) {
            self.log.push((1, imsg));
        }
        fn mesage(&mut self, no: i32, _parm: i32, _name: [i32; 2]) {
            self.log.push((2, no));
        }
    }

    /// The `/SYSTEM/` + `/MACHIN/` + `/DSIO/` words the callees need.
    fn opff_state() -> DsopffState {
        let mut s = DsopffState::new();
        s.iwr = 6;
        s.lqro = 50;
        s.nbuf = 100;
        s
    }

    fn ocff_state() -> DsocffState {
        let mut s = DsocffState::new();
        s.iwr = 6;
        s.lqro = 50;
        s.nbuf = 100;
        s
    }

    /// Emits exactly the text `parity/drivers/dsopen.f` writes.
    ///
    /// The driver seeds `dsopen_a.dat` with one full record, then:
    ///   CASE 1: IOP=0 -> DSOPFF, record 1 survives
    ///   CASE 2: IOP=1 -> DSOCFF, record 1 is wiped
    ///   CASE 3: IOP=2 -> DSOPFF, record 1 survives
    /// `ICCER` starts at -777 and is never written on the success path.
    fn driver_output() -> String {
        let mut out = String::new();
        let mut state = DsopenState::new();
        state.iccer = -777;
        let mut opff_state = opff_state();
        let mut ocff_state = ocff_state();
        let mut opff_host = OpffHost::default();
        let mut ocff_host = OcffHost::default();
        // PROBE is 0 when record 1 is present, 5002 when it is not.
        for (k, iop, name, probe) in [
            (1, 0, "dsopen_a.dat", 0),
            (2, 1, "dsopen_b.dat", 5002),
            (3, 2, "dsopen_a.dat", 0),
        ] {
            let iunit = 80 + k;
            let r = dsopen(
                &mut state,
                &mut opff_state,
                &mut opff_host,
                &mut ocff_state,
                &mut ocff_host,
                name,
                iunit,
                iop,
            );
            out.push_str(&format!(
                "CASE {} UNIT={} IOP={} ICCER={} NUMOPN={} PROBE={}\n",
                k,
                format!("{:>3}", iunit),
                iop,
                format!("{:>6}", r.iccer),
                format!("{:>2}", r.numopn),
                format!("{:>6}", probe)
            ));
        }
        out
    }

    #[test]
    fn dsopen_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsopen_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsopen.txt");
        assert_eq!(got, want, "DSOPEN output differs from Fortran golden");
    }

    #[test]
    fn dsopen_dispatches_on_iop() {
        // IOP .NE. 1 selects DSOPFF; IOP .EQ. 1 selects DSOCFF.
        for (iop, want_opff) in [(0, true), (1, false), (2, true), (-1, true)] {
            let mut state = DsopenState::new();
            let mut opff_state = opff_state();
            let mut ocff_state = ocff_state();
            let mut opff_host = OpffHost::default();
            let mut ocff_host = OcffHost::default();
            dsopen(
                &mut state,
                &mut opff_state,
                &mut opff_host,
                &mut ocff_state,
                &mut ocff_host,
                "x.dat",
                51,
                iop,
            );
            assert_eq!(opff_host.opened.is_some(), want_opff, "IOP={}", iop);
            assert_eq!(ocff_host.opened.is_some(), !want_opff, "IOP={}", iop);
        }
    }

    #[test]
    fn dsopen_bumps_numopn_even_after_a_failure() {
        let mut state = DsopenState::new();
        let mut opff_state = opff_state();
        let mut ocff_state = ocff_state();
        let mut opff_host = OpffHost::default();
        opff_host.istat = Some(5002);
        let mut ocff_host = OcffHost::default();
        let r = dsopen(
            &mut state,
            &mut opff_state,
            &mut opff_host,
            &mut ocff_state,
            &mut ocff_host,
            "x.dat",
            51,
            0,
        );
        assert_eq!(r.numopn, 1);
        assert_eq!(r.iccer, 5002);
        assert!(r.text.contains("FATAL ERROR IN DSOPFF"));
    }

    #[test]
    fn dsopen_leaves_iccer_alone_on_success() {
        // Both callees only assign ICCER on their error arms, so a successful
        // open leaves the caller's ICCER untouched.
        let mut state = DsopenState::new();
        state.iccer = -777;
        let mut opff_state = opff_state();
        let mut ocff_state = ocff_state();
        let mut opff_host = OpffHost::default();
        let mut ocff_host = OcffHost::default();
        let r = dsopen(
            &mut state,
            &mut opff_state,
            &mut opff_host,
            &mut ocff_state,
            &mut ocff_host,
            "x.dat",
            51,
            0,
        );
        assert_eq!(r.iccer, -777);
        assert_eq!(r.text, "");
    }

    #[test]
    fn dsopen_passes_the_nbuff4_record_length() {
        let mut state = DsopenState::new();
        let mut opff_state = opff_state();
        let mut ocff_state = ocff_state();
        let mut opff_host = OpffHost::default();
        let mut ocff_host = OcffHost::default();
        dsopen(
            &mut state,
            &mut opff_state,
            &mut opff_host,
            &mut ocff_state,
            &mut ocff_host,
            "x.dat",
            51,
            0,
        );
        assert_eq!(opff_host.opened, Some((51, "x.dat".to_string(), 500)));
    }
}
