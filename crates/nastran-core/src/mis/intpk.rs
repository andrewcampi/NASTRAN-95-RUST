//! Port of `mds/intpk.f` — begin reading a packed matrix string.
//!
//! The Fortran source is:
//!
//! ```text
//!       SUBROUTINE INTPK ( *, FILE, BLOCK, ITYPOT, IFLAG )
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'PAKBLK.COM'
//!       COMMON / ZNTPKX / A(4), IROW, IEOL, IENDRC
//!       INTEGER BLOCK( 15 ), FILE
//!       NAME = FILE
//!       IF ( IFLAG .EQ. 0 ) GO TO 10
//!       CALL DSIPK1( BLOCK, ITYPOT )
//!       GO TO 700
//! 10    IEOL = 0
//!       IENDRC = 0
//!       CALL DSIPK1( IBLKB, ITYPOT )
//! 700   CONTINUE
//!       IF ( IRETRN .NE. 0 ) RETURN 1
//!       RETURN
//!       END
//! ```
//!
//! `INTPK` chooses the string control block (`BLOCK` when `IFLAG` is
//! non-zero, the internal `IBLKB` otherwise), clears the end-of-line and
//! end-of-record flags on the `IFLAG = 0` path, and turns `DSIPK1`'s
//! `IRETRN` into the alternate return.
//!
//! The `COMMON` blocks are not ported as globals: `IBLKB` is an explicit
//! parameter, `IEOL`/`IENDRC` are `&mut` outputs, and `NAME` is passed to
//! the callback. `DSIPK1` is a separate module and is modelled as a
//! caller-supplied callback returning `IRETRN`.
//!
//! The Fortran remains the oracle; `parity/golden/intpk.txt` is captured
//! from `parity/drivers/intpk.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// 0-based index of the 1-based Fortran element `i`.
#[cfg(test)]
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE INTPK ( *, FILE, BLOCK, ITYPOT, IFLAG )`.
///
/// * `file` — the `FILE` argument; stored in `NAME` and passed to `DSIPK1`.
/// * `block` — the caller's `INTEGER BLOCK(15)` string control block.
/// * `iblkb` — `IBLKB` from `COMMON /PAKBLK/`, used when `IFLAG` is zero.
/// * `itypot` — the output data type, passed through to `DSIPK1`.
/// * `iflag` — zero selects the internal `IBLKB` and clears `IEOL`/`IENDRC`.
/// * `ieol` — `IEOL` from `COMMON /ZNTPKX/`.
/// * `iendrc` — `IENDRC` from `COMMON /ZNTPKX/`.
/// * `dsipk1` — the `DSIPK1` entry point; returns `IRETRN`.
///
/// Returns `1` when the Fortran takes the alternate return (`IRETRN .NE. 0`),
/// otherwise `0`.
pub fn intpk<F>(
    file: i32,
    block: &mut [i32; BLOCK_LEN],
    iblkb: &mut [i32; BLOCK_LEN],
    itypot: i32,
    iflag: i32,
    ieol: &mut i32,
    iendrc: &mut i32,
    mut dsipk1: F,
) -> i32
where
    F: FnMut(&mut [i32; BLOCK_LEN], i32, i32) -> i32,
{
    // NAME = FILE
    let name = file;

    // IF ( IFLAG .EQ. 0 ) GO TO 10
    let iret = if iflag == 0 {
        // 10 IEOL = 0
        *ieol = 0;
        // IENDRC = 0
        *iendrc = 0;
        // CALL DSIPK1( IBLKB, ITYPOT )
        dsipk1(iblkb, itypot, name)
    } else {
        // CALL DSIPK1( BLOCK, ITYPOT )
        dsipk1(block, itypot, name)
    };

    // 700 CONTINUE
    // IF ( IRETRN .NE. 0 ) RETURN 1
    if iret != 0 {
        1
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `FILE` used by `parity/drivers/intpk.f`.
    const FILE: i32 = 101;

    /// Emits exactly the text `parity/drivers/intpk.f` writes.
    fn driver_output() -> String {
        // IFLAG and the IRETRN the DSIPK1 stub will report.
        let ifl: [i32; 4] = [1, 0, 1, 0];
        let irt: [i32; 4] = [0, 0, 1, 1];

        let mut out = String::new();
        for k in 0..4 {
            let mut block = [-999i32; BLOCK_LEN];
            let mut iblkb = [-777i32; BLOCK_LEN];
            block[at(1)] = 11;
            iblkb[at(1)] = 22;
            let mut ieol = -5;
            let mut iendrc = -6;

            let mut seen1 = -999;
            let mut seentyp = -999;
            let mut seenret = -999;

            let alt = intpk(
                FILE,
                &mut block,
                &mut iblkb,
                3,
                ifl[k],
                &mut ieol,
                &mut iendrc,
                |b, itypot, _name| {
                    seen1 = b[at(1)];
                    seentyp = itypot;
                    seenret = irt[k];
                    irt[k]
                },
            );

            out.push_str(&format!(
                "CASE {} B1={:>5} TYP={:>5} RET={:>5} IEOL={:>5} IENDRC={:>5} ALT={:>5}\n",
                k + 1,
                seen1,
                seentyp,
                seenret,
                ieol,
                iendrc,
                alt
            ));
        }
        out
    }

    #[test]
    fn intpk_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("intpk_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/intpk.txt");
        assert_eq!(got, want, "INTPK output differs from Fortran golden");
    }

    #[test]
    fn intpk_clears_flags_only_on_the_iflag_zero_path() {
        let mut block = [0i32; BLOCK_LEN];
        let mut iblkb = [0i32; BLOCK_LEN];

        // IFLAG = 1: flags are left untouched.
        let mut ieol = -5;
        let mut iendrc = -6;
        intpk(FILE, &mut block, &mut iblkb, 3, 1, &mut ieol, &mut iendrc, |_b, _t, _n| 0);
        assert_eq!((ieol, iendrc), (-5, -6));

        // IFLAG = 0: both flags are cleared.
        let mut ieol = -5;
        let mut iendrc = -6;
        intpk(FILE, &mut block, &mut iblkb, 3, 0, &mut ieol, &mut iendrc, |_b, _t, _n| 0);
        assert_eq!((ieol, iendrc), (0, 0));
    }

    #[test]
    fn intpk_selects_block_by_iflag() {
        let mut block = [0i32; BLOCK_LEN];
        let mut iblkb = [0i32; BLOCK_LEN];
        block[at(1)] = 11;
        iblkb[at(1)] = 22;
        let mut ieol = 0;
        let mut iendrc = 0;

        let mut which = 0;
        intpk(FILE, &mut block, &mut iblkb, 3, 1, &mut ieol, &mut iendrc, |b, _t, _n| {
            which = b[at(1)];
            0
        });
        assert_eq!(which, 11);

        intpk(FILE, &mut block, &mut iblkb, 3, 0, &mut ieol, &mut iendrc, |b, _t, _n| {
            which = b[at(1)];
            0
        });
        assert_eq!(which, 22);
    }
}
