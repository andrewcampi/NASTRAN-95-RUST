//! Port of `mds/dsxfsz.f` — accumulate data base I/O usage statistics.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DSXFSZ
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'GINOX.COM'
//!       COMMON / XFIST / LFIST, NFIST, IFIST( 100 )
//!       COMMON / XFIAT / IFIAT( 643 )
//!       COMMON / ZZZZZZ/ MEM(2)
//!         IDSN   = IFILEX
//!         NUN    = 0
//!         ITOTAL = 0
//! 10      LASBLK = FCB( 6,IDSN )
//!         IFRBLK = FCB( 5,IDSN )
//!         NUMBLK = LASBLK - IFRBLK + 1
//!         IF ( IDSN .EQ. IFILEX ) GO TO 20
//!         NUN    = NUN + 1
//!         ITOTAL = ITOTAL + NUMBLK
//!         GO TO 40
//! 20      IPBLKS = NUMBLK
//!         IF ( FCB( 10, IFILEX ) .EQ. 0 ) GO TO 40
//!         INDEX  = FCB( 10, IFILEX )
//!         LBLOCK = MEM( INDEX+3 )
//!         IPBLKS = IPBLKS + LBLOCK
//! 40      IDSN   = IAND( MDSFCB( 3,IDSN ), MASKH2 )
//!         IF ( IDSN .NE. 0 ) GO TO 10
//!         LIM    = 2 * NFIST
//!         DO 50 I = 1,LIM,2
//!         IF ( NAME .NE. IFIST( I ) ) GO TO 50
//!         IF ( IFIST( I+1 ) .LE. 0 ) GO TO 70
//!         INDX   = IFIST( I+1 )
//!         IFIAT( INDX+7 ) = IPBLKS * 2**16 + NUN * 2**8
//!         IFIAT( INDX+8 ) = ITOTAL * 2**16
//!         GO TO 70
//! 50      CONTINUE
//! 70      CONTINUE
//!         MAXUSM = 0
//!         MAXUSD = 0
//!         DO 100 I = 1, 80
//!         IF ( I .EQ. 7 ) GO TO 100
//!         ITOTL1 = 0
//!         ITOTL2 = 0
//!         IF ( FCB( 4, I ) .EQ. 0 ) GO TO 100
//!         NEXBLK  = FCB( 10, I )
//!         IF ( NEXBLK .NE. 0 ) ITOTL1 = MEM( NEXBLK+3 )
//!         IF ( FCB( 5, I ) .NE. 0 )
//!        &   ITOTL2 = FCB( 6, I ) - FCB( 5, I ) + 1
//!         MAXUSM = MAXUSM + ITOTL1
//!         MAXUSD = MAXUSD + ITOTL2
//! 100     CONTINUE
//!         IF ( MAXBLK .LT. MAXUSM ) MAXBLK = MAXUSM
//!         IF ( MAXDSK .LT. MAXUSD ) MAXDSK = MAXUSD
//!         RETURN
//!         END
//! ```
//!
//! `MEM` is declared `MEM(2)` in the oracle but is indexed as
//! `MEM( INDEX+3 )`, so the Rust state carries a full open-core vector.
//!
//! The Fortran remains the oracle; `parity/golden/dsxfsz.txt` is captured
//! from `parity/drivers/dsxfsz.f` built against the pinned baseline.

/// `MAXFCB` from `DSIOF.COM`.
pub const MAXFCB: usize = 89;
/// `NUMFCB` from `GINOX.COM`.
pub const NUMFCB: usize = 89;
/// Length of `COMMON / XFIST / IFIST( 100 )`.
pub const IFIST_LEN: usize = 100;
/// Length of `COMMON / XFIAT / IFIAT( 643 )`.
pub const IFIAT_LEN: usize = 643;
/// Length of the `COMMON / ZZZZZZ/ MEM` open core used by the driver.
pub const MEM_LEN: usize = 400;

/// 0-based index of `FCB( k, j )`, a `FCB(17,MAXFCB)` column-major array.
#[inline]
fn fcb_at(k: i32, j: i32) -> usize {
    (j - 1) as usize * 17 + (k - 1) as usize
}

/// 0-based index of `MDSFCB( k, j )`, a `MDSFCB(3,NUMFCB)` array.
#[inline]
fn mdsfcb_at(k: i32, j: i32) -> usize {
    (j - 1) as usize * 3 + (k - 1) as usize
}

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON` state `DSXFSZ` reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DsxfszState {
    /// `COMMON / FCB / FCB(17,MAXFCB)`, 0-based.
    pub fcb: Vec<i32>,
    /// `COMMON / GINOX / MDSFCB(3,NUMFCB)`, 0-based.
    pub mdsfcb: Vec<i32>,
    /// `COMMON / ZZZZZZ/ MEM`, 0-based.
    pub mem: Vec<i32>,
    /// `COMMON / XFIST / IFIST(100)`, 0-based.
    pub ifist: Vec<i32>,
    /// `COMMON / XFIAT / IFIAT(643)`, 0-based.
    pub ifiat: Vec<i32>,
    /// `IFILEX` from `/DBM/`.
    pub ifilex: i32,
    /// `NAME` from `/DBM/`.
    pub name: i32,
    /// `NFIST` from `/XFIST/`.
    pub nfist: i32,
    /// `MAXBLK` from `/DBM/`.
    pub maxblk: i32,
    /// `MAXDSK` from `/DBM/`.
    pub maxdsk: i32,
    /// `MASKH2` from `/DSIO/`.
    pub maskh2: i32,
}

impl DsxfszState {
    /// A zeroed state with the `DSIODD` control-word constants installed.
    pub fn new() -> Self {
        DsxfszState {
            fcb: vec![0; 17 * MAXFCB],
            mdsfcb: vec![0; 3 * NUMFCB],
            mem: vec![0; MEM_LEN],
            ifist: vec![0; IFIST_LEN],
            ifiat: vec![0; IFIAT_LEN],
            ifilex: 0,
            name: 0,
            nfist: 0,
            maxblk: 0,
            maxdsk: 0,
            maskh2: 0x0000_FFFFu32 as i32,
        }
    }
}

impl Default for DsxfszState {
    fn default() -> Self {
        Self::new()
    }
}

/// Port of `SUBROUTINE DSXFSZ`.
///
/// Walks the `MDSFCB` chain from `IFILEX`, accumulates the block counts,
/// stores the per-file totals in `IFIAT`, then folds the global I/O usage
/// into `MAXBLK` / `MAXDSK`. The statements are in the exact source order
/// of `mds/dsxfsz.f`.
pub fn dsxfsz(state: &mut DsxfszState) {
    // IDSN = IFILEX
    let mut idsn = state.ifilex;
    // NUN = 0
    let mut nun: i32 = 0;
    // ITOTAL = 0
    let mut itotal: i32 = 0;
    // IPBLKS is only assigned on the IFILEX path, which the chain always
    // reaches first; the initialiser keeps the Rust binding total.
    let mut ipblks: i32 = 0;
    loop {
        // 10 LASBLK = FCB( 6,IDSN )
        let lasblk = state.fcb[fcb_at(6, idsn)];
        // IFRBLK = FCB( 5,IDSN )
        let ifrblk = state.fcb[fcb_at(5, idsn)];
        // NUMBLK = LASBLK - IFRBLK + 1
        let numblk = lasblk - ifrblk + 1;
        // IF ( IDSN .EQ. IFILEX ) GO TO 20
        if idsn == state.ifilex {
            // 20 IPBLKS = NUMBLK
            ipblks = numblk;
            // IF ( FCB( 10, IFILEX ) .EQ. 0 ) GO TO 40
            if state.fcb[fcb_at(10, state.ifilex)] != 0 {
                // INDEX = FCB( 10, IFILEX )
                let index = state.fcb[fcb_at(10, state.ifilex)];
                // LBLOCK = MEM( INDEX+3 )
                let lblock = state.mem[at(index + 3)];
                // IPBLKS = IPBLKS + LBLOCK
                ipblks += lblock;
            }
        } else {
            // NUN = NUN + 1
            nun += 1;
            // ITOTAL = ITOTAL + NUMBLK
            itotal += numblk;
        }
        // 40 IDSN = IAND( MDSFCB( 3,IDSN ), MASKH2 )
        idsn = state.mdsfcb[mdsfcb_at(3, idsn)] & state.maskh2;
        // IF ( IDSN .NE. 0 ) GO TO 10
        if idsn == 0 {
            break;
        }
    }
    // LIM = 2 * NFIST
    let lim = 2 * state.nfist;
    // DO 50 I = 1,LIM,2
    let mut i = 1;
    while i <= lim {
        // IF ( NAME .NE. IFIST( I ) ) GO TO 50
        if state.name == state.ifist[at(i)] {
            // IF ( IFIST( I+1 ) .LE. 0 ) GO TO 70
            if state.ifist[at(i + 1)] > 0 {
                // INDX = IFIST( I+1 )
                let indx = state.ifist[at(i + 1)];
                // IFIAT( INDX+7 ) = IPBLKS * 2**16 + NUN * 2**8
                state.ifiat[at(indx + 7)] = ipblks
                    .wrapping_mul(1 << 16)
                    .wrapping_add(nun.wrapping_mul(1 << 8));
                // IFIAT( INDX+8 ) = ITOTAL * 2**16
                state.ifiat[at(indx + 8)] = itotal.wrapping_mul(1 << 16);
            }
            // GO TO 70
            break;
        }
        // 50 CONTINUE
        i += 2;
    }
    // 70 CONTINUE
    // MAXUSM = 0
    let mut maxusm: i32 = 0;
    // MAXUSD = 0
    let mut maxusd: i32 = 0;
    // DO 100 I = 1, 80
    for i in 1..=80 {
        // IF ( I .EQ. 7 ) GO TO 100
        if i == 7 {
            continue;
        }
        // ITOTL1 = 0 / ITOTL2 = 0
        let mut itotl1: i32 = 0;
        let mut itotl2: i32 = 0;
        // IF ( FCB( 4, I ) .EQ. 0 ) GO TO 100
        if state.fcb[fcb_at(4, i)] == 0 {
            continue;
        }
        // NEXBLK = FCB( 10, I )
        let nexblk = state.fcb[fcb_at(10, i)];
        // IF ( NEXBLK .NE. 0 ) ITOTL1 = MEM( NEXBLK+3 )
        if nexblk != 0 {
            itotl1 = state.mem[at(nexblk + 3)];
        }
        // IF ( FCB( 5, I ) .NE. 0 ) ITOTL2 = FCB( 6, I ) - FCB( 5, I ) + 1
        if state.fcb[fcb_at(5, i)] != 0 {
            itotl2 = state.fcb[fcb_at(6, i)] - state.fcb[fcb_at(5, i)] + 1;
        }
        // MAXUSM = MAXUSM + ITOTL1
        maxusm += itotl1;
        // MAXUSD = MAXUSD + ITOTL2
        maxusd += itotl2;
    }
    // IF ( MAXBLK .LT. MAXUSM ) MAXBLK = MAXUSM
    if state.maxblk < maxusm {
        state.maxblk = maxusm;
    }
    // IF ( MAXDSK .LT. MAXUSD ) MAXDSK = MAXUSD
    if state.maxdsk < maxusd {
        state.maxdsk = maxusd;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The fixed `COMMON` contents the driver installs once, before the
    /// per-case loop.
    fn base_state() -> DsxfszState {
        let mut s = DsxfszState::new();
        // The MDSFCB chain 1 -> 2 -> 3 -> 0.
        s.mdsfcb[mdsfcb_at(3, 1)] = 2;
        s.mdsfcb[mdsfcb_at(3, 2)] = 3;
        s.mdsfcb[mdsfcb_at(3, 3)] = 0;
        // Block counts along the chain.
        s.fcb[fcb_at(5, 1)] = 1;
        s.fcb[fcb_at(6, 1)] = 10;
        s.fcb[fcb_at(10, 1)] = 100;
        s.mem[at(103)] = 7;
        s.fcb[fcb_at(5, 2)] = 5;
        s.fcb[fcb_at(6, 2)] = 9;
        s.fcb[fcb_at(5, 3)] = 20;
        s.fcb[fcb_at(6, 3)] = 24;
        // The open-file table used by the DO 100 loop.
        s.fcb[fcb_at(4, 1)] = 1;
        s.fcb[fcb_at(4, 2)] = 1;
        s.fcb[fcb_at(4, 3)] = 1;
        s.fcb[fcb_at(4, 5)] = 1;
        s.fcb[fcb_at(4, 7)] = 1;
        s.fcb[fcb_at(5, 5)] = 2;
        s.fcb[fcb_at(6, 5)] = 2;
        s.fcb[fcb_at(10, 5)] = 200;
        s.mem[at(203)] = 11;
        s
    }

    /// The per-case overrides the driver applies inside the loop.
    fn case_state(case: usize) -> DsxfszState {
        let mut s = base_state();
        s.ifilex = 1;
        s.name = 42;
        s.nfist = 2;
        s.ifist[at(1)] = 42;
        s.ifist[at(2)] = 10;
        s.maxblk = 0;
        s.maxdsk = 0;
        s.ifiat[at(17)] = 0;
        s.ifiat[at(18)] = 0;
        match case {
            1 => {}
            2 => {
                s.maxblk = 100;
                s.maxdsk = 100;
            }
            3 => s.ifist[at(2)] = 0,
            4 => s.ifist[at(1)] = 43,
            _ => unreachable!(),
        }
        s
    }

    /// Emits exactly the text `parity/drivers/dsxfsz.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 1..=4 {
            let mut state = case_state(case);
            // FORMAT('CASE',I2,1X,6I6,1X,2I8)
            out.push_str(&format!(
                "CASE{:>2} {:>6}{:>6}{:>6}{:>6}{:>6}{:>6} {:>8}\n",
                case,
                state.ifilex,
                state.name,
                state.nfist,
                state.ifist[at(1)],
                state.ifist[at(2)],
                state.maxblk,
                state.maxdsk
            ));
            dsxfsz(&mut state);
            // FORMAT('OUT ',2I10,1X,2I8)
            out.push_str(&format!(
                "OUT {:>10}{:>10} {:>8}{:>8}\n",
                state.ifiat[at(17)],
                state.ifiat[at(18)],
                state.maxblk,
                state.maxdsk
            ));
        }
        out
    }

    #[test]
    fn matches_golden() {
        let golden = include_str!("../../../../parity/golden/dsxfsz.txt");
        assert_eq!(driver_output(), golden);
    }
}
