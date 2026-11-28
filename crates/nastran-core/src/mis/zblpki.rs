//! Port of `mds/zblpki.f` — write one word into a packed matrix string.
//!
//! The Fortran source is:
//!
//! ```text
//!         SUBROUTINE ZBLPKI
//!         INTEGER A
//!       INCLUDE 'DSIOF.COM'
//!       INCLUDE 'PAKBLK.COM'
//!       INCLUDE 'XNSTRN.COM'
//!         COMMON / ZBLPKX / A(4), I
//!         IBLKA(15) = I
//!         ITYPIN = IBLKA( 13 )
//!         NWORDS = NWRDEL( ITYPIN )
//!         IF ( IBLKA( 2 ) .GE. 3 ) GO TO 5
//!         INCCNT = 1
//!         GO TO 8
//! 5       INCCNT = 2
//! 8       CONTINUE
//!         DO 10 K = 1, NWORDS
//!         IF ( A( K ) .NE. 0 ) GO TO 20
//! 10      CONTINUE
//!         GO TO 7000
//! 20      IF ( IBLKA( 4 ) .EQ. 0 ) GO TO 35
//!         NEXROW = IBLKA( 4 ) + IBLKA( 7 )
//!         ICROW  = IBLKA( 15 )
//!         IF ( ICROW .GE. NEXROW ) GO TO 30
//!         CALL DSMSG1( IBLKA )
//!         CALL DSMSG( 119 )
//! 30      IF ( ICROW .EQ. NEXROW ) GO TO 40
//!         CALL ENDPUT( IBLKA )
//!         CALL PUTSTR( IBLKA )
//!         IBLKA( 7 ) = 0
//! 35      ICROW = IBLKA( 15 )
//!         IBLKA( 4 ) = ICROW
//! 40      INDEX  = ( IBLKA( 5 ) - 1  ) * IBLKA( 14 ) + 1
//!         IF ( ITYPIN .NE. IBLKA(2) ) GO TO 100
//! CDIR$ NOVECTOR
//!         DO 50 KK = 1, NWORDS
//!         IBASE( INDEX + KK - 1 ) = A( KK )
//! 50      CONTINUE
//! CDIR$ VECTOR
//!         GO TO 200
//! 100     CALL DSUPKC ( ITYPIN, IBLKA( 2 ), A, IBASE( INDEX ) )
//! 200     CONTINUE
//!         IBLKA( 5 ) = IBLKA( 5 ) + INCCNT
//!         IBLKA( 7 ) = IBLKA( 7 ) + 1
//!         IBLKA(10 ) = IBLKA(10 ) + IBLKA( 11 )
//!         IF ( IBLKA( 6 ) .GT. IBLKA( 7 ) ) GO TO 7000
//!         CALL ENDPUT( IBLKA )
//!         CALL PUTSTR( IBLKA )
//!         IBLKA( 4 ) = 0
//!         IBLKA( 7 ) = 0
//! 7000    RETURN
//!         END
//! ```
//!
//! `ZBLPKI` appends one element to the current packed string. A zero word
//! is dropped. Otherwise it checks the row pointer, flushes the previous
//! record when the row moved, stores the word (directly or through
//! `DSUPKC`), and advances the counters. When the record fills it flushes
//! and resets the row/word pointers.
//!
//! The `COMMON` blocks are not ported as globals: `IBLKA` is an explicit
//! parameter, `IBASE` and `NWRDEL` are explicit slices, the `/ZBLPKX/`
//! words live in [`ZblpkxState`], and `DSMSG1`, `DSMSG`, `ENDPUT`,
//! `PUTSTR` and `DSUPKC` are caller-supplied callbacks.
//!
//! The Fortran remains the oracle; `parity/golden/zblpki.txt` is captured
//! from `parity/drivers/zblpki.f` built against the pinned baseline.

/// Number of `INTEGER` words in the Fortran `IBLKA(15)` array.
pub const BLOCK_LEN: usize = 15;

/// Number of `INTEGER` words in the Fortran `A(4)` array.
pub const A_LEN: usize = 4;

/// Number of `INTEGER` words in the Fortran `NWRDEL(4)` array.
pub const NWRDEL_LEN: usize = 4;

/// The message number `ZBLPKI` reports for a row-pointer overrun:
/// `CALL DSMSG( 119 )`.
pub const MSG_ROW_OVERRUN: i32 = 119;

/// The `COMMON /ZBLPKX/` words that `ZBLPKI` reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZblpkxState {
    /// `A(4)` — the word(s) to write.
    pub a: [i32; A_LEN],
    /// `I` — the row index, copied into `IBLKA(15)`.
    pub i: i32,
}

/// 0-based index of the 1-based Fortran element `i`.
#[inline]
fn at(i: i32) -> usize {
    (i - 1) as usize
}

/// Port of `SUBROUTINE ZBLPKI`.
///
/// * `iblka` — `IBLKA(15)` from `COMMON /PAKBLK/`.
/// * `ibase` — `IBASE(700000)` from `COMMON /ZZZZZZ/`, 0-based here.
/// * `nwrdel` — `NWRDEL(4)` from `COMMON /DSIO/`.
/// * `zblpkx` — the `COMMON /ZBLPKX/` words `A` and `I`.
/// * `dsmsg1` — the `DSMSG1` entry point, called with `IBLKA`.
/// * `dsmsg` — the `DSMSG` entry point, called with `119`.
/// * `endput` — the `ENDPUT` entry point, called with `IBLKA`.
/// * `putstr` — the `PUTSTR` entry point, called with `IBLKA`.
/// * `dsupkc` — the `DSUPKC` entry point, called with
///   `(ITYPIN, IBLKA(2), A, IBASE(INDEX))`.
#[allow(clippy::too_many_arguments)]
pub fn zblpki<F, G, H, P, Q>(
    iblka: &mut [i32; BLOCK_LEN],
    ibase: &mut [i32],
    nwrdel: &[i32; NWRDEL_LEN],
    zblpkx: &ZblpkxState,
    mut dsmsg1: F,
    mut dsmsg: G,
    mut endput: H,
    mut putstr: P,
    mut dsupkc: Q,
) where
    F: FnMut(&[i32; BLOCK_LEN]),
    G: FnMut(i32),
    H: FnMut(&[i32; BLOCK_LEN]),
    P: FnMut(&[i32; BLOCK_LEN]),
    Q: FnMut(i32, i32, &[i32; A_LEN], &mut i32),
{
    // IBLKA(15) = I
    iblka[at(15)] = zblpkx.i;

    // ITYPIN = IBLKA( 13 )
    let itypin = iblka[at(13)];

    // NWORDS = NWRDEL( ITYPIN )
    let nwords = nwrdel[at(itypin)];

    // IF ( IBLKA( 2 ) .GE. 3 ) GO TO 5
    let inccnt = if iblka[at(2)] >= 3 { 2 } else { 1 };

    // DO 10 K = 1, NWORDS
    // IF ( A( K ) .NE. 0 ) GO TO 20
    // 10 CONTINUE
    // GO TO 7000
    let mut any_nonzero = false;
    for k in 1..=nwords {
        if zblpkx.a[at(k)] != 0 {
            any_nonzero = true;
            break;
        }
    }
    if !any_nonzero {
        return;
    }

    // 20 IF ( IBLKA( 4 ) .EQ. 0 ) GO TO 35
    if iblka[at(4)] != 0 {
        // NEXROW = IBLKA( 4 ) + IBLKA( 7 )
        let nexrow = iblka[at(4)] + iblka[at(7)];
        // ICROW  = IBLKA( 15 )
        let icrow = iblka[at(15)];
        // IF ( ICROW .GE. NEXROW ) GO TO 30
        if icrow < nexrow {
            // CALL DSMSG1( IBLKA )
            dsmsg1(iblka);
            // CALL DSMSG( 119 )
            dsmsg(MSG_ROW_OVERRUN);
        }
        // 30 IF ( ICROW .EQ. NEXROW ) GO TO 40
        if icrow != nexrow {
            // CALL ENDPUT( IBLKA )
            endput(iblka);
            // CALL PUTSTR( IBLKA )
            putstr(iblka);
            // IBLKA( 7 ) = 0
            iblka[at(7)] = 0;
        }
        // 35 ICROW = IBLKA( 15 )
        // IBLKA( 4 ) = ICROW
        iblka[at(4)] = iblka[at(15)];
    } else {
        // 35 ICROW = IBLKA( 15 )
        // IBLKA( 4 ) = ICROW
        iblka[at(4)] = iblka[at(15)];
    }

    // 40 INDEX  = ( IBLKA( 5 ) - 1  ) * IBLKA( 14 ) + 1
    let index = (iblka[at(5)] - 1) * iblka[at(14)] + 1;

    // IF ( ITYPIN .NE. IBLKA(2) ) GO TO 100
    if itypin == iblka[at(2)] {
        // DO 50 KK = 1, NWORDS
        // IBASE( INDEX + KK - 1 ) = A( KK )
        for kk in 1..=nwords {
            ibase[at(index + kk - 1)] = zblpkx.a[at(kk)];
        }
    } else {
        // 100 CALL DSUPKC ( ITYPIN, IBLKA( 2 ), A, IBASE( INDEX ) )
        let mut out = 0;
        dsupkc(itypin, iblka[at(2)], &zblpkx.a, &mut out);
        ibase[at(index)] = out;
    }

    // 200 CONTINUE
    // IBLKA( 5 ) = IBLKA( 5 ) + INCCNT
    iblka[at(5)] += inccnt;
    // IBLKA( 7 ) = IBLKA( 7 ) + 1
    iblka[at(7)] += 1;
    // IBLKA(10 ) = IBLKA(10 ) + IBLKA( 11 )
    iblka[at(10)] += iblka[at(11)];

    // IF ( IBLKA( 6 ) .GT. IBLKA( 7 ) ) GO TO 7000
    if iblka[at(6)] > iblka[at(7)] {
        return;
    }
    // CALL ENDPUT( IBLKA )
    endput(iblka);
    // CALL PUTSTR( IBLKA )
    putstr(iblka);
    // IBLKA( 4 ) = 0
    iblka[at(4)] = 0;
    // IBLKA( 7 ) = 0
    iblka[at(7)] = 0;
    // 7000 RETURN
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Length of `IBASE(700000)` from `XNSTRN.COM`.
    const IBASE_LEN: usize = 700_000;

    /// Emits exactly the text `parity/drivers/zblpki.f` writes.
    fn driver_output() -> String {
        let mut out = String::new();
        for k in 1..=6 {
            let mut iblka = [0i32; BLOCK_LEN];
            let mut ibase = vec![0i32; IBASE_LEN];
            let nwrdel = [1i32, 2, 2, 4];
            let mut a = [0i32; A_LEN];

            iblka[at(2)] = 2;
            iblka[at(5)] = 1;
            iblka[at(6)] = 9;
            iblka[at(11)] = 1;
            iblka[at(13)] = 2;
            iblka[at(14)] = 10;
            iblka[at(15)] = 1;
            a[at(1)] = 11;
            a[at(2)] = 22;

            match k {
                1 => {
                    a[at(1)] = 0;
                    a[at(2)] = 0;
                }
                2 => {
                    iblka[at(4)] = 0;
                    iblka[at(7)] = 0;
                }
                3 => {
                    iblka[at(4)] = 1;
                    iblka[at(7)] = 0;
                    iblka[at(15)] = 1;
                }
                4 => {
                    iblka[at(4)] = 5;
                    iblka[at(7)] = 0;
                    iblka[at(15)] = 1;
                }
                5 => {
                    iblka[at(4)] = 0;
                    iblka[at(7)] = 0;
                    iblka[at(13)] = 3;
                }
                6 => {
                    iblka[at(4)] = 0;
                    iblka[at(7)] = 0;
                    iblka[at(6)] = 1;
                }
                _ => unreachable!(),
            }

            let zblpkx = ZblpkxState { a, i: 1 };
            let mut msg1seen = -999;
            let mut msgseen = -999;
            let mut endseen = -999;
            let mut putseen = -999;
            let mut dupin = -999;
            let mut dupout = -999;
            let mut dupseen = -999;

            zblpki(
                &mut iblka,
                &mut ibase,
                &nwrdel,
                &zblpkx,
                |b| msg1seen = b[at(4)],
                |flag| msgseen = flag,
                |b| endseen = b[at(5)],
                |b| putseen = b[at(7)],
                |itypin, itypot, a, out| {
                    dupin = itypin;
                    dupout = itypot;
                    *out = a[at(1)] + a[at(2)];
                    dupseen = *out;
                },
            );

            out.push_str(&format!(
                "CASE {} B4={:>4} B5={:>4} B7={:>4} B10={:>4}\n",
                k,
                iblka[at(4)],
                iblka[at(5)],
                iblka[at(7)],
                iblka[at(10)]
            ));
            out.push_str(&format!(
                "BAS {:>6}{:>6}{:>6}\n",
                ibase[at(1)],
                ibase[at(2)],
                ibase[at(3)]
            ));
            out.push_str(&format!(
                "MSG {:>6}{:>6}{:>6}{:>6}\n",
                msg1seen, msgseen, endseen, putseen
            ));
            out.push_str(&format!(
                "DUP {:>6}{:>6}{:>6}\n",
                dupin, dupout, dupseen
            ));
        }
        out
    }

    #[test]
    fn zblpki_parity() {
        let got = driver_output();
        let _ = std::fs::write(std::env::temp_dir().join("zblpki_rust.out"), &got);
        let want = include_str!("../../../../parity/golden/zblpki.txt");
        assert_eq!(got, want, "ZBLPKI output differs from Fortran golden");
    }

    #[test]
    fn zblpki_drops_all_zero_word() {
        let mut iblka = [0i32; BLOCK_LEN];
        let mut ibase = vec![0i32; IBASE_LEN];
        let nwrdel = [1i32, 2, 2, 4];
        iblka[at(2)] = 2;
        iblka[at(5)] = 1;
        iblka[at(6)] = 9;
        iblka[at(11)] = 1;
        iblka[at(13)] = 2;
        iblka[at(14)] = 10;
        iblka[at(15)] = 1;
        let zblpkx = ZblpkxState { a: [0, 0, 0, 0], i: 1 };
        zblpki(
            &mut iblka,
            &mut ibase,
            &nwrdel,
            &zblpkx,
            |_b| panic!("DSMSG1 must not be called"),
            |_f| panic!("DSMSG must not be called"),
            |_b| panic!("ENDPUT must not be called"),
            |_b| panic!("PUTSTR must not be called"),
            |_a, _b, _c, _d| panic!("DSUPKC must not be called"),
        );
        assert_eq!(iblka[at(5)], 1);
        assert_eq!(iblka[at(7)], 0);
    }
}
