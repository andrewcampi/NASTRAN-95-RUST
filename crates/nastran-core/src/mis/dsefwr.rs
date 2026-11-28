//! Port of `mds/dsefwr.f` — write the end-of-file control word pair.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DSEFWR
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         IF ( IPRVOP .NE. 0 ) GO TO 10
//!         CALL DSMSG ( 7 )
//! 10      IF ( INDCLR .EQ. INDCBP ) GO TO 20
//!         IBASE( INDCBP+1 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
//!         INDCLR = INDCBP + 2
//!         INDCBP = INDCLR
//! 20      IF ( ( INDCLR-INDBAS-2 ) .LT. NBUFF ) GO TO 30
//!         IBASE( INDCLR ) = IDSEB
//!         CALL DSWRNB
//! 30      IBASE( INDCLR   ) = IDSEF
//!         IBASE( INDCLR+1 ) = IDSEB
//!         INDCLR = INDCLR + 1
//!         INDCBP = INDCLR
//!         IF ( ( INDCLR-INDBAS ) .LE. NBUFF ) GO TO 40
//!         CALL DSWRNB
//! 40      RETURN
//!         END
//! ```
//!
//! The `COMMON` blocks (`/DSIO/` and `/DBM/` from `DSIOF.COM`, `/ZZZZZZ/`
//! from `XNSTRN.COM`) are *not* ported as globals. The state `DSEFWR`
//! reads and writes is carried in [`DsefwrState`], and the two external
//! calls (`DSMSG`, `DSWRNB`) are abstracted behind [`DsefwrCalls`] so the
//! module stays a leaf.
//!
//! Two details are load-bearing and are reproduced exactly:
//!
//! * `IBASE` is 1-based in the oracle, so `IBASE(INDCBP+1)` is
//!   `ibase[indcbp]` and `IBASE(INDCLR)` is `ibase[indclr - 1]`. The
//!   conversion goes through [`at`] so every subscript below reads like
//!   the oracle.
//! * The `INDCLR`/`INDCBP` updates happen *before* the `NBUFF` tests, so
//!   the second `DSWRNB` sees the already-incremented `INDCLR`. The
//!   statement order is preserved verbatim.
//!
//! The Fortran remains the oracle; `parity/golden/dsefwr.txt` is captured
//! from `parity/drivers/dsefwr.f` built against the pinned baseline.

/// 0-based index of the 1-based Fortran element `i`.
///
/// Kept as a named helper so every subscript in the transcription below
/// reads like the oracle. No clamping: the Fortran does not clamp either.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// The `COMMON` state `DSEFWR` reads and writes.
///
/// * `iprvop`, `indclr`, `indcbp`, `nbuf`, `idsrt`, `idsc`, `idsef`,
///   `idseb` — the same-named `/DSIO/` fields from `DSIOF.COM`.
/// * `indbas` — `INDBAS` from `COMMON /DBM/`.
/// * `ibase` — `COMMON /ZZZZZZ/ IBASE(700000)` from `XNSTRN.COM`,
///   0-based here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DsefwrState {
    pub iprvop: i32,
    pub indclr: i32,
    pub indcbp: i32,
    pub indbas: i32,
    pub nbuf: i32,
    pub idsrt: i32,
    pub idsc: i32,
    pub idsef: i32,
    pub idseb: i32,
    pub ibase: Vec<i32>,
}

/// Number of `INTEGER` words in the Fortran `IBASE(700000)` array.
pub const IBASE_LEN: usize = 700_000;

impl DsefwrState {
    /// A zeroed state with the `DSIODD` defaults for the `/DSIO/` fields
    /// `DSEFWR` reads (`IDSRT`, `IDSC`, `IDSEF`, `IDSEB`).
    pub fn new() -> Self {
        let mut s = DsefwrState {
            iprvop: 0,
            indclr: 0,
            indcbp: 0,
            indbas: 0,
            nbuf: 0,
            idsrt: 0,
            idsc: 0,
            idsef: 0,
            idseb: 0,
            ibase: vec![0; IBASE_LEN],
        };
        s.set_dsiodd_defaults();
        s
    }

    /// The `DSIODD` values for the four control-word ids `DSEFWR` uses.
    pub fn set_dsiodd_defaults(&mut self) {
        self.idsrt = 0x7700_0000u32 as i32;
        self.idsc = 0x000C_0000u32 as i32;
        self.idsef = 0xEF00_0000u32 as i32;
        self.idseb = 0xEB00_0000u32 as i32;
    }
}

impl Default for DsefwrState {
    fn default() -> Self {
        Self::new()
    }
}

/// The external routines `DSEFWR` calls.
///
/// `DSMSG` only reports; `DSWRNB` flushes the current block and therefore
/// rewrites `INDCLR`, `INDCBP` and `IBASE`, so it is handed the state.
pub trait DsefwrCalls {
    /// `CALL DSMSG ( IFLAG )`.
    fn dsmsg(&mut self, iflag: i32);
    /// `CALL DSWRNB`.
    fn dswrnb(&mut self, state: &mut DsefwrState);
}

/// Port of `SUBROUTINE DSEFWR`.
///
/// Writes the end-of-file control word pair into `IBASE` and advances
/// `INDCLR`/`INDCBP`, flushing the block through `DSWRNB` when the buffer
/// is full. The statements are in the exact source order of
/// `mds/dsefwr.f`; the 1-based `IBASE` subscripts are converted with
/// [`at`].
pub fn dsefwr<C: DsefwrCalls>(state: &mut DsefwrState, calls: &mut C) {
    // IF ( IPRVOP .NE. 0 ) GO TO 10
    if state.iprvop == 0 {
        // CALL DSMSG ( 7 )
        calls.dsmsg(7);
    }
    // 10 IF ( INDCLR .EQ. INDCBP ) GO TO 20
    if state.indclr != state.indcbp {
        // IBASE( INDCBP+1 ) = IDSRT + IDSC + ( INDCLR-INDBAS+1 )
        let word = state.idsrt + state.idsc + (state.indclr - state.indbas + 1);
        state.ibase[at(state.indcbp + 1)] = word;
        // INDCLR = INDCBP + 2
        state.indclr = state.indcbp + 2;
        // INDCBP = INDCLR
        state.indcbp = state.indclr;
    }
    // 20 IF ( ( INDCLR-INDBAS-2 ) .LT. NBUFF ) GO TO 30
    if (state.indclr - state.indbas - 2) >= state.nbuf {
        // IBASE( INDCLR ) = IDSEB
        state.ibase[at(state.indclr)] = state.idseb;
        // CALL DSWRNB
        calls.dswrnb(state);
    }
    // 30 IBASE( INDCLR   ) = IDSEF
    state.ibase[at(state.indclr)] = state.idsef;
    // IBASE( INDCLR+1 ) = IDSEB
    state.ibase[at(state.indclr + 1)] = state.idseb;
    // INDCLR = INDCLR + 1
    state.indclr += 1;
    // INDCBP = INDCLR
    state.indcbp = state.indclr;
    // IF ( ( INDCLR-INDBAS ) .LE. NBUFF ) GO TO 40
    if (state.indclr - state.indbas) > state.nbuf {
        // CALL DSWRNB
        calls.dswrnb(state);
    }
    // 40 RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driver's `COMMON / DRVTRC / TRACE, NTRACE` recorder.
    #[derive(Default)]
    struct Trace {
        trace: [i32; 8],
        ntrace: usize,
    }

    impl DsefwrCalls for Trace {
        fn dsmsg(&mut self, iflag: i32) {
            self.trace[self.ntrace] = 1000 + iflag;
            self.ntrace += 1;
        }

        fn dswrnb(&mut self, _state: &mut DsefwrState) {
            self.trace[self.ntrace] = 2;
            self.ntrace += 1;
        }
    }

    /// `IPRV(6)`, `ICLR(6)`, `ICBP(6)`, `NBUF(6)` from the driver.
    const IPRV: [i32; 6] = [1, 0, 1, 1, 1, 0];
    const ICLR: [i32; 6] = [10, 10, 20, 10, 10, 20];
    const ICBP: [i32; 6] = [10, 10, 10, 10, 10, 10];
    const NBUF: [i32; 6] = [100, 100, 100, 7, 8, 5];

    /// Emits exactly the text `parity/drivers/dsefwr.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 0..6 {
            let mut state = DsefwrState::new();
            let mut calls = Trace::default();
            state.indbas = 1;
            state.iprvop = IPRV[case];
            state.indclr = ICLR[case];
            state.indcbp = ICBP[case];
            state.nbuf = NBUF[case];

            // FORMAT('CASE',I2,1X,I2,1X,I6,1X,I6,1X,I6,1X,I6)
            out.push_str(&format!(
                "CASE{:>2} {:>2} {:>6} {:>6} {:>6} {:>6}\n",
                case + 1,
                state.iprvop,
                state.indbas,
                state.indclr,
                state.indcbp,
                state.nbuf
            ));

            dsefwr(&mut state, &mut calls);

            // FORMAT('OUT ',7I6)
            out.push_str("OUT ");
            for v in [
                state.indclr,
                state.indcbp,
                calls.ntrace as i32,
                calls.trace[0],
                calls.trace[1],
                calls.trace[2],
                calls.trace[3],
            ] {
                out.push_str(&format!("{:>6}", v));
            }
            out.push('\n');

            // FORMAT('IB  ',6I12) over IBASE(9..14)
            out.push_str("IB  ");
            for j in 9..=14 {
                out.push_str(&format!("{:>12}", state.ibase[at(j)]));
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn matches_golden() {
        let golden = include_str!("../../../../parity/golden/dsefwr.txt");
        assert_eq!(driver_output(), golden);
    }
}
