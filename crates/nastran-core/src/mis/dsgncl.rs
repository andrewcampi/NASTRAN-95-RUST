//! Port of `mds/dsgncl.f` — close the dataset named by `MDSFCB(2,IFILEX)` and
//! clear its open bit.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE DSGNCL
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!         IDSN =  MDSFCB( 2, IFILEX )
//!         CALL DSCLOS( IDSN )
//!         MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
//!         RETURN
//!         END
//! ```
//!
//! `MDSFCB` is `INTEGER MDSFCB(3,NUMFCB)` from `/GINOX/`, so `MDSFCB(1,IDSN)`
//! is the flag word and `MDSFCB(2,IDSN)` is the unit number. `MASKH1` clears
//! the low bit, which is the "dataset is open" bit `MASKH2` sets.
//!
//! `DSGNCL` calls `DSCLOS`, so the port calls [`crate::mis::dsclos::dsclos`]
//! rather than re-implementing the close. That keeps the `NUMCLS` bump in one
//! place.
//!
//! The Fortran remains the oracle; `parity/golden/dsgncl.txt` is captured
//! from `parity/drivers/dsgncl.f` built against the pinned baseline.

use crate::mis::dsclos::{dsclos, DsclosHost, DsclosState};

/// `NUMFCB` from `/GINOX/`: the number of dataset control blocks.
pub const NUMFCB: usize = 89;

/// The `/GINOX/` and `/DSIO/` words `DSGNCL` reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsgnclState {
    /// `IFILEX` from `/DBM/`: the dataset the current operation is on.
    pub ifilex: i32,
    /// `MDSFCB(3,NUMFCB)` from `/GINOX/`, 1-based on the dataset number.
    /// `mdsfcb[idsn][0]` is `MDSFCB(1,IDSN)`.
    pub mdsfcb: Vec<[i32; 3]>,
    /// `MASKH1` from `/DSIO/`: clears the low bit.
    pub maskh1: i32,
}

impl DsgnclState {
    /// A state with `NUMFCB + 1` zeroed control blocks (index 0 unused).
    pub fn new() -> Self {
        Self {
            ifilex: 0,
            mdsfcb: vec![[0; 3]; NUMFCB + 1],
            maskh1: 0,
        }
    }

    /// `MDSFCB(1,IDSN)`.
    #[inline]
    pub fn fcb1(&self, idsn: i32) -> i32 {
        self.mdsfcb[idsn as usize][0]
    }

    /// `MDSFCB(2,IDSN)`.
    #[inline]
    pub fn fcb2(&self, idsn: i32) -> i32 {
        self.mdsfcb[idsn as usize][1]
    }

    /// `MDSFCB(3,IDSN)`.
    #[inline]
    pub fn fcb3(&self, idsn: i32) -> i32 {
        self.mdsfcb[idsn as usize][2]
    }

    /// `MDSFCB(1,IDSN) = v`.
    #[inline]
    pub fn set_fcb1(&mut self, idsn: i32, v: i32) {
        self.mdsfcb[idsn as usize][0] = v;
    }

    /// `MDSFCB(2,IDSN) = v`.
    #[inline]
    pub fn set_fcb2(&mut self, idsn: i32, v: i32) {
        self.mdsfcb[idsn as usize][1] = v;
    }

    /// `MDSFCB(3,IDSN) = v`.
    #[inline]
    pub fn set_fcb3(&mut self, idsn: i32, v: i32) {
        self.mdsfcb[idsn as usize][2] = v;
    }
}

impl Default for DsgnclState {
    fn default() -> Self {
        Self::new()
    }
}

/// Port of `SUBROUTINE DSGNCL`.
///
/// ```text
/// IDSN =  MDSFCB( 2, IFILEX )
/// CALL DSCLOS( IDSN )
/// MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
/// ```
///
/// Returns the `IDSN` the routine resolved, which the driver reports.
pub fn dsgncl(
    state: &mut DsgnclState,
    dsclos_state: &mut DsclosState,
    host: &mut dyn DsclosHost,
) -> i32 {
    // IDSN =  MDSFCB( 2, IFILEX )
    let idsn = state.fcb2(state.ifilex);

    // CALL DSCLOS( IDSN )
    dsclos(dsclos_state, host, idsn);

    // MDSFCB( 1,IDSN ) = IAND( MDSFCB( 1,IDSN ), MASKH1 )
    let v = state.fcb1(idsn) & state.maskh1;
    state.set_fcb1(idsn, v);

    idsn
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

    /// Emits exactly the text `parity/drivers/dsgncl.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        let mut dsclos_state = DsclosState::new();
        let mut host = TraceHost::default();
        for k in 1..=2 {
            let mut s = DsgnclState::new();
            s.ifilex = 3;
            s.maskh1 = -2;
            let idsn = 70 + k;
            s.set_fcb2(3, idsn);
            // Both low bits set, so the IAND with MASKH1 is observable.
            s.set_fcb1(idsn, 3);
            let got = dsgncl(&mut s, &mut dsclos_state, &mut host);
            assert_eq!(got, idsn);
            out.push_str(&format!(
                "CASE {} IDSN={} MDSFCB1={} NUMCLS={} OPENED=F\n",
                k,
                format!("{:>3}", idsn),
                format!("{:>3}", s.fcb1(idsn)),
                format!("{:>2}", dsclos_state.numcls)
            ));
        }
        out
    }

    #[test]
    fn dsgncl_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsgncl_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsgncl.txt");
        assert_eq!(got, want, "DSGNCL output differs from Fortran golden");
    }

    #[test]
    fn dsgncl_clears_only_the_low_bit() {
        let mut s = DsgnclState::new();
        s.ifilex = 3;
        s.maskh1 = -2;
        s.set_fcb2(3, 71);
        s.set_fcb1(71, 0b1111);
        let mut dsclos_state = DsclosState::new();
        let mut host = TraceHost::default();
        dsgncl(&mut s, &mut dsclos_state, &mut host);
        assert_eq!(s.fcb1(71), 0b1110);
        assert_eq!(host.closed, vec![71]);
        assert_eq!(dsclos_state.numcls, 1);
    }

    #[test]
    fn dsgncl_reads_the_unit_from_mdsfcb2_of_ifilex() {
        let mut s = DsgnclState::new();
        s.ifilex = 5;
        s.maskh1 = -2;
        s.set_fcb2(5, 12);
        s.set_fcb2(3, 88);
        s.set_fcb1(12, 1);
        let mut dsclos_state = DsclosState::new();
        let mut host = TraceHost::default();
        let idsn = dsgncl(&mut s, &mut dsclos_state, &mut host);
        assert_eq!(idsn, 12);
        assert_eq!(host.closed, vec![12]);
        // The unrelated block is untouched.
        assert_eq!(s.fcb1(88), 0);
    }
}
