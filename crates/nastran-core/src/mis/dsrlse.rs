//! Port of `mds/dsrlse.f` — release every dataset chained off `IFILEX`.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE DSRLSE
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!       INEXT  = IFILEX
//!  10   NEXDSN = IAND( MDSFCB( 3,INEXT ), MASKH2 )
//!       IF ( NEXDSN .EQ. 0 ) GO TO 20
//!       MDSFCB( 1, INEXT ) = IAND( MDSFCB( 1,INEXT ), MASKH1 )
//!       MDSFCB( 2, INEXT ) = 0
//!       MDSFCB( 3, INEXT ) = 0
//!       CALL DSOPEN ( MDSNAM(NEXDSN), NEXDSN, 1 )
//!       CALL DSCLOS ( NEXDSN )
//!       INEXT  = NEXDSN
//!       GO TO 10
//!  20   RETURN
//!       END
//! ```
//!
//! `MDSFCB(3,I)` packs the next dataset of the chain in its low half
//! (`MASKH2`) and the parent in its high half (`MASKH1`). `DSRLSE` walks the
//! low half from `IFILEX`, and for every dataset it finds it clears the
//! parent link, zeroes the dataset's `MDSFCB(2)`/`MDSFCB(3)` words, and
//! re-opens then closes the dataset with `IOP = 1` (the `DSOCFF` arm of
//! `DSOPEN`).
//!
//! Two details are load-bearing:
//!
//! * `MDSFCB(3,INEXT)` is zeroed *before* `INEXT = NEXDSN`, so the walk
//!   continues from the saved `NEXDSN`, not from the word it just cleared.
//! * `MDSFCB(1,INEXT)` is masked with `MASKH1`, which keeps the high half and
//!   drops the low half — the opposite of the `MASKH2` used to read the
//!   chain.
//!
//! `DSOPEN` and `DSCLOS` are separate modules and are not part of this
//! ticket, so they are modelled as the [`DsrlseHost`] trait.
//!
//! The Fortran remains the oracle; `parity/golden/dsrlse.txt` is captured
//! from `parity/drivers/dsrlse.f` built against the pinned baseline.

/// `NUMFCB` from `GINOX.COM`: the number of `MDSFCB` columns.
pub const NUMFCB: usize = 89;

/// `MAXFCB` from `DSIOF.COM`: the number of `MDSNAM` entries.
pub const MAXFCB: usize = 89;

/// First dimension of `MDSFCB(3,NUMFCB)` from `GINOX.COM`.
pub const MDSFCB_ROWS: usize = 3;

/// 0-based index of `MDSFCB(i,j)` in a column-major `3 x NUMFCB` image.
#[inline]
pub fn mdsfcb_word(i: i32, j: i32) -> usize {
    (j as usize - 1) * MDSFCB_ROWS + (i as usize - 1)
}

/// The `/DSIO/` and `/GINOX/` words `DSRLSE` reads and writes, plus the
/// `MDSNAM` name table.
///
/// Field names are the Fortran `COMMON` variable names, lowercased.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DsrlseState {
    /// `IFILEX` from `/DBM/`: the dataset the walk starts from.
    pub ifilex: i32,
    /// `MASKH1` from `/DSIO/`: the high-half mask (`'FFFF0000'X`).
    pub maskh1: i32,
    /// `MASKH2` from `/DSIO/`: the low-half mask (`'0000FFFF'X`).
    pub maskh2: i32,
    /// `MDSFCB(3,NUMFCB)` from `/GINOX/`, column-major.
    pub mdsfcb: Vec<i32>,
    /// `MDSNAM(MAXFCB)` from `/DSNAME/`, one 80-character name per dataset.
    pub mdsnam: Vec<String>,
}

impl DsrlseState {
    /// A zeroed state with the `DSIODD` masks already installed.
    pub fn new() -> Self {
        Self {
            ifilex: 0,
            maskh1: 0xFFFF_0000u32 as i32,
            maskh2: 0x0000_FFFF,
            mdsfcb: vec![0; MDSFCB_ROWS * NUMFCB],
            mdsnam: vec![String::new(); MAXFCB],
        }
    }

    /// 1-based `MDSFCB(i,j)` read.
    pub fn mdsfcb(&self, i: i32, j: i32) -> i32 {
        self.mdsfcb[mdsfcb_word(i, j)]
    }

    /// 1-based `MDSFCB(i,j)` write.
    pub fn set_mdsfcb(&mut self, i: i32, j: i32, v: i32) {
        self.mdsfcb[mdsfcb_word(i, j)] = v;
    }
}

impl Default for DsrlseState {
    fn default() -> Self {
        Self::new()
    }
}

/// The two external entry points `DSRLSE` calls.
///
/// Each is a separate module and is *not* part of this ticket, so the port
/// takes them as a caller-supplied host.
pub trait DsrlseHost {
    /// `CALL DSOPEN ( DSNAME, IUNIT, IOP )`.
    fn dsopen(&mut self, dsname: &str, iunit: i32, iop: i32);
    /// `CALL DSCLOS ( IUNIT )`.
    fn dsclos(&mut self, iunit: i32);
}

/// Port of `SUBROUTINE DSRLSE`.
///
/// ```text
/// INEXT  = IFILEX
/// 10 NEXDSN = IAND( MDSFCB( 3,INEXT ), MASKH2 )
/// IF ( NEXDSN .EQ. 0 ) GO TO 20
/// MDSFCB( 1, INEXT ) = IAND( MDSFCB( 1,INEXT ), MASKH1 )
/// MDSFCB( 2, INEXT ) = 0
/// MDSFCB( 3, INEXT ) = 0
/// CALL DSOPEN ( MDSNAM(NEXDSN), NEXDSN, 1 )
/// CALL DSCLOS ( NEXDSN )
/// INEXT  = NEXDSN
/// GO TO 10
/// 20 RETURN
/// ```
///
/// The `GO TO 10` is modelled as a loop. `IFILEX` is never written, so the
/// caller's value survives the call.
///
/// # Panics
///
/// Panics if `IFILEX` or a chained dataset number falls outside
/// `1..=NUMFCB`, which in Fortran would be an out-of-bounds reference into
/// the `/GINOX/` common block.
pub fn dsrlse(state: &mut DsrlseState, host: &mut dyn DsrlseHost) {
    // INEXT = IFILEX
    let mut inext = state.ifilex;

    loop {
        // 10 NEXDSN = IAND( MDSFCB( 3,INEXT ), MASKH2 )
        let nexdsn = state.mdsfcb(3, inext) & state.maskh2;

        // IF ( NEXDSN .EQ. 0 ) GO TO 20
        if nexdsn == 0 {
            return;
        }

        // MDSFCB( 1, INEXT ) = IAND( MDSFCB( 1,INEXT ), MASKH1 )
        let cleared = state.mdsfcb(1, inext) & state.maskh1;
        state.set_mdsfcb(1, inext, cleared);
        // MDSFCB( 2, INEXT ) = 0
        state.set_mdsfcb(2, inext, 0);
        // MDSFCB( 3, INEXT ) = 0
        state.set_mdsfcb(3, inext, 0);

        // CALL DSOPEN ( MDSNAM(NEXDSN), NEXDSN, 1 )
        let name = state.mdsnam[nexdsn as usize - 1].clone();
        host.dsopen(&name, nexdsn, 1);
        // CALL DSCLOS ( NEXDSN )
        host.dsclos(nexdsn);

        // INEXT = NEXDSN
        inext = nexdsn;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fortran `Iw` edit descriptor: right-justified in `w` columns, and the
    /// whole number when it does not fit.
    fn i_fmt(v: i32, w: usize) -> String {
        let s = v.to_string();
        if s.len() >= w {
            s
        } else {
            format!("{}{}", " ".repeat(w - s.len()), s)
        }
    }

    /// Fortran `A4`: the first four characters, blank padded.
    fn a4(s: &str) -> String {
        let mut out: String = s.chars().take(4).collect();
        while out.chars().count() < 4 {
            out.push(' ');
        }
        out
    }

    /// Records the `DSOPEN` / `DSCLOS` calls in order, exactly as the
    /// driver's stubs do.
    #[derive(Default)]
    struct TraceHost {
        /// `(KND, UNIT, IOP, NAME)` per call; `KND` is 1 for `DSOPEN` and 2
        /// for `DSCLOS`.
        log: Vec<(i32, i32, i32, String)>,
    }

    impl DsrlseHost for TraceHost {
        fn dsopen(&mut self, dsname: &str, iunit: i32, iop: i32) {
            self.log.push((1, iunit, iop, a4(dsname)));
        }
        fn dsclos(&mut self, iunit: i32) {
            self.log.push((2, iunit, 0, "    ".to_string()));
        }
    }

    /// The `MDSFCB` / `MDSNAM` seed used by `parity/drivers/dsrlse.f`.
    fn seed() -> DsrlseState {
        let mut s = DsrlseState::new();
        // CASE 1: 1 -> 2 -> 3 -> end
        s.set_mdsfcb(1, 1, 0x1111_0000u32 as i32);
        s.set_mdsfcb(2, 1, 101);
        s.set_mdsfcb(3, 1, 0xAAAA_0002u32 as i32);
        s.set_mdsfcb(1, 2, 0x2222_0000u32 as i32);
        s.set_mdsfcb(2, 2, 202);
        s.set_mdsfcb(3, 2, 0xBBBB_0003u32 as i32);
        s.set_mdsfcb(1, 3, 0x3333_0000u32 as i32);
        s.set_mdsfcb(2, 3, 303);
        s.set_mdsfcb(3, 3, 0xCCCC_0000u32 as i32);
        // CASE 2: 4 -> end
        s.set_mdsfcb(1, 4, 0x4444_0000u32 as i32);
        s.set_mdsfcb(2, 4, 404);
        s.set_mdsfcb(3, 4, 0xDDDD_0000u32 as i32);
        // CASE 3: 5 -> 6 -> end
        s.set_mdsfcb(1, 5, 0x5555_0000u32 as i32);
        s.set_mdsfcb(2, 5, 505);
        s.set_mdsfcb(3, 5, 0xEEEE_0006u32 as i32);
        s.set_mdsfcb(1, 6, 0x6666_0000u32 as i32);
        s.set_mdsfcb(2, 6, 606);
        s.set_mdsfcb(3, 6, 0xFFFF_0000u32 as i32);
        s.mdsnam[1] = "DATASET-TWO".to_string();
        s.mdsnam[2] = "DATASET-THREE".to_string();
        s.mdsnam[5] = "DATASET-SIX".to_string();
        s
    }

    /// Emits exactly the text `parity/drivers/dsrlse.f` writes.
    fn driver_output() -> String {
        let mut s = seed();
        let mut out = String::new();
        for k in 1..=3 {
            let mut host = TraceHost::default();
            s.ifilex = match k {
                1 => 1,
                2 => 4,
                _ => 5,
            };
            dsrlse(&mut s, &mut host);
            out.push_str(&format!(
                "CASE {} IFILEX={} NTRACE={}\n",
                k,
                i_fmt(s.ifilex, 3),
                i_fmt(host.log.len() as i32, 2)
            ));
            for (n, (knd, unit, iop, name)) in host.log.iter().enumerate() {
                out.push_str(&format!(
                    "  TRACE {} KND={} UNIT={} IOP={} NAME={}\n",
                    n + 1,
                    knd,
                    i_fmt(*unit, 3),
                    i_fmt(*iop, 3),
                    name
                ));
            }
            for j in 1..=6 {
                out.push_str(&format!(
                    "  FCB {} {} {}\n",
                    i_fmt(s.mdsfcb(1, j), 12),
                    i_fmt(s.mdsfcb(2, j), 6),
                    i_fmt(s.mdsfcb(3, j), 12)
                ));
            }
        }
        out
    }

    #[test]
    fn dsrlse_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsrlse_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/dsrlse.txt");
        assert_eq!(got, want, "DSRLSE output differs from Fortran golden");
    }

    #[test]
    fn dsrlse_walks_the_low_half_of_mdsfcb_three() {
        // 1 -> 2 -> 3 -> end releases datasets 2 and 3, in that order.
        let mut s = seed();
        s.ifilex = 1;
        let mut host = TraceHost::default();
        dsrlse(&mut s, &mut host);
        let units: Vec<i32> = host.log.iter().map(|c| c.1).collect();
        assert_eq!(units, vec![2, 2, 3, 3]);
        // Every DSOPEN uses IOP = 1, the DSOCFF arm.
        assert!(host.log.iter().filter(|c| c.0 == 1).all(|c| c.2 == 1));
    }

    #[test]
    fn dsrlse_clears_the_parent_link_with_maskh1() {
        // MDSFCB(1,1) keeps its high half and loses its low half.
        let mut s = seed();
        s.set_mdsfcb(1, 1, 0x1111_2222);
        s.ifilex = 1;
        dsrlse(&mut s, &mut TraceHost::default());
        assert_eq!(s.mdsfcb(1, 1), 0x1111_0000u32 as i32);
        // MDSFCB(2) and MDSFCB(3) of every released dataset are zeroed.
        assert_eq!(s.mdsfcb(2, 1), 0);
        assert_eq!(s.mdsfcb(3, 1), 0);
        assert_eq!(s.mdsfcb(2, 2), 0);
        assert_eq!(s.mdsfcb(3, 2), 0);
        // The terminal dataset of the chain is never touched.
        assert_eq!(s.mdsfcb(2, 3), 303);
        assert_eq!(s.mdsfcb(3, 3), 0xCCCC_0000u32 as i32);
    }

    #[test]
    fn dsrlse_does_nothing_when_the_chain_is_empty() {
        let mut s = seed();
        s.ifilex = 4;
        let before = s.clone();
        let mut host = TraceHost::default();
        dsrlse(&mut s, &mut host);
        assert!(host.log.is_empty());
        assert_eq!(s, before);
    }
}
