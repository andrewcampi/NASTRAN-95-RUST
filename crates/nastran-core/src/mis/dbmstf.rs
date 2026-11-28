//! Port of `mds/dbmstf.f` — print the in-memory data base statistics.
//!
//! Literal transcription of the Fortran oracle:
//!
//! ```text
//!         SUBROUTINE DBMSTF
//!       INCLUDE   'DSIOF.COM'
//!       COMMON / SYSTEM / ISYSBF, IWR
//!       COMMON / LOGOUT / LOUT
//!       IBLKSZ = ISYSBF - 4
//!       IF ( MAXBLK .NE. 0 )  PERC1 = MAXBLK*1.0 / MAXALC
//!       IPERC1 = PERC1 * 100.
//!       IMEMNU = ( MAXALC - MAXBLK ) * LENALC
//!       WRITE( LOUT, 901 ) LENOPC, IDBLEN, MAXBLK, MAXALC, IPERC1, MAXDSK
//!      &, IBLKSZ, NUMOPN, NUMCLS, NUMWRI, NUMREA
//!       IF ( IDBDIR .NE. 0 ) WRITE( LOUT, 902 ) IMEMNU
//! 901   FORMAT(1H1
//!      &,5X,'STATISTICS ON IN-MEMORY DATA BASE AND DISK I/O USAGE',/
//!      &,/,8X,' LENGTH (IN WORDS) OF OPEN CORE ALLOCATED          ',I8
//!      ...
//! 902   FORMAT(
//!      &   8X,' MEMORY (IN WORDS) NOT USED BY IN-MEM. DATA BASE   ',I8
//!      & )
//!       RETURN
//!         END
//! ```
//!
//! `PERC1` is a local `REAL` (it is not in `/DSIO/`), so it is only
//! defined when `MAXBLK` is non-zero. It is modelled as `f32` because
//! Fortran default `REAL` is single precision, and `IPERC1 = PERC1 * 100.`
//! truncates toward zero on assignment to an `INTEGER`.
//!
//! The Fortran remains the oracle; `parity/golden/dbmstf.txt` is captured
//! from `parity/drivers/dbmstf.f` built against the pinned baseline.

/// The `COMMON` state `DBMSTF` reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DbmstfState {
    /// `ISYSBF` from `/SYSTEM/`.
    pub isysbf: i32,
    /// `LOUT` from `/LOGOUT/`.
    pub lout: i32,
    /// `LENOPC` from `/DBM/`.
    pub lenopc: i32,
    /// `IDBLEN` from `/DBM/`.
    pub idblen: i32,
    /// `MAXBLK` from `/DBM/`.
    pub maxblk: i32,
    /// `MAXALC` from `/DBM/`.
    pub maxalc: i32,
    /// `MAXDSK` from `/DBM/`.
    pub maxdsk: i32,
    /// `NUMOPN` from `/DBM/`.
    pub numopn: i32,
    /// `NUMCLS` from `/DBM/`.
    pub numcls: i32,
    /// `NUMWRI` from `/DBM/`.
    pub numwri: i32,
    /// `NUMREA` from `/DBM/`.
    pub numrea: i32,
    /// `IDBDIR` from `/DBM/`.
    pub idbdir: i32,
    /// `LENALC` from `/DBM/`.
    pub lenalc: i32,
}

impl DbmstfState {
    /// A zeroed state.
    pub fn new() -> Self {
        DbmstfState {
            isysbf: 0,
            lout: 0,
            lenopc: 0,
            idblen: 0,
            maxblk: 0,
            maxalc: 0,
            maxdsk: 0,
            numopn: 0,
            numcls: 0,
            numwri: 0,
            numrea: 0,
            idbdir: 0,
            lenalc: 0,
        }
    }
}

impl Default for DbmstfState {
    fn default() -> Self {
        Self::new()
    }
}

/// Port of `SUBROUTINE DBMSTF`.
///
/// Returns the report text the oracle writes to `LOUT`. The statements
/// are in the exact source order of `mds/dbmstf.f`.
pub fn dbmstf(state: &DbmstfState) -> String {
    // IBLKSZ = ISYSBF - 4
    let iblksz = state.isysbf - 4;
    // IF ( MAXBLK .NE. 0 )  PERC1 = MAXBLK*1.0 / MAXALC
    // PERC1 is a local REAL; it is only defined when MAXBLK is non-zero.
    let perc1: f32 = if state.maxblk != 0 {
        state.maxblk as f32 * 1.0 / state.maxalc as f32
    } else {
        0.0
    };
    // IPERC1 = PERC1 * 100.
    let iperc1 = (perc1 * 100.0) as i32;
    // IMEMNU = ( MAXALC - MAXBLK ) * LENALC
    let imemnu = (state.maxalc - state.maxblk) * state.lenalc;

    let mut out = String::new();
    // WRITE( LOUT, 901 ) LENOPC, IDBLEN, MAXBLK, MAXALC, IPERC1, MAXDSK,
    //                    IBLKSZ, NUMOPN, NUMCLS, NUMWRI, NUMREA
    out.push_str("1     STATISTICS ON IN-MEMORY DATA BASE AND DISK I/O USAGE\n");
    out.push('\n');
    out.push_str(&format!(
        "         LENGTH (IN WORDS) OF OPEN CORE ALLOCATED          {:>8}\n",
        state.lenopc
    ));
    out.push_str(&format!(
        "         LENGTH (IN WORDS) OF IN-MEMORY DATA BASE ALLOCATED{:>8}\n",
        state.idblen
    ));
    out.push_str(&format!(
        "         NUMBER OF BLOCKS USED IN THE IN-MEMORY DATA BASE  {:>8}\n",
        state.maxblk
    ));
    out.push_str(&format!(
        "         NUMBER OF BLOCKS ALLOCATED FOR THE IN-MEMORY DATA {:>8}\n",
        state.maxalc
    ));
    out.push_str(&format!(
        "         PERCENTAGE OF IN-MEMORY DATA USED                 {:>8}%\n",
        iperc1
    ));
    out.push_str(&format!(
        "         TOTAL BLOCKS WRITTEN TO DISK                      {:>8}\n",
        state.maxdsk
    ));
    out.push_str(&format!(
        "         BLOCK SIZE (IN WORDS)                             {:>8}\n",
        iblksz
    ));
    out.push_str(&format!(
        "         NUMBER OF OPENS TO DISK FILES                     {:>8}\n",
        state.numopn
    ));
    out.push_str(&format!(
        "         NUMBER OF CLOSES TO DISK FILES                    {:>8}\n",
        state.numcls
    ));
    out.push_str(&format!(
        "         NUMBER OF WRITES TO DISK FILES                    {:>8}\n",
        state.numwri
    ));
    out.push_str(&format!(
        "         NUMBER OF READS FROM DISK FILES                   {:>8}\n",
        state.numrea
    ));
    // IF ( IDBDIR .NE. 0 ) WRITE( LOUT, 902 ) IMEMNU
    if state.idbdir != 0 {
        out.push_str(&format!(
            "         MEMORY (IN WORDS) NOT USED BY IN-MEM. DATA BASE   {:>8}\n",
            imemnu
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The three `(LENOPC, IDBLEN, MAXBLK, MAXALC, MAXDSK, NUMOPN, NUMCLS,
    /// NUMWRI, NUMREA, IDBDIR, LENALC)` rows the driver installs.
    const ROWS: [(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32); 3] = [
        (500, 12, 3, 8, 40, 2, 1, 17, 23, 1, 100),
        (0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0),
        (123456, 7, 5, 5, 999, 11, 10, 1234, 4321, 2, 64),
    ];

    /// Emits exactly the text `parity/drivers/dbmstf.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for (i, row) in ROWS.iter().enumerate() {
            let mut state = DbmstfState::new();
            state.lout = 6;
            state.isysbf = 1000;
            state.lenopc = row.0;
            state.idblen = row.1;
            state.maxblk = row.2;
            state.maxalc = row.3;
            state.maxdsk = row.4;
            state.numopn = row.5;
            state.numcls = row.6;
            state.numwri = row.7;
            state.numrea = row.8;
            state.idbdir = row.9;
            state.lenalc = row.10;
            // FORMAT('CASE',I2)
            out.push_str(&format!("CASE{:>2}\n", i + 1));
            out.push_str(&dbmstf(&state));
        }
        out
    }

    #[test]
    fn matches_golden() {
        let golden = include_str!("../../../../parity/golden/dbmstf.txt");
        assert_eq!(driver_output(), golden);
    }
}
