//! Port of `mds/dsclos.f` — close a dataset unit and bump the close counter.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSCLOS ( IUNIT )
//!       INCLUDE 'DSIOF.COM'
//!       CLOSE ( IUNIT )
//!       NUMCLS = NUMCLS + 1
//!       RETURN
//!       END
//! ```
//!
//! `CLOSE` is a bare statement with no `IOSTAT` and no `ERR=`, so a failure
//! aborts the run rather than being reported. The port therefore has nothing
//! to return: the host performs the close and the counter is bumped
//! unconditionally, exactly as the Fortran does.
//!
//! The Fortran remains the oracle; `parity/golden/dsclos.txt` is captured
//! from `parity/drivers/dsclos.f` built against the pinned baseline.

/// The `/DBM/` counter `DSCLOS` bumps.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DsclosState {
    /// `NUMCLS` from `/DBM/`: the number of `DSCLOS` calls so far.
    pub numcls: i32,
}

impl DsclosState {
    /// A zeroed state.
    pub fn new() -> Self {
        Self::default()
    }
}

/// The one external effect `DSCLOS` performs.
pub trait DsclosHost {
    /// `CLOSE ( IUNIT )`.
    fn close(&mut self, unit: i32);
}

/// Port of `SUBROUTINE DSCLOS`.
///
/// ```text
/// CLOSE ( IUNIT )
/// NUMCLS = NUMCLS + 1
/// ```
pub fn dsclos(state: &mut DsclosState, host: &mut dyn DsclosHost, iunit: i32) {
    // CLOSE ( IUNIT )
    host.close(iunit);
    // NUMCLS = NUMCLS + 1
    state.numcls += 1;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the units `DSCLOS` closed.
    #[derive(Default)]
    struct TraceHost {
        closed: Vec<i32>,
    }

    impl DsclosHost for TraceHost {
        fn close(&mut self, unit: i32) {
            self.closed.push(unit);
        }
    }

    /// Emits exactly the text `parity/drivers/dsclos.f` writes.
    fn driver_output() -> String {
        let mut s = DsclosState::new();
        let mut host = TraceHost::default();
        let mut out = String::new();
        // The driver opens units 61 and 62, then closes 61, 62, 63 and 61
        // again. Every unit ends up disconnected, so OPENED is always F.
        for (k, unit) in [(1, 61), (2, 62), (3, 63), (4, 61)] {
            dsclos(&mut s, &mut host, unit);
            out.push_str(&format!(
                "CASE {} UNIT={} NUMCLS={} OPENED=F\n",
                k,
                format!("{:>3}", unit),
                format!("{:>2}", s.numcls)
            ));
        }
        out
    }

    #[test]
    fn dsclos_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsclos_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsclos.txt");
        assert_eq!(got, want, "DSCLOS output differs from Fortran golden");
    }

    #[test]
    fn dsclos_bumps_the_counter_every_call() {
        let mut s = DsclosState::new();
        let mut host = TraceHost::default();
        assert_eq!(s.numcls, 0);
        dsclos(&mut s, &mut host, 61);
        assert_eq!(s.numcls, 1);
        // A second close of the same unit still bumps the counter.
        dsclos(&mut s, &mut host, 61);
        assert_eq!(s.numcls, 2);
        assert_eq!(host.closed, vec![61, 61]);
    }

    #[test]
    fn dsclos_closes_the_unit_it_was_given() {
        let mut s = DsclosState::new();
        let mut host = TraceHost::default();
        dsclos(&mut s, &mut host, 7);
        assert_eq!(host.closed, vec![7]);
    }
}
