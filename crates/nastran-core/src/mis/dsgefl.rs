//! Port of `mds/dsgefl.f` — get the file block for a data-set name.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DSGEFL
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'XNSTRN.COM'
//!       INTEGER*2 IUNIT
//!       COMMON / DSUNIT / IUNIT(220)
//!         IF ( NAME .GE. 101 .AND. NAME .LE. 320 ) GO TO 10
//!         CALL GETURN ( NAME )
//!         GO TO 20
//! 10      IFILEX = IUNIT( NAME-100 )
//! 20      IF ( IFILEX .NE. 0 ) GO TO 30
//!         IF ( IRETRN .EQ. 77 ) GO TO 50
//!         CALL DSMSG ( 107 )
//! 30      IOBUF =  FCB( 2, IFILEX )
//!         IF ( IOBUF .EQ. 0 ) GO TO 40
//!         IPRVOP = FCB( 1,IFILEX )
//!         IF ( IPRVOP .EQ. 2 ) IPRVOP = 0
//!         INDBAS = IOBUF
//!         INDCBP = INDBAS + IBASE( INDBAS+1 ) - 1
//!         INDCLR = INDBAS + IBASE( INDBAS+2 ) - 1
//!         NBLOCK = FCB( 4, IFILEX )
//!         LCW    = IBASE( INDBAS+4 )
//!         LASNAM = NAME
//!         GO TO 50
//! 40      IFILEX = 0
//! 50      CONTINUE
//!         RETURN
//!         END
//! ```
//!
//! The `COMMON` blocks are carried in [`DsgeflState`] instead of globals,
//! and the two external calls (`GETURN`, `DSMSG`) are abstracted behind
//! [`DsgeflCalls`].
//!
//! Two details are load-bearing:
//!
//! * `IUNIT` is `INTEGER*2` in the oracle. It is widened to `i32` here;
//!   the driver only ever stores small positive unit numbers, so the
//!   widening is exact.
//! * `IOBUF` is a *local*, not a `/DSIO/` field, so it is a local here
//!   too and never appears in the state.
//!
//! The Fortran remains the oracle; `parity/golden/dsgefl.txt` is captured
//! from `parity/drivers/dsgefl.f` built against the pinned baseline.

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Number of `INTEGER` words in the Fortran `IBASE(700000)` array.
pub const IBASE_LEN: usize = 700_000;
/// `MAXFCB` from `DSIOF.COM`.
pub const MAXFCB: usize = 89;
/// Number of `FCB` rows (`FCB(17,MAXFCB)`).
pub const FCB_ROWS: usize = 17;
/// Number of `INTEGER*2` words in `COMMON /DSUNIT/ IUNIT(220)`.
pub const IUNIT_LEN: usize = 220;

/// The `COMMON` state `DSGEFL` reads and writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DsgeflState {
    /// `NAME` from `/DSIO/`.
    pub name: i32,
    /// `IFILEX` from `/DSIO/`.
    pub ifilex: i32,
    /// `IRETRN` from `/DSIO/`.
    pub iretrn: i32,
    /// `IPRVOP` from `/DSIO/`.
    pub iprvop: i32,
    /// `INDBAS` from `/DBM/`.
    pub indbas: i32,
    /// `INDCBP` from `/DBM/`.
    pub indcbp: i32,
    /// `INDCLR` from `/DBM/`.
    pub indclr: i32,
    /// `NBLOCK` from `/DBM/`.
    pub nblock: i32,
    /// `LCW` from `/DSIO/`.
    pub lcw: i32,
    /// `LASNAM` from `/DSIO/`.
    pub lasnam: i32,
    /// `COMMON /ZZZZZZ/ IBASE(700000)`, 0-based.
    pub ibase: Vec<i32>,
    /// `COMMON /FCB/ FCB(17,MAXFCB)`, stored row-major as `fcb[row][col]`
    /// with `row` the 1-based first subscript minus one.
    pub fcb: Vec<[i32; FCB_ROWS]>,
    /// `COMMON /DSUNIT/ IUNIT(220)`, 0-based.
    pub iunit: Vec<i32>,
}

impl DsgeflState {
    /// A zeroed state.
    pub fn new() -> Self {
        DsgeflState {
            name: 0,
            ifilex: 0,
            iretrn: 0,
            iprvop: 0,
            indbas: 0,
            indcbp: 0,
            indclr: 0,
            nblock: 0,
            lcw: 0,
            lasnam: 0,
            ibase: vec![0; IBASE_LEN],
            fcb: vec![[0; FCB_ROWS]; MAXFCB],
            iunit: vec![0; IUNIT_LEN],
        }
    }

    /// `FCB( K, I )` — 1-based in both subscripts, as in the oracle.
    #[inline]
    pub fn fcb_at(&self, k: i32, i: i32) -> i32 {
        self.fcb[at(i)][at(k)]
    }

    /// `FCB( K, I ) = V` — 1-based in both subscripts.
    #[inline]
    pub fn set_fcb_at(&mut self, k: i32, i: i32, v: i32) {
        self.fcb[at(i)][at(k)] = v;
    }
}

impl Default for DsgeflState {
    fn default() -> Self {
        Self::new()
    }
}

/// The external routines `DSGEFL` calls.
///
/// Both are handed the state because both write `/DSIO/` fields: `GETURN`
/// sets `IFILEX` from the unit table, and `DSMSG` is fatal in the oracle
/// (it ends the job through `MESAGE(-61,...)`), so a caller that wants to
/// keep going has to decide what `IFILEX` becomes.
pub trait DsgeflCalls {
    /// `CALL GETURN ( NAME )`.
    fn geturn(&mut self, state: &mut DsgeflState, name: i32);
    /// `CALL DSMSG ( IFLAG )`.
    fn dsmsg(&mut self, state: &mut DsgeflState, iflag: i32);
}

/// Port of `SUBROUTINE DSGEFL`.
///
/// Resolves `NAME` to a unit, then to the file's current buffer, and
/// loads `INDBAS`/`INDCBP`/`INDCLR`/`NBLOCK`/`LCW`/`LASNAM` from it.
/// The statements are in the exact source order of `mds/dsgefl.f`.
pub fn dsgefl<C: DsgeflCalls>(state: &mut DsgeflState, calls: &mut C) {
    // IF ( NAME .GE. 101 .AND. NAME .LE. 320 ) GO TO 10
    if !(101..=320).contains(&state.name) {
        // CALL GETURN ( NAME )
        calls.geturn(state, state.name);
    } else {
        // 10 IFILEX = IUNIT( NAME-100 )
        state.ifilex = state.iunit[at(state.name - 100)];
    }
    // 20 IF ( IFILEX .NE. 0 ) GO TO 30
    if state.ifilex == 0 {
        // IF ( IRETRN .EQ. 77 ) GO TO 50
        if state.iretrn != 77 {
            // CALL DSMSG ( 107 )
            calls.dsmsg(state, 107);
        } else {
            return;
        }
    }
    // 30 IOBUF = FCB( 2, IFILEX )
    let iobuf = state.fcb_at(2, state.ifilex);
    // IF ( IOBUF .EQ. 0 ) GO TO 40
    if iobuf == 0 {
        // 40 IFILEX = 0
        state.ifilex = 0;
        return;
    }
    // IPRVOP = FCB( 1, IFILEX )
    state.iprvop = state.fcb_at(1, state.ifilex);
    // IF ( IPRVOP .EQ. 2 ) IPRVOP = 0
    if state.iprvop == 2 {
        state.iprvop = 0;
    }
    // INDBAS = IOBUF
    state.indbas = iobuf;
    // INDCBP = INDBAS + IBASE( INDBAS+1 ) - 1
    state.indcbp = state.indbas + state.ibase[at(state.indbas + 1)] - 1;
    // INDCLR = INDBAS + IBASE( INDBAS+2 ) - 1
    state.indclr = state.indbas + state.ibase[at(state.indbas + 2)] - 1;
    // NBLOCK = FCB( 4, IFILEX )
    state.nblock = state.fcb_at(4, state.ifilex);
    // LCW = IBASE( INDBAS+4 )
    state.lcw = state.ibase[at(state.indbas + 4)];
    // LASNAM = NAME
    state.lasnam = state.name;
    // 50 CONTINUE / RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The driver's `COMMON / DRVTRC / TRACE, NTRACE` recorder plus the
    /// `COMMON / DRVGET / GETVAL` table the `GETURN` stub reads.
    #[derive(Default)]
    struct Trace {
        trace: [i32; 8],
        ntrace: usize,
        getval: [i32; 8],
    }

    impl DsgeflCalls for Trace {
        fn geturn(&mut self, state: &mut DsgeflState, _name: i32) {
            state.ifilex = self.getval[0];
        }

        fn dsmsg(&mut self, state: &mut DsgeflState, iflag: i32) {
            self.trace[self.ntrace] = 1000 + iflag;
            self.ntrace += 1;
            // The real DSMSG(107) never returns; substitute a valid FCB
            // column so the following FCB(2,IFILEX) read stays in bounds.
            state.ifilex = 1;
        }
    }

    /// `NAME(8)`, `IRETRN(8)`, `GETVAL(1,8)`, `IUNIT(100)(8)` from the driver.
    const NAME: [i32; 8] = [200, 200, 200, 50, 50, 200, 101, 320];
    const IRETRN: [i32; 8] = [0, 0, 77, 0, 0, 0, 0, 0];
    const GETVAL: [i32; 8] = [0, 0, 0, 6, 0, 0, 0, 0];
    const IUNIT100: [i32; 8] = [5, 0, 0, 5, 5, 7, 5, 5];

    /// The fixed `FCB` / `IBASE` / `IUNIT` contents the driver installs.
    fn seeded_state() -> DsgeflState {
        let mut s = DsgeflState::new();
        // Unit 5: a live buffer at INDBAS=1000.
        s.set_fcb_at(1, 5, 1);
        s.set_fcb_at(2, 5, 1000);
        s.set_fcb_at(4, 5, 7);
        s.ibase[at(1001)] = 11;
        s.ibase[at(1002)] = 21;
        s.ibase[at(1004)] = 99;
        // Unit 6: IPRVOP = 2, which the routine maps to 0.
        s.set_fcb_at(1, 6, 2);
        s.set_fcb_at(2, 6, 2000);
        s.set_fcb_at(4, 6, 3);
        s.ibase[at(2001)] = 5;
        s.ibase[at(2002)] = 9;
        s.ibase[at(2004)] = 44;
        // Unit 8: IPRVOP = 0.
        s.set_fcb_at(1, 8, 0);
        s.set_fcb_at(2, 8, 3000);
        s.set_fcb_at(4, 8, 1);
        s.ibase[at(3001)] = 2;
        s.ibase[at(3002)] = 3;
        s.ibase[at(3004)] = 4;
        // Unit 9: IPRVOP = 2.
        s.set_fcb_at(1, 9, 2);
        s.set_fcb_at(2, 9, 4000);
        s.set_fcb_at(4, 9, 12);
        s.ibase[at(4001)] = 6;
        s.ibase[at(4002)] = 7;
        s.ibase[at(4004)] = 8;
        // Unit 7: no buffer.  Unit 1: the DSMSG stub's substitute unit.
        s.set_fcb_at(1, 7, 1);
        s.set_fcb_at(2, 7, 0);
        s.set_fcb_at(4, 7, 0);
        s.set_fcb_at(1, 1, 0);
        s.set_fcb_at(2, 1, 0);
        s.set_fcb_at(4, 1, 0);
        // IUNIT(1) = 8, IUNIT(220) = 9.
        s.iunit[at(1)] = 8;
        s.iunit[at(220)] = 9;
        s
    }

    /// Emits exactly the text `parity/drivers/dsgefl.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for case in 0..8 {
            let mut state = seeded_state();
            let mut calls = Trace::default();
            calls.getval[0] = GETVAL[case];

            state.ifilex = -1;
            state.iprvop = -1;
            state.indbas = -1;
            state.indcbp = -1;
            state.indclr = -1;
            state.nblock = -1;
            state.lcw = -1;
            state.lasnam = -1;
            state.iretrn = IRETRN[case];
            state.name = NAME[case];
            state.iunit[at(100)] = IUNIT100[case];

            // FORMAT('CASE',I2,1X,I6,1X,I6,1X,I6)
            out.push_str(&format!(
                "CASE{:>2} {:>6} {:>6} {:>6}\n",
                case + 1,
                state.name,
                state.iretrn,
                calls.getval[0]
            ));

            dsgefl(&mut state, &mut calls);

            // FORMAT('OUT ',9I8,1X,I8)
            out.push_str("OUT ");
            for v in [
                state.ifilex,
                state.iprvop,
                state.indbas,
                state.indcbp,
                state.indclr,
                state.nblock,
                state.lcw,
                state.lasnam,
                calls.ntrace as i32,
            ] {
                out.push_str(&format!("{:>8}", v));
            }
            out.push_str(&format!(" {:>8}\n", calls.trace[0]));
        }
        out
    }

    #[test]
    fn matches_golden() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("dsgefl_rust.out"), &got);
        let golden = include_str!("../../../../parity/golden/dsgefl.txt");
        assert_eq!(got, golden);
    }
}
