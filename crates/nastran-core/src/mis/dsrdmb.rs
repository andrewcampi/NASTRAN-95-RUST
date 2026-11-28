//! Port of `mds/dsrdmb.f` — read words from the current block.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DSRDMB ( IDATA, M )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER           IDATA(2)
//!         IRWORD = 0
//! 10      LEN     = IAND( IBASE( INDCLR ) , MASKH2 )
//!         IF ( LEN .EQ. 0 ) GO TO 40
//!         IDIFF   = INDCBP - INDCLR
//!         IWORDS  = LEN - IDIFF
//!         IREQ    = IABS( NWORDS )
//!         IF ( IREQ .GT. ( IWORDS+IRWORD ) ) GO TO 40
//!         INUM    = IREQ - IRWORD
//!         IF ( INUM .EQ. 0 ) GO TO 7000
//!         IF ( NWORDS .LT. 0 ) GO TO 30
//!         DO 20 K = 1, INUM
//!         IDATA( IRWORD+K ) = IBASE( INDCBP+K )
//! 20      CONTINUE
//! 30      INDCBP = INDCBP + INUM
//!         GO TO 7000
//! 40      ID = IAND( IBASE( INDCLR+LEN+1 ), MASKQ2 )
//!         IF ( LEN .EQ. 0 ) GO TO 65
//!         IF ( NWORDS .LT. 0 ) GO TO 60
//!         DO 50 K = 1, IWORDS
//!         IDATA( IRWORD+K ) = IBASE( INDCBP+K )
//! 50      CONTINUE
//! 60      IRWORD = IRWORD + IWORDS
//! 65      IF ( ID .EQ. IDSC ) GO TO 70
//!         CALL DSRDNB
//!         GO TO 10
//! 70      IRETRN = 2
//!         IEOR   = 1
//!         M      = IRWORD
//! 7000    RETURN
//!         END
//! ```
//!
//! `IDATA` is declared `IDATA(2)` in the oracle but the copy loops can
//! write past that, so the Rust signature takes a slice and the caller
//! supplies a buffer large enough for the request. `M` is only assigned
//! on the label-70 path, so it is an out-parameter that the caller must
//! pre-set if it wants a deterministic value on the early returns.
//!
//! The Fortran remains the oracle; `parity/golden/dsrdmb.txt` is captured
//! from `parity/drivers/dsrdmb.f` built against the pinned baseline.

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Number of `INTEGER` words in the Fortran `IBASE(700000)` array.
pub const IBASE_LEN: usize = 700_000;

/// The `COMMON` state `DSRDMB` reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DsrdmbState {
    /// `INDCLR` from `/DBM/`.
    pub indclr: i32,
    /// `INDCBP` from `/DBM/`.
    pub indcbp: i32,
    /// `NWORDS` from `/DSIO/`.
    pub nwords: i32,
    /// `IRWORD` from `/DSIO/`.
    pub irword: i32,
    /// `IRETRN` from `/DSIO/`.
    pub iretrn: i32,
    /// `IEOR` from `/DSIO/`.
    pub ieor: i32,
    /// `COMMON /ZZZZZZ/ IBASE(700000)`, 0-based.
    pub ibase: Vec<i32>,
    /// `MASKQ2` from `/DSIO/`.
    pub maskq2: i32,
    /// `MASKH2` from `/DSIO/`.
    pub maskh2: i32,
    /// `IDSC` from `/DSIO/`.
    pub idsc: i32,
}

impl DsrdmbState {
    /// A zeroed state with the `DSIODD` control-word constants installed.
    pub fn new() -> Self {
        DsrdmbState {
            indclr: 0,
            indcbp: 0,
            nwords: 0,
            irword: 0,
            iretrn: 0,
            ieor: 0,
            ibase: vec![0; IBASE_LEN],
            maskq2: 0x00FF_0000u32 as i32,
            maskh2: 0x0000_FFFFu32 as i32,
            idsc: 0x000C_0000u32 as i32,
        }
    }
}

impl Default for DsrdmbState {
    fn default() -> Self {
        Self::new()
    }
}

/// The external routines `DSRDMB` calls.
pub trait DsrdmbCalls {
    /// `CALL DSRDNB` — read the next block into the buffer.
    fn dsrdnb(&mut self, state: &mut DsrdmbState);
}

/// Port of `SUBROUTINE DSRDMB ( IDATA, M )`.
///
/// Copies up to `|NWORDS|` words from the current block into `idata`,
/// reading further blocks as needed. The statements are in the exact
/// source order of `mds/dsrdmb.f`.
pub fn dsrdmb<C: DsrdmbCalls>(
    state: &mut DsrdmbState,
    idata: &mut [i32],
    m: &mut i32,
    calls: &mut C,
) {
    // IRWORD = 0
    state.irword = 0;
    loop {
        // 10 LEN = IAND( IBASE( INDCLR ), MASKH2 )
        let len = state.ibase[at(state.indclr)] & state.maskh2;
        // IF ( LEN .EQ. 0 ) GO TO 40
        if len != 0 {
            // IDIFF = INDCBP - INDCLR
            let idiff = state.indcbp - state.indclr;
            // IWORDS = LEN - IDIFF
            let iwords = len - idiff;
            // IREQ = IABS( NWORDS )
            let ireq = state.nwords.abs();
            // IF ( IREQ .GT. ( IWORDS+IRWORD ) ) GO TO 40
            if ireq <= iwords + state.irword {
                // INUM = IREQ - IRWORD
                let inum = ireq - state.irword;
                // IF ( INUM .EQ. 0 ) GO TO 7000
                if inum == 0 {
                    return;
                }
                // IF ( NWORDS .LT. 0 ) GO TO 30
                if state.nwords >= 0 {
                    // DO 20 K = 1, INUM
                    for k in 1..=inum {
                        // IDATA( IRWORD+K ) = IBASE( INDCBP+K )
                        idata[at(state.irword + k)] = state.ibase[at(state.indcbp + k)];
                    }
                }
                // 30 INDCBP = INDCBP + INUM
                state.indcbp += inum;
                // GO TO 7000
                return;
            }
        }
        // 40 ID = IAND( IBASE( INDCLR+LEN+1 ), MASKQ2 )
        let id = state.ibase[at(state.indclr + len + 1)] & state.maskq2;
        // IF ( LEN .EQ. 0 ) GO TO 65
        if len != 0 {
            // IF ( NWORDS .LT. 0 ) GO TO 60
            if state.nwords >= 0 {
                // IWORDS is recomputed here because the label-40 path can
                // be reached with LEN = 0, where the oracle never defines
                // it; the guard above keeps this identical to the source.
                let idiff = state.indcbp - state.indclr;
                let iwords = len - idiff;
                // DO 50 K = 1, IWORDS
                for k in 1..=iwords {
                    // IDATA( IRWORD+K ) = IBASE( INDCBP+K )
                    idata[at(state.irword + k)] = state.ibase[at(state.indcbp + k)];
                }
            }
            // 60 IRWORD = IRWORD + IWORDS
            let idiff = state.indcbp - state.indclr;
            let iwords = len - idiff;
            state.irword += iwords;
        }
        // 65 IF ( ID .EQ. IDSC ) GO TO 70
        if id == state.idsc {
            // 70 IRETRN = 2
            state.iretrn = 2;
            // IEOR = 1
            state.ieor = 1;
            // M = IRWORD
            *m = state.irword;
            // 7000 RETURN
            return;
        }
        // CALL DSRDNB / GO TO 10
        calls.dsrdnb(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driver's `COMMON / DRVTRC / NDSRDNB` recorder.
    #[derive(Default)]
    struct Trace {
        ndsrdnb: usize,
    }

    impl DsrdmbCalls for Trace {
        fn dsrdnb(&mut self, state: &mut DsrdmbState) {
            self.ndsrdnb += 1;
            assert!(self.ndsrdnb <= 8, "DSRDNB RUNAWAY");
            state.indclr += 1;
        }
    }

    /// The fixed `IBASE` contents the driver installs for each case.
    fn seeded_state(case: usize) -> DsrdmbState {
        let mut s = DsrdmbState::new();
        let idsc = s.idsc;
        match case {
            1 => {
                s.ibase[at(1000)] = 8;
                for k in 1..=8 {
                    s.ibase[at(1000 + k)] = 100 + k;
                }
                s.nwords = 3;
            }
            2 => {
                s.ibase[at(1000)] = 4;
                for k in 1..=4 {
                    s.ibase[at(1000 + k)] = 200 + k;
                }
                s.ibase[at(1005)] = idsc;
                s.nwords = 9;
            }
            3 => {
                s.ibase[at(1000)] = 0;
                s.ibase[at(1001)] = idsc;
                s.nwords = 5;
            }
            4 => {
                s.ibase[at(1000)] = 8;
                for k in 1..=8 {
                    s.ibase[at(1000 + k)] = 300 + k;
                }
                s.nwords = -3;
            }
            5 => {
                s.ibase[at(1000)] = 8;
                s.nwords = 0;
            }
            6 => {
                s.ibase[at(1000)] = 4;
                for k in 1..=4 {
                    s.ibase[at(1000 + k)] = 400 + k;
                }
                s.ibase[at(1005)] = idsc;
                s.nwords = -9;
            }
            _ => unreachable!(),
        }
        s.indclr = 1000;
        s.indcbp = 1000;
        s
    }

    /// Emits exactly the text `parity/drivers/dsrdmb.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 1..=6 {
            let mut state = seeded_state(case);
            let mut calls = Trace::default();
            let mut idata = [0i32; 16];
            let mut m: i32 = -1;
            // FORMAT('CASE',I2,1X,I6,1X,I6,1X,I6)
            out.push_str(&format!(
                "CASE{:>2} {:>6} {:>6} {:>6}\n",
                case, state.nwords, state.indclr, state.indcbp
            ));
            dsrdmb(&mut state, &mut idata, &mut m, &mut calls);
            // FORMAT('OUT ',5I8,1X,8I6)
            out.push_str("OUT ");
            for v in [
                m,
                state.iretrn,
                state.ieor,
                state.indcbp,
                calls.ndsrdnb as i32,
            ] {
                out.push_str(&format!("{:>8}", v));
            }
            out.push(' ');
            for v in &idata[..8] {
                out.push_str(&format!("{:>6}", v));
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn matches_golden() {
        let golden = include_str!("../../../../parity/golden/dsrdmb.txt");
        assert_eq!(driver_output(), golden);
    }
}
