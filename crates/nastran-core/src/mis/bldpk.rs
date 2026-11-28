//! Port of `mds/bldpk.f` — begin writing a packed matrix string.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE BLDPK ( ITYPIN, ITYPOT, FILE, BLOCK, IFLAG )
//!       INCLUDE 'PAKBLK.COM'
//!       INCLUDE 'DSIOF.COM'
//!       INTEGER  BLOCK(15), FILE
//!       ITRAIL = IFLAG
//!       ITYPI  = ITYPIN
//!       ITYPO  = ITYPOT
//!       NAME   = FILE
//!       IF ( ITYPI .LT. 1 .OR. ITYPI .GT. 4 ) GO TO 40
//!       IF ( ITYPO .LT. 1 .OR. ITYPO .GT. 4 ) GO TO 40
//!       IF ( IFLAG .EQ. 0 ) GO TO 20
//!       CALL DSBLPK ( BLOCK )
//!       GO TO 30
//! 20    ITRAIL = 0
//!       CALL DSBLPK ( IBLKA )
//! 30    GO TO 700
//! 40    IF ( IFLAG .EQ. 0 ) CALL DSMSG1 ( IBLKA )
//!       IF ( IFLAG .NE. 0 ) CALL DSMSG1 ( BLOCK )
//!       CALL DSMSG( 118 )
//! 700   RETURN
//!       END
//! ```
//!
//! `BLDPK` records the input/output types, the trailing flag and the file
//! name in `COMMON /PAKBLK/` and `COMMON /DBM/`, validates the two types,
//! and then hands either the caller's `BLOCK` or the internal `IBLKA` to
//! `DSBLPK`. A bad type reports message 118 through `DSMSG1`/`DSMSG`.
//!
//! The `COMMON` blocks are not ported as globals: `IBLKA` is an explicit
//! parameter and the `/PAKBLK/` + `NAME` state is passed to the `DSBLPK`
//! callback as [`PakblkState`]. `DSBLPK`, `DSMSG1` and `DSMSG` are separate
//! modules and are modelled as caller-supplied callbacks.
//!
//! The Fortran remains the oracle; `parity/golden/bldpk.txt` is captured
//! from `parity/drivers/bldpk.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// The `/PAKBLK/` + `NAME` state that `BLDPK` leaves for `DSBLPK`.
///
/// `ITYPI`, `ITYPO` and `ITRAIL` come from `COMMON /PAKBLK/`; `NAME` comes
/// from `COMMON /DBM/` (`DSIOF.COM`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PakblkState {
    /// `ITYPI` — the input data type.
    pub itypi: i32,
    /// `ITYPO` — the output data type.
    pub itypo: i32,
    /// `ITRAIL` — the trailing flag; cleared on the `IFLAG = 0` path.
    pub itrail: i32,
    /// `NAME` — the file name.
    pub name: i32,
}

/// 0-based index of the 1-based Fortran element `i`.
#[cfg(test)]
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE BLDPK ( ITYPIN, ITYPOT, FILE, BLOCK, IFLAG )`.
///
/// * `itypin` — the input data type; must be in `1..=4`.
/// * `itypot` — the output data type; must be in `1..=4`.
/// * `file` — the `FILE` argument; stored in `NAME`.
/// * `block` — the caller's `INTEGER BLOCK(15)` string control block.
/// * `iblka` — `IBLKA` from `COMMON /PAKBLK/`, used when `IFLAG` is zero.
/// * `iflag` — the trailing flag; zero selects `IBLKA` and clears `ITRAIL`.
/// * `dsblpk` — the `DSBLPK` entry point, called with the chosen block and
///   the `/PAKBLK/` + `NAME` state.
/// * `dsmsg1` — the `DSMSG1` entry point, called with the offending block.
/// * `dsmsg` — the `DSMSG` entry point, called with message number 118.
pub fn bldpk<F, G, H>(
    itypin: i32,
    itypot: i32,
    file: i32,
    block: &mut [i32; BLOCK_LEN],
    iblka: &mut [i32; BLOCK_LEN],
    iflag: i32,
    mut dsblpk: F,
    mut dsmsg1: G,
    mut dsmsg: H,
) where
    F: FnMut(&mut [i32; BLOCK_LEN], PakblkState),
    G: FnMut(&mut [i32; BLOCK_LEN]),
    H: FnMut(i32),
{
    // ITRAIL = IFLAG
    // ITYPI  = ITYPIN
    // ITYPO  = ITYPOT
    // NAME   = FILE
    let st = PakblkState {
        itypi: itypin,
        itypo: itypot,
        itrail: iflag,
        name: file,
    };

    // IF ( ITYPI .LT. 1 .OR. ITYPI .GT. 4 ) GO TO 40
    // IF ( ITYPO .LT. 1 .OR. ITYPO .GT. 4 ) GO TO 40
    if !(1..=4).contains(&st.itypi) || !(1..=4).contains(&st.itypo) {
        // 40 IF ( IFLAG .EQ. 0 ) CALL DSMSG1 ( IBLKA )
        if iflag == 0 {
            dsmsg1(iblka);
        }
        // IF ( IFLAG .NE. 0 ) CALL DSMSG1 ( BLOCK )
        if iflag != 0 {
            dsmsg1(block);
        }
        // CALL DSMSG( 118 )
        dsmsg(118);
        return;
    }

    // IF ( IFLAG .EQ. 0 ) GO TO 20
    if iflag == 0 {
        // 20 ITRAIL = 0
        let st = PakblkState {
            itrail: 0,
            ..st
        };
        // CALL DSBLPK ( IBLKA )
        dsblpk(iblka, st);
    } else {
        // CALL DSBLPK ( BLOCK )
        dsblpk(block, st);
    }
    // 30 GO TO 700
    // 700 RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `FILE` used by `parity/drivers/bldpk.f`.
    const FILE: i32 = 101;

    /// Emits exactly the text `parity/drivers/bldpk.f` writes.
    fn driver_output() -> String {
        let tin: [i32; 5] = [1, 1, 0, 1, 5];
        let tot: [i32; 5] = [2, 2, 2, 5, 0];
        let ifl: [i32; 5] = [1, 0, 1, 0, 0];

        let mut out = String::new();
        for k in 0..5 {
            let mut block = [-999i32; BLOCK_LEN];
            let mut iblka = [-777i32; BLOCK_LEN];
            block[at(1)] = 11;
            iblka[at(1)] = 22;

            let mut seen1 = -999;
            let mut seentrail = -999;
            let mut seentypi = -999;
            let mut seentypo = -999;
            let mut seenname = -999;
            let mut msg1seen = -999;
            let mut msgseen = -999;

            bldpk(
                tin[k],
                tot[k],
                FILE,
                &mut block,
                &mut iblka,
                ifl[k],
                |b, st| {
                    seen1 = b[at(1)];
                    seentrail = st.itrail;
                    seentypi = st.itypi;
                    seentypo = st.itypo;
                    seenname = st.name;
                },
                |b| msg1seen = b[at(1)],
                |m| msgseen = m,
            );

            out.push_str(&format!(
                "CASE {} B1={:>5} TRL={:>5} TI={:>5} TO={:>5} NAME={:>5}\n",
                k + 1,
                seen1,
                seentrail,
                seentypi,
                seentypo,
                seenname
            ));
            out.push_str(&format!("MSG {:>5}{:>5}\n", msg1seen, msgseen));
        }
        out
    }

    #[test]
    fn bldpk_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("bldpk_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/bldpk.txt");
        assert_eq!(got, want, "BLDPK output differs from Fortran golden");
    }

    #[test]
    fn bldpk_clears_itrail_only_on_the_iflag_zero_path() {
        let mut block = [0i32; BLOCK_LEN];
        let mut iblka = [0i32; BLOCK_LEN];

        let mut trail = -1;
        bldpk(1, 2, FILE, &mut block, &mut iblka, 1, |_b, st| trail = st.itrail, |_b| {}, |_m| {});
        assert_eq!(trail, 1);

        bldpk(1, 2, FILE, &mut block, &mut iblka, 0, |_b, st| trail = st.itrail, |_b| {}, |_m| {});
        assert_eq!(trail, 0);
    }

    #[test]
    fn bldpk_rejects_out_of_range_types() {
        let mut block = [0i32; BLOCK_LEN];
        let mut iblka = [0i32; BLOCK_LEN];
        block[at(1)] = 11;
        iblka[at(1)] = 22;

        // Bad input type with IFLAG = 1: DSMSG1 sees BLOCK.
        let mut msg1 = 0;
        let mut msg = 0;
        bldpk(0, 2, FILE, &mut block, &mut iblka, 1, |_b, _s| {}, |b| msg1 = b[at(1)], |m| msg = m);
        assert_eq!((msg1, msg), (11, 118));

        // Bad output type with IFLAG = 0: DSMSG1 sees IBLKA.
        let mut msg1 = 0;
        let mut msg = 0;
        bldpk(1, 5, FILE, &mut block, &mut iblka, 0, |_b, _s| {}, |b| msg1 = b[at(1)], |m| msg = m);
        assert_eq!((msg1, msg), (22, 118));
    }
}
