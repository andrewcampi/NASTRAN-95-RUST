//! Port of `mds/dsbrc1.f` — back up to the previous record boundary.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DSBRC1
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         IF ( INDCLR .NE. INDCBP ) GO TO 20
//!         IF ( ( INDCLR-INDBAS ) .NE. 5 ) GO TO 10
//!         IF ( NBLOCK .EQ. 1 ) GO TO 100
//!         CALL DSRDPB
//!         INDCBP = INDCBP - 1
//!         GO TO 100
//! 10      INDCBP = INDCBP - 1
//!         GO TO 100
//! 20      INDCBP = INDCLR
//! 100     IF ( NBLOCK .NE. 1 ) GO TO 110
//!         IF ( ( INDCLR-INDBAS ) .NE. 5 ) GO TO 110
//!         GO TO 7000
//! 110     ID = IAND( IBASE( INDCBP ), MASKQ1 )
//!         IF ( ID .EQ. IDSEF ) GO TO 7000
//!         IF ( ID .NE. IDSRT ) GO TO 120
//!         INDCBP = INDBAS + ( IAND( IBASE( INDCBP ), MASKH2 ) ) - 1
//!         ID = IAND( IBASE( INDCBP ), MASKQ1 )
//! 120     IF ( ID .EQ. IDSRH ) GO TO 140
//!         IF ( ID .EQ. IDSSB ) GO TO 140
//!         IF ( ID .EQ. IDSEB ) GO TO 130
//!         CALL DSMSG( 106 )
//! 130     INDCBP = INDCBP - 1
//!         GO TO 100
//! 140     IFLAG = IAND( IBASE( INDCBP ), MASKQ2 )
//!         IF ( IFLAG .EQ. IDSC ) GO TO 7000
//!         IF ( IFLAG .EQ. IDSP ) GO TO 7000
//!         IF ( ( INDCBP-INDBAS ) .LE. 5 ) GO TO 150
//!         INDCBP = INDCBP - 1
//!         GO TO 100
//! 150     IF ( NBLOCK .EQ. 1 ) GO TO 7000
//!         CALL DSRDPB
//!         INDCBP = INDCBP - 1
//!         GO TO 100
//! 7000    INDCLR = INDCBP
//!         RETURN
//!         END
//! ```
//!
//! The Fortran remains the oracle; `parity/golden/dsbrc1.txt` is captured
//! from `parity/drivers/dsbrc1.f` built against the pinned baseline.

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Number of `INTEGER` words in the Fortran `IBASE(700000)` array.
pub const IBASE_LEN: usize = 700_000;

/// The `COMMON` state `DSBRC1` reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dsbrc1State {
    /// `INDCLR` from `/DBM/`.
    pub indclr: i32,
    /// `INDCBP` from `/DBM/`.
    pub indcbp: i32,
    /// `INDBAS` from `/DBM/`.
    pub indbas: i32,
    /// `NBLOCK` from `/DBM/`.
    pub nblock: i32,
    /// `COMMON /ZZZZZZ/ IBASE(700000)`, 0-based.
    pub ibase: Vec<i32>,
    /// `MASKQ1` from `/DSIO/`.
    pub maskq1: i32,
    /// `MASKQ2` from `/DSIO/`.
    pub maskq2: i32,
    /// `MASKH2` from `/DSIO/`.
    pub maskh2: i32,
    /// `IDSC` from `/DSIO/`.
    pub idsc: i32,
    /// `IDSP` from `/DSIO/`.
    pub idsp: i32,
    /// `IDSRH` from `/DSIO/`.
    pub idsrh: i32,
    /// `IDSRT` from `/DSIO/`.
    pub idsrt: i32,
    /// `IDSSB` from `/DSIO/`.
    pub idssb: i32,
    /// `IDSEB` from `/DSIO/`.
    pub idseb: i32,
    /// `IDSEF` from `/DSIO/`.
    pub idsef: i32,
}

impl Dsbrc1State {
    /// A zeroed state with the `DSIODD` control-word constants installed.
    pub fn new() -> Self {
        Dsbrc1State {
            indclr: 0,
            indcbp: 0,
            indbas: 0,
            nblock: 0,
            ibase: vec![0; IBASE_LEN],
            maskq1: 0xFF00_0000u32 as i32,
            maskq2: 0x00FF_0000u32 as i32,
            maskh2: 0x0000_FFFFu32 as i32,
            idsc: 0x000C_0000u32 as i32,
            idsp: 0x000E_0000u32 as i32,
            idsrh: 0x1100_0000u32 as i32,
            idsrt: 0x7700_0000u32 as i32,
            idssb: 0x2200_0000u32 as i32,
            idseb: 0xEB00_0000u32 as i32,
            idsef: 0xEF00_0000u32 as i32,
        }
    }
}

impl Default for Dsbrc1State {
    fn default() -> Self {
        Self::new()
    }
}

/// The external routines `DSBRC1` calls.
pub trait Dsbrc1Calls {
    /// `CALL DSRDPB` — read the previous block.
    fn dsrdpb(&mut self, state: &mut Dsbrc1State);
    /// `CALL DSMSG( IFLAG )` — report a data base error.
    fn dsmsg(&mut self, state: &mut Dsbrc1State, iflag: i32);
}

/// Port of `SUBROUTINE DSBRC1`.
///
/// Walks `INDCBP` backwards until it lands on a record boundary, reading
/// previous blocks as needed, and leaves the result in `INDCLR`. The
/// statements are in the exact source order of `mds/dsbrc1.f`.
pub fn dsbrc1<C: Dsbrc1Calls>(state: &mut Dsbrc1State, calls: &mut C) {
    // IF ( INDCLR .NE. INDCBP ) GO TO 20
    if state.indclr == state.indcbp {
        // IF ( ( INDCLR-INDBAS ) .NE. 5 ) GO TO 10
        if state.indclr - state.indbas == 5 {
            // IF ( NBLOCK .EQ. 1 ) GO TO 100
            if state.nblock != 1 {
                // CALL DSRDPB
                calls.dsrdpb(state);
                // INDCBP = INDCBP - 1
                state.indcbp -= 1;
            }
        } else {
            // 10 INDCBP = INDCBP - 1
            state.indcbp -= 1;
        }
    } else {
        // 20 INDCBP = INDCLR
        state.indcbp = state.indclr;
    }
    loop {
        // 100 IF ( NBLOCK .NE. 1 ) GO TO 110
        //     IF ( ( INDCLR-INDBAS ) .NE. 5 ) GO TO 110
        //     GO TO 7000
        if state.nblock == 1 && state.indclr - state.indbas == 5 {
            break;
        }
        // 110 ID = IAND( IBASE( INDCBP ), MASKQ1 )
        let mut id = state.ibase[at(state.indcbp)] & state.maskq1;
        // IF ( ID .EQ. IDSEF ) GO TO 7000
        if id == state.idsef {
            break;
        }
        // IF ( ID .NE. IDSRT ) GO TO 120
        if id == state.idsrt {
            // INDCBP = INDBAS + ( IAND( IBASE( INDCBP ), MASKH2 ) ) - 1
            state.indcbp =
                state.indbas + (state.ibase[at(state.indcbp)] & state.maskh2) - 1;
            // ID = IAND( IBASE( INDCBP ), MASKQ1 )
            id = state.ibase[at(state.indcbp)] & state.maskq1;
        }
        // 120 IF ( ID .EQ. IDSRH ) GO TO 140
        //     IF ( ID .EQ. IDSSB ) GO TO 140
        //     IF ( ID .EQ. IDSEB ) GO TO 130
        //     CALL DSMSG( 106 )
        if id != state.idsrh && id != state.idssb {
            if id != state.idseb {
                calls.dsmsg(state, 106);
            }
            // 130 INDCBP = INDCBP - 1
            state.indcbp -= 1;
            // GO TO 100
            continue;
        }
        // 140 IFLAG = IAND( IBASE( INDCBP ), MASKQ2 )
        let iflag = state.ibase[at(state.indcbp)] & state.maskq2;
        // IF ( IFLAG .EQ. IDSC ) GO TO 7000
        // IF ( IFLAG .EQ. IDSP ) GO TO 7000
        if iflag == state.idsc || iflag == state.idsp {
            break;
        }
        // IF ( ( INDCBP-INDBAS ) .LE. 5 ) GO TO 150
        if state.indcbp - state.indbas > 5 {
            // INDCBP = INDCBP - 1
            state.indcbp -= 1;
            // GO TO 100
            continue;
        }
        // 150 IF ( NBLOCK .EQ. 1 ) GO TO 7000
        if state.nblock == 1 {
            break;
        }
        // CALL DSRDPB
        calls.dsrdpb(state);
        // INDCBP = INDCBP - 1
        state.indcbp -= 1;
        // GO TO 100
    }
    // 7000 INDCLR = INDCBP
    state.indclr = state.indcbp;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driver's `COMMON / DRVTRC /` recorder plus its `DSRDPB` stub.
    #[derive(Default)]
    struct Trace {
        ndsrdpb: usize,
        ndsmsg: usize,
        msg: [i32; 8],
    }

    impl Dsbrc1Calls for Trace {
        fn dsrdpb(&mut self, state: &mut Dsbrc1State) {
            self.ndsrdpb += 1;
            assert!(self.ndsrdpb <= 8, "DSRDPB RUNAWAY");
            state.nblock -= 1;
            state.indclr = state.ibase[at(state.indbas + 4)] + state.indbas - 1;
            state.indcbp = state.indclr;
            let iblk = state.ibase[at(state.indbas + 3)];
            if iblk != state.nblock {
                self.dsmsg(state, 102);
            }
        }

        fn dsmsg(&mut self, _state: &mut Dsbrc1State, iflag: i32) {
            self.ndsmsg += 1;
            if self.ndsmsg <= 8 {
                self.msg[self.ndsmsg - 1] = iflag;
            }
        }
    }

    /// The fixed `IBASE` contents the driver installs for each case.
    fn seeded_state(case: usize) -> Dsbrc1State {
        let mut s = Dsbrc1State::new();
        let (idsc, idsp, idsrh, idsrt, idseb, idsef) =
            (s.idsc, s.idsp, s.idsrh, s.idsrt, s.idseb, s.idsef);
        let ifl1: i32 = 0x0001_0000;
        s.indbas = 1000;
        s.ibase[at(1003)] = 1;
        s.ibase[at(1004)] = 6;
        match case {
            1 => {
                s.nblock = 1;
                s.indclr = 1005;
                s.indcbp = 1005;
            }
            2 => {
                s.nblock = 1;
                s.indclr = 1010;
                s.indcbp = 1009;
                s.ibase[at(1010)] = idsrh + idsc;
            }
            3 => {
                s.nblock = 1;
                s.indclr = 1010;
                s.indcbp = 1010;
                s.ibase[at(1009)] = idsef;
            }
            4 => {
                s.nblock = 1;
                s.indclr = 1010;
                s.indcbp = 1010;
                s.ibase[at(1009)] = idsrt + 6;
                s.ibase[at(1005)] = idsrh + idsc;
            }
            5 => {
                s.nblock = 1;
                s.indclr = 1010;
                s.indcbp = 1010;
                s.ibase[at(1009)] = idseb;
                s.ibase[at(1008)] = idsrh + idsp;
            }
            6 => {
                s.nblock = 1;
                s.indclr = 1010;
                s.indcbp = 1010;
                s.ibase[at(1009)] = 0x1234_5678u32 as i32;
                s.ibase[at(1008)] = idsrh + idsc;
            }
            7 => {
                s.nblock = 2;
                s.indclr = 1005;
                s.indcbp = 1009;
                s.ibase[at(1005)] = idsrh + ifl1;
            }
            8 => {
                s.nblock = 1;
                s.indclr = 1010;
                s.indcbp = 1009;
                for k in 1005..=1010 {
                    s.ibase[at(k)] = idsrh + ifl1;
                }
            }
            _ => unreachable!(),
        }
        s
    }

    /// Emits exactly the text `parity/drivers/dsbrc1.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 1..=8 {
            let mut state = seeded_state(case);
            let mut calls = Trace::default();
            // FORMAT('CASE',I2,1X,I6,1X,I6,1X,I4)
            out.push_str(&format!(
                "CASE{:>2} {:>6} {:>6} {:>4}\n",
                case, state.indclr, state.indcbp, state.nblock
            ));
            dsbrc1(&mut state, &mut calls);
            // FORMAT('OUT ',5I8,1X,4I6)
            out.push_str("OUT ");
            for v in [
                state.indclr,
                state.indcbp,
                state.nblock,
                calls.ndsrdpb as i32,
                calls.ndsmsg as i32,
            ] {
                out.push_str(&format!("{:>8}", v));
            }
            out.push(' ');
            for v in &calls.msg[..4] {
                out.push_str(&format!("{:>6}", v));
            }
            out.push('\n');
        }
        out
    }

    #[test]
    fn matches_golden() {
        let golden = include_str!("../../../../parity/golden/dsbrc1.txt");
        assert_eq!(driver_output(), golden);
    }
}
