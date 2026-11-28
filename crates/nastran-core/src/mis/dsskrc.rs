//! Port of `mds/dsskrc.f` — skip to the next record in the I/O buffer.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DSSKRC
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//! 10      ID = IAND( IBASE( INDCLR ), MASKQ1 )
//!         IF ( ID .EQ. IDSRH ) GO TO 40
//!         IF ( ID .EQ. IDSSB ) GO TO 40
//!         IF ( ID .EQ. IDSEF ) GO TO 30
//!         IF ( ID .EQ. IDSEB ) GO TO 20
//!         CALL DSMSG ( 103 )
//! 20      CALL DSRDNB
//!         GO TO 10
//! 30      INDCLR = INDCLR + 1
//!         INDCBP = INDCLR
//!         GO TO 7000
//! 40      LEN  = IAND( IBASE( INDCLR ), MASKH2 )
//!         ICLR = INDCLR + LEN + 1
//!         ID   = IAND( IBASE( ICLR ), MASKQ1 )
//!         IF ( ID .EQ. IDSRT ) GO TO 50
//!         CALL DSMSG ( 104 )
//! 50      IFLG = IAND( IBASE( ICLR ), MASKQ2 )
//!         IF ( IFLG .EQ. IDSC ) GO TO 60
//!         CALL DSRDNB
//!         GO TO 10
//! 60      INDCLR = ICLR +  1
//!         INDCBP = INDCLR
//! 7000    RETURN
//!         END
//! ```
//!
//! `IAND` is a bitwise AND on the 32-bit words, so the masks and ids are
//! carried as `i32` and combined with `&`. The `DSIODD` values are the
//! ones the baseline installs at job start.
//!
//! The Fortran remains the oracle; `parity/golden/dsskrc.txt` is captured
//! from `parity/drivers/dsskrc.f` built against the pinned baseline.

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Number of `INTEGER` words in the Fortran `IBASE(700000)` array.
pub const IBASE_LEN: usize = 700_000;

/// The `COMMON` state `DSSKRC` reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DsskrcState {
    /// `INDCLR` from `/DBM/`.
    pub indclr: i32,
    /// `INDCBP` from `/DBM/`.
    pub indcbp: i32,
    /// `COMMON /ZZZZZZ/ IBASE(700000)`, 0-based.
    pub ibase: Vec<i32>,
    /// `MASKQ1` from `/DSIO/`.
    pub maskq1: i32,
    /// `MASKQ2` from `/DSIO/`.
    pub maskq2: i32,
    /// `MASKH2` from `/DSIO/`.
    pub maskh2: i32,
    /// `IDSRH` from `/DSIO/`.
    pub idsrh: i32,
    /// `IDSSB` from `/DSIO/`.
    pub idssb: i32,
    /// `IDSRT` from `/DSIO/`.
    pub idsrt: i32,
    /// `IDSC` from `/DSIO/`.
    pub idsc: i32,
    /// `IDSEF` from `/DSIO/`.
    pub idsef: i32,
    /// `IDSEB` from `/DSIO/`.
    pub idseb: i32,
}

impl DsskrcState {
    /// A zeroed state with the `DSIODD` control-word constants installed.
    pub fn new() -> Self {
        DsskrcState {
            indclr: 0,
            indcbp: 0,
            ibase: vec![0; IBASE_LEN],
            maskq1: 0xFF00_0000u32 as i32,
            maskq2: 0x00FF_0000u32 as i32,
            maskh2: 0x0000_FFFFu32 as i32,
            idsrh: 0x1100_0000u32 as i32,
            idssb: 0x2200_0000u32 as i32,
            idsrt: 0x7700_0000u32 as i32,
            idsc: 0x000C_0000u32 as i32,
            idsef: 0xEF00_0000u32 as i32,
            idseb: 0xEB00_0000u32 as i32,
        }
    }
}

impl Default for DsskrcState {
    fn default() -> Self {
        Self::new()
    }
}

/// The external routines `DSSKRC` calls.
pub trait DsskrcCalls {
    /// `CALL DSRDNB` — read the next block into the buffer.
    fn dsrdnb(&mut self, state: &mut DsskrcState);
    /// `CALL DSMSG ( IFLAG )`.
    fn dsmsg(&mut self, iflag: i32);
}

/// Port of `SUBROUTINE DSSKRC`.
///
/// Walks `IBASE` from `INDCLR` until it finds a record header, then
/// leaves `INDCLR`/`INDCBP` on the first word of the record's data. The
/// statements are in the exact source order of `mds/dsskrc.f`.
pub fn dsskrc<C: DsskrcCalls>(state: &mut DsskrcState, calls: &mut C) {
    loop {
        // 10 ID = IAND( IBASE( INDCLR ), MASKQ1 )
        let id = state.ibase[at(state.indclr)] & state.maskq1;
        // IF ( ID .EQ. IDSRH ) GO TO 40
        // IF ( ID .EQ. IDSSB ) GO TO 40
        if id == state.idsrh || id == state.idssb {
            // 40 LEN = IAND( IBASE( INDCLR ), MASKH2 )
            let len = state.ibase[at(state.indclr)] & state.maskh2;
            // ICLR = INDCLR + LEN + 1
            let iclr = state.indclr + len + 1;
            // ID = IAND( IBASE( ICLR ), MASKQ1 )
            let id2 = state.ibase[at(iclr)] & state.maskq1;
            // IF ( ID .EQ. IDSRT ) GO TO 50
            if id2 != state.idsrt {
                // CALL DSMSG ( 104 )
                calls.dsmsg(104);
            }
            // 50 IFLG = IAND( IBASE( ICLR ), MASKQ2 )
            let iflg = state.ibase[at(iclr)] & state.maskq2;
            // IF ( IFLG .EQ. IDSC ) GO TO 60
            if iflg == state.idsc {
                // 60 INDCLR = ICLR + 1
                state.indclr = iclr + 1;
                // INDCBP = INDCLR
                state.indcbp = state.indclr;
                // 7000 RETURN
                return;
            }
            // CALL DSRDNB / GO TO 10
            calls.dsrdnb(state);
            continue;
        }
        // IF ( ID .EQ. IDSEF ) GO TO 30
        if id == state.idsef {
            // 30 INDCLR = INDCLR + 1
            state.indclr += 1;
            // INDCBP = INDCLR
            state.indcbp = state.indclr;
            // GO TO 7000
            return;
        }
        // IF ( ID .EQ. IDSEB ) GO TO 20
        if id != state.idseb {
            // CALL DSMSG ( 103 )
            calls.dsmsg(103);
        }
        // 20 CALL DSRDNB / GO TO 10
        calls.dsrdnb(state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driver's `COMMON / DRVTRC / TRACE, NTRACE, NDSRDNB` recorder.
    #[derive(Default)]
    struct Trace {
        trace: [i32; 16],
        ntrace: usize,
        ndsrdnb: usize,
    }

    impl DsskrcCalls for Trace {
        fn dsrdnb(&mut self, state: &mut DsskrcState) {
            self.ndsrdnb += 1;
            assert!(self.ndsrdnb <= 8, "DSRDNB RUNAWAY");
            state.indclr += 1;
        }

        fn dsmsg(&mut self, iflag: i32) {
            self.ntrace += 1;
            if self.ntrace <= 16 {
                self.trace[self.ntrace - 1] = 1000 + iflag;
            }
        }
    }

    /// The fixed `IBASE` contents the driver installs for each case.
    fn seeded_state(case: usize) -> DsskrcState {
        let mut s = DsskrcState::new();
        let (idsrh, idssb, idsrt, idsc, idsef, idseb) =
            (s.idsrh, s.idssb, s.idsrt, s.idsc, s.idsef, s.idseb);
        match case {
            1 => {
                s.ibase[at(1000)] = idsrh | 3;
                s.ibase[at(1004)] = idsrt | idsc;
            }
            2 => {
                s.ibase[at(1000)] = idssb | 3;
                s.ibase[at(1004)] = idsrt | idsc;
            }
            3 => {
                s.ibase[at(1000)] = idsef;
            }
            4 => {
                s.ibase[at(1000)] = idseb;
                s.ibase[at(1001)] = idsrh | 2;
                s.ibase[at(1004)] = idsrt | idsc;
            }
            5 => {
                s.ibase[at(1000)] = 0x1234_5678u32 as i32;
                s.ibase[at(1001)] = idsrh | 2;
                s.ibase[at(1004)] = idsrt | idsc;
            }
            6 => {
                s.ibase[at(1000)] = idsrh | 3;
                s.ibase[at(1004)] = idsc;
            }
            7 => {
                s.ibase[at(1000)] = idsrh | 3;
                s.ibase[at(1004)] = 0x000D_0000u32 as i32;
                s.ibase[at(1005)] = idsrh | 2;
                s.ibase[at(1008)] = idsrt | idsc;
            }
            _ => unreachable!(),
        }
        s.indclr = 1000;
        s.indcbp = 1000;
        s
    }

    /// Emits exactly the text `parity/drivers/dsskrc.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 1..=7 {
            let mut state = seeded_state(case);
            let mut calls = Trace::default();
            // FORMAT('CASE',I2,1X,I6,1X,I6)
            out.push_str(&format!(
                "CASE{:>2} {:>6} {:>6}\n",
                case, state.indclr, state.indcbp
            ));
            dsskrc(&mut state, &mut calls);
            // FORMAT('OUT ',6I8)
            out.push_str("OUT ");
            for v in [
                state.indclr,
                state.indcbp,
                calls.ndsrdnb as i32,
                calls.ntrace as i32,
                calls.trace[0],
                calls.trace[1],
            ] {
                out.push_str(&format!("{:>8}", v));
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn matches_golden() {
        let golden = include_str!("../../../../parity/golden/dsskrc.txt");
        assert_eq!(driver_output(), golden);
    }
}
