//! Port of `mds/dsgnop.f` — open the dataset the current operation needs.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSGNOP
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         CHARACTER*4     CBUFF( 3 )
//!         EQUIVALENCE     (CBUFF,IBASE)
//!         IDSN    = IFILEX
//!         IF ( IOCODE .GE. 2 ) GO TO 10
//!         IF ( IOCODE .NE. 1 ) GO TO 30
//!         CALL DSRLSE
//!         GO TO 30
//!    10   INEXT   = IAND( MDSFCB( 3, IDSN ), MASKH2 )
//!         IF ( INEXT .EQ. 0 ) GO TO 30
//!         ITEST =  FCB( 6, IDSN )
//!         IF ( NBLOCK .LE. ITEST ) GO TO 30
//!         IDSN    = INEXT
//!         GO TO 10
//!    30   IOP = MOD ( IOCODE,2 )
//!         MDSFCB( 2,IFILEX ) = IDSN
//!         MDSFCB( 1,IDSN )   = IOR( MDSFCB( 1,IDSN ), MASKH2 )
//!    40   CONTINUE
//!         CALL DSOPEN( MDSNAM( IDSN ), IDSN, IOCODE)
//!         RETURN
//!         END
//! ```
//!
//! Three things the port has to preserve exactly:
//!
//! * `IOP = MOD ( IOCODE,2 )` is computed and then never used. `DSOPEN` is
//!   called with `IOCODE`, not `IOP`. The port keeps the dead assignment
//!   visible so the divergence from the obvious reading is documented.
//! * The `CBUFF`/`IBASE` equivalence is declared but never referenced.
//! * `MDSFCB(2,IFILEX)` is written, not `MDSFCB(2,IDSN)`. After a chain walk
//!   those differ, and the golden pins the difference.
//!
//! `DSRLSE` is a real call into [`crate::mis::dsrlse`]; `DSOPEN` is a host
//! call because it is a separate module with its own driver.
//!
//! The Fortran remains the oracle; `parity/golden/dsgnop.txt` is captured
//! from `parity/drivers/dsgnop.f` built against the pinned baseline.

use crate::mis::dsrlse::{dsrlse, DsrlseHost, DsrlseState};

/// The `/DBM/`, `/FCB/` and `/DSIO/` words `DSGNOP` reads and writes.
///
/// The `/DSIO/` and `/GINOX/` words are shared with `DSRLSE`, so they live in
/// a [`DsrlseState`] rather than being duplicated here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsgnopState {
    /// `IFILEX`, `MASKH1`, `MASKH2`, `MDSFCB` and `MDSNAM`.
    pub shared: DsrlseState,
    /// `IOCODE` from `/DBM/`: 0 = read, 1 = release, 2/3 = write.
    pub iocode: i32,
    /// `NBLOCK` from `/DBM/`: the block the current operation is on.
    pub nblock: i32,
    /// `FCB(6,MAXFCB)` from `/FCB/`, 0-based on the dataset number.
    pub fcb6: Vec<i32>,
}

impl DsgnopState {
    /// A zeroed state with the `DSIODD` masks already installed.
    pub fn new() -> Self {
        Self {
            shared: DsrlseState::new(),
            iocode: 0,
            nblock: 0,
            fcb6: vec![0; crate::mis::dsrlse::MAXFCB],
        }
    }

    /// `FCB(6,IDSN)`.
    #[inline]
    pub fn fcb6(&self, idsn: i32) -> i32 {
        self.fcb6[idsn as usize - 1]
    }

    /// `FCB(6,IDSN) = v`.
    #[inline]
    pub fn set_fcb6(&mut self, idsn: i32, v: i32) {
        self.fcb6[idsn as usize - 1] = v;
    }
}

impl Default for DsgnopState {
    fn default() -> Self {
        Self::new()
    }
}

/// Port of `SUBROUTINE DSGNOP`.
///
/// Returns the `IDSN` the routine settled on, which the driver reports.
///
/// # Panics
///
/// Panics if `IFILEX` or a chained dataset number falls outside `1..=NUMFCB`,
/// which in Fortran would be an out-of-bounds reference into `/GINOX/`.
pub fn dsgnop(state: &mut DsgnopState, host: &mut dyn DsrlseHost) -> i32 {
    // IDSN = IFILEX
    let mut idsn = state.shared.ifilex;

    if state.iocode >= 2 {
        // 10 INEXT = IAND( MDSFCB( 3, IDSN ), MASKH2 )
        loop {
            let inext = state.shared.mdsfcb(3, idsn) & state.shared.maskh2;
            // IF ( INEXT .EQ. 0 ) GO TO 30
            if inext == 0 {
                break;
            }
            // ITEST =  FCB( 6, IDSN )
            let itest = state.fcb6(idsn);
            // IF ( NBLOCK .LE. ITEST ) GO TO 30
            if state.nblock <= itest {
                break;
            }
            // IDSN = INEXT
            idsn = inext;
        }
    } else if state.iocode == 1 {
        // CALL DSRLSE
        dsrlse(&mut state.shared, host);
    }
    // (IOCODE .LE. 0 falls straight through to 30.)

    // 30 IOP = MOD ( IOCODE,2 )
    //
    // Computed and then never used: DSOPEN is called with IOCODE below.
    let _iop = state.iocode % 2;

    // MDSFCB( 2,IFILEX ) = IDSN
    let ifilex = state.shared.ifilex;
    state.shared.set_mdsfcb(2, ifilex, idsn);

    // MDSFCB( 1,IDSN ) = IOR( MDSFCB( 1,IDSN ), MASKH2 )
    let flagged = state.shared.mdsfcb(1, idsn) | state.shared.maskh2;
    state.shared.set_mdsfcb(1, idsn, flagged);

    // 40 CONTINUE
    // CALL DSOPEN( MDSNAM( IDSN ), IDSN, IOCODE)
    let name = state.shared.mdsnam[idsn as usize - 1].clone();
    host.dsopen(&name, idsn, state.iocode);

    idsn
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Records the `DSOPEN` / `DSCLOS` calls in order, exactly as the
    /// driver's printing stubs do.
    #[derive(Default)]
    struct TraceHost {
        calls: Vec<String>,
    }

    impl DsrlseHost for TraceHost {
        fn dsopen(&mut self, dsname: &str, iunit: i32, iop: i32) {
            self.calls.push(format!(
                "  DSOPEN UNIT={} IOP={} NAME={}\n",
                format!("{:>3}", iunit),
                iop,
                &dsname[..dsname.len().min(9)]
            ));
        }
        fn dsclos(&mut self, iunit: i32) {
            self.calls
                .push(format!("  DSCLOS UNIT={}\n", format!("{:>3}", iunit)));
        }
    }

    /// The driver's fixed input: a 3 -> 5 -> 0 chain, FCB(6,3)=10,
    /// FCB(6,5)=40, and `DSNAME_nn` names.
    fn base_state() -> DsgnopState {
        let mut s = DsgnopState::new();
        s.shared.maskh1 = -65536;
        s.shared.maskh2 = 65535;
        for i in 1..=crate::mis::dsrlse::NUMFCB as i32 {
            s.shared.mdsnam[i as usize - 1] = format!("DSNAME_{:02}", i);
        }
        s.set_fcb6(3, 10);
        s.set_fcb6(5, 40);
        s
    }

    /// Re-seeds the chain, which `DSRLSE` zeroes as it walks.
    fn seed_chain(s: &mut DsgnopState) {
        s.shared.ifilex = 3;
        s.shared.set_mdsfcb(3, 3, 5);
        s.shared.set_mdsfcb(3, 5, 0);
        s.shared.set_mdsfcb(1, 3, 0);
        s.shared.set_mdsfcb(1, 5, 0);
        s.shared.set_mdsfcb(2, 3, 0);
        s.shared.set_mdsfcb(2, 5, 0);
    }

    /// Emits exactly the text `parity/drivers/dsgnop.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        let mut host = TraceHost::default();
        let mut s = base_state();

        for k in 0..=3 {
            seed_chain(&mut s);
            s.iocode = k;
            s.nblock = 20;
            out.push_str(&format!("CASE {}\n", k));
            dsgnop(&mut s, &mut host);
            out.push_str(&host.calls.concat());
            host.calls.clear();
            out.push_str(&format!(
                "CASE {} MDSFCB2_3={} MDSFCB1_3={} MDSFCB1_5={}\n",
                k,
                format!("{:>3}", s.shared.mdsfcb(2, 3)),
                format!("{:>6}", s.shared.mdsfcb(1, 3)),
                format!("{:>6}", s.shared.mdsfcb(1, 5))
            ));
        }

        // CASE 4: NBLOCK == FCB(6,IFILEX), so the walk stops immediately.
        seed_chain(&mut s);
        s.iocode = 2;
        s.nblock = 10;
        out.push_str("CASE 4\n");
        dsgnop(&mut s, &mut host);
        out.push_str(&host.calls.concat());
        host.calls.clear();
        out.push_str(&format!(
            "CASE 4 MDSFCB2_3={} MDSFCB1_3={} MDSFCB1_5={}\n",
            format!("{:>3}", s.shared.mdsfcb(2, 3)),
            format!("{:>6}", s.shared.mdsfcb(1, 3)),
            format!("{:>6}", s.shared.mdsfcb(1, 5))
        ));
        out
    }

    #[test]
    fn dsgnop_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("dsgnop_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsgnop.txt");
        assert_eq!(got, want, "DSGNOP output differs from Fortran golden");
    }

    #[test]
    fn dsgnop_iocode_zero_skips_release_and_walk() {
        let mut s = base_state();
        seed_chain(&mut s);
        s.iocode = 0;
        s.nblock = 20;
        let mut host = TraceHost::default();
        let idsn = dsgnop(&mut s, &mut host);
        assert_eq!(idsn, 3);
        // No DSRLSE, no walk: exactly one DSOPEN, on IFILEX.
        assert_eq!(host.calls, vec!["  DSOPEN UNIT=  3 IOP=0 NAME=DSNAME_03\n"]);
    }

    #[test]
    fn dsgnop_iocode_one_calls_dsrlse() {
        let mut s = base_state();
        seed_chain(&mut s);
        s.iocode = 1;
        s.nblock = 20;
        let mut host = TraceHost::default();
        let idsn = dsgnop(&mut s, &mut host);
        // DSRLSE walks 3 -> 5, then DSGNOP opens IFILEX itself.
        assert_eq!(
            host.calls,
            vec![
                "  DSOPEN UNIT=  5 IOP=1 NAME=DSNAME_05\n",
                "  DSCLOS UNIT=  5\n",
                "  DSOPEN UNIT=  3 IOP=1 NAME=DSNAME_03\n",
            ]
        );
        assert_eq!(idsn, 3);
    }

    #[test]
    fn dsgnop_walks_the_chain_when_nblock_is_past_the_last_block() {
        let mut s = base_state();
        seed_chain(&mut s);
        s.iocode = 2;
        s.nblock = 20;
        let mut host = TraceHost::default();
        let idsn = dsgnop(&mut s, &mut host);
        assert_eq!(idsn, 5);
        // MDSFCB(2,IFILEX) is written, not MDSFCB(2,IDSN).
        assert_eq!(s.shared.mdsfcb(2, 3), 5);
        assert_eq!(s.shared.mdsfcb(2, 5), 0);
        // MDSFCB(1,IDSN) gets the MASKH2 bit.
        assert_eq!(s.shared.mdsfcb(1, 5), 65535);
        assert_eq!(s.shared.mdsfcb(1, 3), 0);
    }

    #[test]
    fn dsgnop_stops_the_walk_when_nblock_is_not_past_the_last_block() {
        let mut s = base_state();
        seed_chain(&mut s);
        s.iocode = 2;
        s.nblock = 10; // == FCB(6,3)
        let mut host = TraceHost::default();
        let idsn = dsgnop(&mut s, &mut host);
        assert_eq!(idsn, 3);
        assert_eq!(s.shared.mdsfcb(1, 3), 65535);
    }

    #[test]
    fn dsgnop_passes_iocode_not_iop_to_dsopen() {
        // IOP = MOD(IOCODE,2) is dead; DSOPEN sees IOCODE itself.
        for iocode in [0, 1, 2, 3] {
            let mut s = base_state();
            seed_chain(&mut s);
            s.iocode = iocode;
            s.nblock = 20;
            let mut host = TraceHost::default();
            dsgnop(&mut s, &mut host);
            let last = host.calls.last().unwrap();
            assert!(
                last.contains(&format!("IOP={} ", iocode)),
                "IOCODE={} produced {:?}",
                iocode,
                last
            );
        }
    }
}
