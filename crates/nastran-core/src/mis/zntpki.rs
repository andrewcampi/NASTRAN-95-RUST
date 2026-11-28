//! Port of `mds/zntpki.f` — read one word from a packed matrix string.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE ZNTPKI
//!       INCLUDE 'DSIOF.COM'
//!         COMMON / ZNTPKX / A(4), I, IEOL, IENDRC
//!       INCLUDE 'PAKBLK.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         INTEGER            A
//!         IRETRN = 0
//!         I      = IBLKB( 4 )
//!         INDEX  = ( IBLKB(5)-1 )*IBLKB(14) + 1 + IBLKB(7)*IBLKB(11)
//!         ITYPOT = IBLKB( 13 )
//! CDIR$ NOVECTOR
//!         IF ( ITYPOT .NE. IBLKB(2) ) GO TO 50
//!         NUM = NWRDEL( ITYPOT )
//!         DO 40 KK = 1, NUM
//!         A( KK ) = IBASE( INDEX + KK - 1 )
//! 40      CONTINUE
//! CDIR$ VECTOR
//!         GO TO 70
//! 50      CALL DSUPKC( IBLKB(2), ITYPOT, IBASE( INDEX ), A )
//! 70      CONTINUE
//!         IBLKB( 4 ) = IBLKB( 4 ) + 1
//!         IBLKB( 7 ) = IBLKB( 7 ) + 1
//!         IBLKB(10 ) = IBLKB( 4 )
//!         IF ( IBLKB( 7 ) .LT. IBLKB( 6 ) ) GO TO 200
//!         CALL ENDGET( IBLKB )
//!         CALL GETSTR( *100, IBLKB )
//! 100     IBLKB( 7 ) = 0
//! 200     CONTINUE
//!         IF ( IRETRN .NE. 0 ) GO TO 300
//!         IEOL    = 0
//!         IENDRC  = 0
//!         GO TO 700
//! 300     IEOL    = 1
//!         IENDRC  = 1
//! 700     RETURN
//!         END
//! ```
//!
//! `ZNTPKI` reads the next word of the current packed string. When the
//! stored type matches the requested type it copies `NWRDEL(ITYPOT)` words
//! straight out of `IBASE`; otherwise it converts through `DSUPKC`. It then
//! advances the word counters and, at the end of a record, calls `ENDGET`
//! and `GETSTR`. `GETSTR`'s alternate return resets `IBLKB(7)` and, when it
//! sets `IRETRN`, the routine reports end-of-line and end-of-record.
//!
//! The `COMMON` blocks are not ported as globals: `IBLKB` is an explicit
//! parameter, `IBASE` and `NWRDEL` are explicit slices, the `/ZNTPKX/`
//! words live in [`ZntpkxState`], and `IRETRN` is an explicit `&mut`.
//! `DSUPKC`, `ENDGET` and `GETSTR` are separate modules and are modelled as
//! caller-supplied callbacks.
//!
//! The Fortran remains the oracle; `parity/golden/zntpki.txt` is captured
//! from `parity/drivers/zntpki.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `BLOCK(15)` dummy argument.
pub const BLOCK_LEN: usize = 15;

/// Number of `INTEGER` words in the Fortran `A(4)` array.
pub const A_LEN: usize = 4;

/// Number of `INTEGER` words in the Fortran `NWRDEL(4)` array.
pub const NWRDEL_LEN: usize = 4;

/// The `COMMON /ZNTPKX/` words that `ZNTPKI` reads and writes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZntpkxState {
    /// `A(4)` — the word(s) just read.
    pub a: [i32; A_LEN],
    /// `I` — the word index before the increment.
    pub i: i32,
    /// `IEOL` — end-of-line flag.
    pub ieol: i32,
    /// `IENDRC` — end-of-record flag.
    pub iendrc: i32,
}

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE ZNTPKI`.
///
/// * `iblkb` — `IBLKB(15)` from `COMMON /PAKBLK/`.
/// * `ibase` — `IBASE(700000)` from `COMMON /ZZZZZZ/`, 0-based here.
/// * `nwrdel` — `NWRDEL(4)` from `COMMON /DSIO/`.
/// * `zntpkx` — the `COMMON /ZNTPKX/` words `A`, `I`, `IEOL`, `IENDRC`.
/// * `iret` — `IRETRN` from `COMMON /DSIO/`; cleared on entry and set by
///   `GETSTR` when it takes the alternate return.
/// * `dsupkc` — the `DSUPKC` entry point, called with
///   `(IBLKB(2), ITYPOT, IBASE(INDEX), A)`.
/// * `endget` — the `ENDGET` entry point, called with `IBLKB`.
/// * `getstr` — the `GETSTR` entry point, called with `IBLKB` and `IRETRN`;
///   returns `true` when it takes the alternate return `*100`.
pub fn zntpki<F, G, H>(
    iblkb: &mut [i32; BLOCK_LEN],
    ibase: &[i32],
    nwrdel: &[i32; NWRDEL_LEN],
    zntpkx: &mut ZntpkxState,
    iret: &mut i32,
    mut dsupkc: F,
    mut endget: G,
    mut getstr: H,
) where
    F: FnMut(i32, i32, i32, &mut [i32; A_LEN]),
    G: FnMut(&mut [i32; BLOCK_LEN]),
    H: FnMut(&mut [i32; BLOCK_LEN], &mut i32) -> bool,
{
    // IRETRN = 0
    *iret = 0;

    // I      = IBLKB( 4 )
    zntpkx.i = iblkb[at(4)];

    // INDEX  = ( IBLKB(5)-1 )*IBLKB(14) + 1 + IBLKB(7)*IBLKB(11)
    let index = (iblkb[at(5)] - 1) * iblkb[at(14)] + 1 + iblkb[at(7)] * iblkb[at(11)];

    // ITYPOT = IBLKB( 13 )
    let itypot = iblkb[at(13)];

    // IF ( ITYPOT .NE. IBLKB(2) ) GO TO 50
    if itypot == iblkb[at(2)] {
        // NUM = NWRDEL( ITYPOT )
        let num = nwrdel[at(itypot)];
        // DO 40 KK = 1, NUM
        // A( KK ) = IBASE( INDEX + KK - 1 )
        for kk in 1..=num {
            zntpkx.a[at(kk)] = ibase[at(index + kk - 1)];
        }
    } else {
        // 50 CALL DSUPKC( IBLKB(2), ITYPOT, IBASE( INDEX ), A )
        let in_val = ibase[at(index)];
        dsupkc(iblkb[at(2)], itypot, in_val, &mut zntpkx.a);
    }

    // 70 CONTINUE
    // IBLKB( 4 ) = IBLKB( 4 ) + 1
    iblkb[at(4)] += 1;
    // IBLKB( 7 ) = IBLKB( 7 ) + 1
    iblkb[at(7)] += 1;
    // IBLKB(10 ) = IBLKB( 4 )
    iblkb[at(10)] = iblkb[at(4)];

    // IF ( IBLKB( 7 ) .LT. IBLKB( 6 ) ) GO TO 200
    if iblkb[at(7)] >= iblkb[at(6)] {
        // CALL ENDGET( IBLKB )
        endget(iblkb);
        // CALL GETSTR( *100, IBLKB )
        // The alternate return target `100` is the very next statement, so
        // `IBLKB(7) = 0` runs on both the normal and the alternate return.
        let _ = getstr(iblkb, iret);
        // 100 IBLKB( 7 ) = 0
        iblkb[at(7)] = 0;
    }

    // 200 CONTINUE
    // IF ( IRETRN .NE. 0 ) GO TO 300
    if *iret != 0 {
        // 300 IEOL    = 1
        zntpkx.ieol = 1;
        // IENDRC  = 1
        zntpkx.iendrc = 1;
    } else {
        // IEOL    = 0
        zntpkx.ieol = 0;
        // IENDRC  = 0
        zntpkx.iendrc = 0;
    }
    // 700 RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Length of `IBASE(700000)` from `XNSTRN.COM`.
    const IBASE_LEN: usize = 700_000;

    /// Emits exactly the text `parity/drivers/zntpki.f` writes.
    fn driver_output() -> String {
        let typ: [i32; 4] = [2, 3, 2, 2];
        let alt: [i32; 4] = [0, 0, 0, 1];

        let mut out = String::new();
        for k in 0..4 {
            let mut iblkb = [0i32; BLOCK_LEN];
            let mut ibase = vec![0i32; IBASE_LEN];
            ibase[at(3)] = 77;
            ibase[at(4)] = 88;
            let nwrdel = [1i32, 2, 2, 4];

            iblkb[at(2)] = 2;
            iblkb[at(4)] = 5;
            iblkb[at(5)] = 1;
            iblkb[at(6)] = 9;
            iblkb[at(7)] = 2;
            iblkb[at(11)] = 1;
            iblkb[at(13)] = typ[k];
            iblkb[at(14)] = 10;
            if k >= 2 {
                iblkb[at(6)] = 3;
            }

            let mut zntpkx = ZntpkxState {
                a: [-999; A_LEN],
                i: -999,
                ieol: -5,
                iendrc: -6,
            };
            let mut iret = 0;

            let mut dupin = -999;
            let mut dupout = -999;
            let mut dupval = -999;
            let mut dupseen = -999;
            let mut endseen = -999;
            let mut getseen = -999;
            let getalt = alt[k];

            zntpki(
                &mut iblkb,
                &ibase,
                &nwrdel,
                &mut zntpkx,
                &mut iret,
                |itypin, itypot, in_val, a| {
                    dupin = itypin;
                    dupout = itypot;
                    dupval = in_val;
                    a[at(1)] = 55;
                    a[at(2)] = 66;
                    dupseen = a[at(1)];
                },
                |b| endseen = b[at(4)],
                |b, iret| {
                    getseen = b[at(7)];
                    if getalt != 0 {
                        *iret = 1;
                        return true;
                    }
                    false
                },
            );

            out.push_str(&format!(
                "CASE {} A1={:>5} A2={:>5} I={:>5} IEOL={:>5} IENDRC={:>5} IRETRN={:>5}\n",
                k + 1,
                zntpkx.a[at(1)],
                zntpkx.a[at(2)],
                zntpkx.i,
                zntpkx.ieol,
                zntpkx.iendrc,
                iret
            ));
            out.push_str(&format!(
                "BLK {:>6}{:>6}{:>6}\n",
                iblkb[at(4)],
                iblkb[at(7)],
                iblkb[at(10)]
            ));
            out.push_str(&format!(
                "DUP {:>6}{:>6}{:>6}{:>6}\n",
                dupin, dupout, dupval, dupseen
            ));
            out.push_str(&format!("END {:>6}{:>6}\n", endseen, getseen));
        }
        out
    }

    #[test]
    fn zntpki_parity() {
        let got = driver_output();
        // Leave the generated text where the parity diff can pick it up.
        let _ = std::fs::write(std::env::temp_dir().join("zntpki_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/zntpki.txt");
        assert_eq!(got, want, "ZNTPKI output differs from Fortran golden");
    }

    #[test]
    fn zntpki_copies_nwrdel_words_when_types_match() {
        let mut iblkb = [0i32; BLOCK_LEN];
        let mut ibase = vec![0i32; IBASE_LEN];
        ibase[at(3)] = 77;
        ibase[at(4)] = 88;
        let nwrdel = [1i32, 2, 2, 4];
        iblkb[at(2)] = 2;
        iblkb[at(4)] = 5;
        iblkb[at(5)] = 1;
        iblkb[at(6)] = 9;
        iblkb[at(7)] = 2;
        iblkb[at(11)] = 1;
        iblkb[at(13)] = 2;
        iblkb[at(14)] = 10;

        let mut zntpkx = ZntpkxState::default();
        let mut iret = 0;
        zntpki(
            &mut iblkb,
            &ibase,
            &nwrdel,
            &mut zntpkx,
            &mut iret,
            |_a, _b, _c, _d| panic!("DSUPKC must not be called"),
            |_b| panic!("ENDGET must not be called"),
            |_b, _i| panic!("GETSTR must not be called"),
        );
        assert_eq!(zntpkx.a, [77, 88, 0, 0]);
        assert_eq!(zntpkx.i, 5);
        assert_eq!((zntpkx.ieol, zntpkx.iendrc), (0, 0));
    }

    #[test]
    fn zntpki_reports_end_of_record_when_getstr_sets_iret() {
        let mut iblkb = [0i32; BLOCK_LEN];
        let mut ibase = vec![0i32; IBASE_LEN];
        ibase[at(3)] = 77;
        ibase[at(4)] = 88;
        let nwrdel = [1i32, 2, 2, 4];
        iblkb[at(2)] = 2;
        iblkb[at(4)] = 5;
        iblkb[at(5)] = 1;
        iblkb[at(6)] = 3;
        iblkb[at(7)] = 2;
        iblkb[at(11)] = 1;
        iblkb[at(13)] = 2;
        iblkb[at(14)] = 10;

        let mut zntpkx = ZntpkxState::default();
        let mut iret = 0;
        zntpki(
            &mut iblkb,
            &ibase,
            &nwrdel,
            &mut zntpkx,
            &mut iret,
            |_a, _b, _c, _d| {},
            |_b| {},
            |b, iret| {
                *iret = 1;
                b[at(7)] = 0;
                true
            },
        );
        assert_eq!((zntpkx.ieol, zntpkx.iendrc), (1, 1));
        assert_eq!(iblkb[at(7)], 0);
    }
}
